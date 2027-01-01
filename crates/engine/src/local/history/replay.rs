//! Transport regression using recorded M1 replies. The recording has no
//! answers for unobserved calls and cannot serve as a simulation oracle.
use super::{Call, Decision, LocalGpu, Rule, valid_layout};
use crate::{chronicle::Chronicle, journal::checksum, scene::Act};
use std::{cell::RefCell, collections::BTreeMap};

// Use a single canonical source path for both the example and the library
// harness so the coverage report combines their executions.
mod consumer {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/check_market/consumer.rs"
    ));
}

const MONTH: &str = include_str!("chronicle.txt");
type Recording = BTreeMap<u64, Vec<&'static str>>;

thread_local! {
    static ACTIVE: RefCell<Option<Recording>> = const { RefCell::new(None) };
}

// The first pass interleaves clock and village calls. Reopening the file
// first verifies all clock receipts. Consume each recorded batch exactly
// once in either order, including repeated requests for the same home.
fn recorded<T>(run: impl FnOnce() -> T) -> T {
    let rows = MONTH.lines().map(entry);
    replay(rows, 98, run)
}

fn entry(line: &'static str) -> (u64, &'static str) {
    let (key, rows) = line.split_once(' ').unwrap();
    (u64::from_str_radix(key, 16).unwrap(), rows)
}

// A key alone refers to a previously recorded response in either file.
// The game must consume every occurrence, even for repeated commands.
fn recorded_market<T>(run: impl FnOnce() -> T) -> T {
    let mut known: BTreeMap<_, _> = MONTH.lines().map(entry).collect();
    let rows = include_str!("market.txt").lines().map(|line| {
        if line.contains(' ') {
            let (hash, reply) = entry(line);
            assert!(known.insert(hash, reply).is_none());
            (hash, reply)
        } else {
            let hash = u64::from_str_radix(line, 16).unwrap();
            (hash, known[&hash])
        }
    });
    replay(rows, 393, run)
}

fn replay<T>(
    rows: impl Iterator<Item = (u64, &'static str)>,
    size: usize,
    run: impl FnOnce() -> T,
) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            ACTIVE.set(None);
        }
    }
    let mut tape = Recording::new();
    for (key, row) in rows {
        tape.entry(key).or_default().push(row);
    }
    assert_eq!(tape.values().map(Vec::len).sum::<usize>(), size);
    assert!(ACTIVE.replace(Some(tape)).is_none());
    let _reset = Reset;
    let value = run();
    let remaining = ACTIVE.take().unwrap();
    assert!(remaining.values().all(Vec::is_empty));
    value
}

fn key(calls: &[Call]) -> u64 {
    let bytes: Vec<_> = calls
        .iter()
        .flat_map(|c| c.fields.iter())
        .flat_map(|w| w.to_le_bytes())
        .collect();
    checksum(&bytes)
}

fn decode(calls: &[Call], rows: &str) -> Vec<Decision> {
    let mut result: Vec<Decision> = Vec::with_capacity(calls.len());
    let records = rows.split('|');
    assert_eq!(records.clone().count(), calls.len());
    for (call, row) in calls.iter().zip(records) {
        if row == "Conflict" {
            assert_eq!(call.rule(), Rule::Planning);
            result.push(Decision {
                rule: call.rule(),
                refusal: Some(super::Refusal::Conflict),
                values: Vec::new(),
            });
            continue;
        }
        let mut values: Vec<u32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
        // A lone resident ID reuses the previous row's identical suffix.
        if values.len() == 1 && call.rule() == Rule::Resident {
            values.extend_from_slice(&result.last().unwrap().values[1..]);
        }
        assert!(valid_layout(call, &values));
        result.push(Decision {
            rule: call.rule(),
            refusal: None,
            values,
        });
    }
    result
}

pub(super) fn lookup(calls: &[Call]) -> Option<Vec<Decision>> {
    ACTIVE.with_borrow_mut(|active| {
        let tape = active.as_mut()?;
        let hash = key(calls);
        let rows = tape
            .get_mut(&hash)
            .and_then(Vec::pop)
            .unwrap_or_else(|| panic!("unrecorded dispatch {hash:016x}"));
        Some(decode(calls, rows))
    })
}

#[test]
fn given_a_recorded_month_when_reopening_day_fifteen_then_reproduce_the_entire_transport() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let month = recorded(|| Chronicle::run(&gpu, 91, 30, 64).unwrap());
    let prefix = month.fork(15).unwrap();
    assert_eq!(prefix.current().credit().unwrap().answer, Act::Refuse);
    assert_eq!(prefix.current().sale().unwrap().debt(), 100);
    assert_eq!(month.current().sale().unwrap().debt(), 0);
    let mut bytes = Vec::new();
    prefix.save(&mut bytes).unwrap();
    let resumed = recorded(|| {
        let mut state = Chronicle::reopen(&gpu, &bytes[..], 64).unwrap();
        assert_eq!(state, prefix);
        state.advance(&gpu, 30, 64).unwrap();
        state
    });
    assert_eq!(resumed, month);
}

#[test]
fn given_a_recorded_visit_when_playing_the_market_then_verify_both_door_outcomes() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let [open, locked] = recorded_market(|| consumer::play(&gpu, 64));
    assert_ne!(open, locked);
}
