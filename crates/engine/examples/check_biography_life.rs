//! VIV-02. One resident's durable facts and selective memory under Metal.
use hermeneutic_core::{
    LocalGpu, Refusal,
    biography::{Error, Filter, Query, Role, Row},
    recall::{CueV1, HistoryError, MemoryError, PersonalHistory, Recall, Topic},
    society::SocietyError,
};
use std::{
    ffi::OsStr,
    io::{self, Write},
    process::{Command, Stdio},
};

#[path = "check_biography_life/fixture.rs"]
mod fixture;

const DAY: u32 = 86400;

struct Proof<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn query(filter: Filter, day: u32) -> Query {
    let as_of = day * DAY;
    Query {
        filter,
        from: 0,
        until: as_of + 1,
        as_of,
        limit: 64,
    }
}

fn events(rows: &[Row]) -> Vec<u32> {
    rows.iter().map(|row| row.origin.unwrap().event).collect()
}

impl Proof<'_> {
    fn recall(&self, life: &PersonalHistory, topic: Topic, person: Option<u32>) -> Recall {
        let as_of = life.book().journal().latest().clock.now as u32;
        let cue = CueV1 {
            as_of,
            topic,
            person,
            place: None,
            commitment: None,
            limit: 2,
        };
        life.inspect(self.gpu, cue, self.width).unwrap()
    }

    fn debt(&self, life: &PersonalHistory) -> Recall {
        self.recall(life, Topic::Debt, Some(74))
    }

    fn rows(&self, life: &PersonalHistory, q: Query) -> Vec<Row> {
        let page = life
            .book()
            .diagnostics(self.gpu, self.width)
            .page(q, None)
            .unwrap();
        assert!(page.next.is_none());
        page.rows
    }

    fn receipt_pages(&self, life: &PersonalHistory, all: Query) {
        let reader = life.book().reader(self.gpu, 7, self.width).unwrap();
        let first = reader.page(all, None).unwrap();
        let end = reader.page(all, first.next.as_ref()).unwrap();
        assert_eq!((first.rows.len(), end.rows.len()), (64, 4));
        assert!(end.next.is_none());
        assert!(
            first
                .rows
                .iter()
                .chain(&end.rows)
                .all(|r| r.origin.is_none())
        );
    }

    fn pages(&self, life: &PersonalHistory) {
        let all = query(Filter::Role(Role::Target, 7), 31);
        let view = life.book().diagnostics(self.gpu, self.width);
        for limit in [63, 64] {
            let q = Query { limit, ..all };
            let first = view.page(q, None).unwrap();
            let end = view.page(q, first.next.as_ref()).unwrap();
            assert!(end.next.is_none());
            assert_eq!(events(&first.rows), (1..=limit).collect::<Vec<_>>());
            assert_eq!(events(&end.rows), (limit + 1..=68).collect::<Vec<_>>());
        }
        self.receipt_pages(life, all);
        let dates = Query {
            from: 15 * DAY,
            until: 17 * DAY,
            ..all
        };
        assert_eq!(events(&self.rows(life, dates)), [64, 65]);
        assert_eq!(
            events(&self.rows(life, query(Filter::Place(42), 31))),
            [64, 65]
        );
        assert_eq!(events(&self.rows(life, query(Filter::Cause(63), 31))), [64]);
        assert_eq!(events(&self.rows(life, query(Filter::Cause(64), 31))), [65]);
        assert_eq!(self.recall(life, Topic::Meal, None).rows[0].episode, 68);
        let width = self.width;
        println!(
            "history width={width} facts=68 receipts=68 episodes=68 pages=63+5,64+4 edge=64>65"
        );
    }

    fn forgotten(&self, life: &PersonalHistory) {
        let before = life.save().unwrap();
        let next = life.book().journal().latest().next;
        let memory = self.debt(life);
        let lost = memory.rows[0];
        assert_eq!(
            (lost.episode, lost.source, lost.reinforcements),
            (64, None, 1)
        );
        assert!(lost.fidelity < 5000);
        assert_eq!(
            (memory.rows[1].episode, memory.rows[1].place),
            (65, Some(42))
        );
        for _ in 0..10 {
            let audit = self.rows(life, query(Filter::Cause(63), 31));
            assert_eq!(audit[0].actor, Some(74));
            assert_eq!(self.debt(life), memory);
        }
        assert_eq!(life.book().journal().latest().next, next);
        assert_eq!(life.save().unwrap(), before);
        let width = self.width;
        println!("recall width={width} episode=64 audit=74 source=hidden reads=10 next=equal");
    }

    fn fork(&self, original: &PersonalHistory) {
        let before = original.save().unwrap();
        let mut other = original.fork(self.gpu, 2, 6, self.width).unwrap();
        let prefix = query(Filter::All, 15);
        let rows = self.rows(original, prefix);
        assert_eq!(rows.len(), 64);
        assert_eq!(self.rows(&other, prefix), rows);
        assert_eq!(self.debt(&other).rows[0].source, Some(74));
        self.alternative(&mut other);
        let future = self.rows(&other, query(Filter::Cause(64), 16));
        assert_eq!(future[0].origin.unwrap().branch, 2);
        assert_eq!(future[0].place, 77);
        assert_eq!(self.debt(&other).rows[1].place, Some(77));
        assert_eq!(
            self.rows(original, query(Filter::Cause(64), 31))[0].place,
            42
        );
        assert_eq!(original.save().unwrap(), before);
    }

    fn check(&self, worker: &OsStr) {
        let mut original = self.original();
        let control = original.save().unwrap();
        self.pages(&original);
        self.forgotten(&original);
        self.fork(&original);
        self.refuse(&mut original);
        assert_eq!(original.save().unwrap(), control);
        let resumed = self.transfer(worker, &control);
        self.resume(&mut original);
        assert_eq!(original.save().unwrap(), resumed);
        let width = self.width;
        println!(
            "fork width={width} prefix=64 sites=42,77 excess=refused recovery=equal child=true"
        );
    }

    fn transfer(&self, worker: &OsStr, bytes: &[u8]) -> Vec<u8> {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg(worker)
            .arg(self.width.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        result.stdout
    }

    fn child(&self) {
        let mut life = PersonalHistory::reopen(self.gpu, io::stdin().lock(), self.width).unwrap();
        self.resume(&mut life);
        let memory = self.debt(&life);
        assert_eq!(
            (memory.rows[0].source, memory.rows[0].reinforcements),
            (None, 1)
        );
        assert_eq!(
            (memory.rows[1].episode, memory.rows[1].reinforcements),
            (65, 1)
        );
        io::stdout().write_all(&life.save().unwrap()).unwrap();
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let gpu = &LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    if let Some(arg) = args.next() {
        let width = arg.to_str().unwrap().parse().unwrap();
        Proof { gpu, width }.child();
        return;
    }
    for width in [64, 128, 256] {
        Proof { gpu, width }.check(&worker);
    }
}
