//! Worker-only hooks. Observe calls after return, never dereference an identity.
use super::Error;
use std::{cell::RefCell, ffi::c_void};

#[path = "balance_book.rs"]
mod book;
use book::Book;
pub(super) use book::{Class, Op};
type Id = *mut c_void;

#[derive(Default)]
struct Session {
    cmd: [u32; 3],
    original: Book,
    failure: Option<&'static str>,
    fault: Option<String>,
    replay: Vec<(usize, Op)>,
}

thread_local! {
    static SESSION: RefCell<Session> = RefCell::default();
}

pub(super) fn start(cmd: [u32; 3]) {
    SESSION.with_borrow_mut(|s| {
        s.cmd = cmd;
        s.fault = std::env::var("HC_BALANCE_FAULT").ok();
    });
}

pub(super) fn partial() -> bool {
    std::env::var_os("HC_BALANCE_PARTIAL").is_some()
}

pub(super) fn record(id: Id, op: Op) {
    SESSION.with_borrow_mut(|s| {
        if s.failure.is_none() {
            s.failure = s.original.observe(id.addr(), op).err();
        }
        if s.fault.is_some() {
            if s.replay.len() >= 128 {
                s.failure = Some("limit");
            } else {
                s.replay.push((id.addr(), op));
            }
        }
    });
}

pub(super) fn track(id: Id, op: Op) -> Id {
    if !id.is_null() {
        record(id, op);
    }
    id
}

// Faults edit only a bounded copy after the clean run was verified.
fn mutate(fault: &str, events: &mut Vec<(usize, Op)>) -> Result<(), &'static str> {
    let i = events
        .iter()
        .position(|(_, op)| {
            matches!(
                (fault, op),
                ("omit" | "twice" | "identity", Op::Release)
                    | ("pool", Op::Pop)
                    | ("dispatch", Op::Dispatch)
                    | ("end", Op::End)
                    | ("completion", Op::Done)
                    | ("submit", Op::Commit)
            )
        })
        .ok_or("missing")?;
    match fault {
        "omit" => {
            let last = events
                .iter()
                .rposition(|(_, op)| matches!(op, Op::Release))
                .ok_or("missing")?;
            events.remove(last);
        }
        "identity" => events[i].0 = usize::MAX,
        "twice" => events.insert(i, events[i]),
        "dispatch" => events[i].1 = Op::Release,
        "pool" => events[i].0 = events.first().ok_or("missing")?.0,
        _ => {
            events.remove(i);
        }
    }
    Ok(())
}

fn replay(fault: &str, mut events: Vec<(usize, Op)>) -> Result<(), &'static str> {
    mutate(fault, &mut events)?;
    let mut copy = Book::default();
    for (id, op) in events {
        copy.observe(id, op)?;
    }
    copy.summary(false).map(|_| ())
}

pub(super) fn finish(held: bool) -> Result<(), Error> {
    SESSION.with_borrow_mut(|s| {
        let [job, rows, width] = s.cmd;
        let record = match s.failure {
            Some(error) => Err(error),
            None => s.original.summary(held),
        };
        let text = record.map_err(|reason| {
            eprintln!("Metal balance invalid={reason}");
            Error::Verification
        })?;
        eprintln!("Metal balance job={job} rows={rows} width={width} held={held} {text}");
        if let Some(fault) = &s.fault {
            let result = replay(fault, std::mem::take(&mut s.replay));
            if let Err(reason) = result {
                eprintln!("Metal balance fault={fault} rejected={reason}");
                return Err(Error::Verification);
            }
        }
        Ok(())
    })
}
