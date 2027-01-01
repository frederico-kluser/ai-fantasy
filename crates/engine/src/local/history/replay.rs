//! Transport regression using recorded M1 replies. The recording has no
//! answers for unobserved calls and cannot serve as a simulation oracle.
use super::{Call, Decision, LocalGpu, Rule, valid_layout};
use crate::{chronicle::Chronicle, journal::checksum, scene::Act};
use std::{cell::RefCell, collections::BTreeMap};

#[path = "../../../examples/check_market/market.rs"]
mod market;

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
fn market_rows() -> Vec<(u64, &'static str)> {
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
    rows.collect()
}

fn recorded_market<T>(run: impl FnOnce() -> T) -> T {
    replay(market_rows().into_iter(), 393, run)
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

mod portable {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/check_portable/consumer.rs"
    ));
}

type Files = BTreeMap<String, Vec<u8>>;

// Each run consumes a full month and exactly one locked-door branch. The
// imported walk replays fifteen extra clock receipts before its first step.
fn recorded_portable(input: Option<(&[u8], &[u8])>) -> Files {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let market = market_rows();
    let (pause, count) = match input {
        None => (296..303, 114),
        Some(_) => (362..384, 129),
    };
    let branch = market[pause].iter().chain(&market[384..393]).copied();
    let rows = MONTH.lines().map(entry).chain(branch);
    let mut files = Files::new();
    replay(rows, count, || {
        portable::play(&gpu, 64, input, |name, bytes| {
            assert!(files.insert(name.to_owned(), bytes.to_vec()).is_none());
            Ok(())
        })
        .unwrap();
    });
    files
}

#[test]
fn given_a_recorded_portable_cut_when_reopened_then_match_all_six_private_files() {
    let direct = recorded_portable(None);
    let resumed = recorded_portable(Some((&direct["cut.hcf"], &direct["walk.hcw"])));
    assert_eq!(direct.len(), 8);
    assert_eq!(resumed.len(), 8);
    assert!(direct["day30.txt"].starts_with(&direct["day15.txt"]));
    assert!(direct["day30.txt"].len() > direct["day15.txt"].len());
    assert!(direct["walk.hcw"] != direct["closed.hcw"]);
    for name in [
        "cut.hcf",
        "walk.hcw",
        "month.hcf",
        "closed.hcw",
        "day15.txt",
        "day30.txt",
    ] {
        println!("{name} {}", direct[name].len());
        assert!(direct[name] == resumed[name], "divergent {name}");
    }
}

#[test]
fn given_a_recorded_portable_cut_when_reading_then_measure_each_reader_and_phase() {
    let direct = recorded_portable(None);
    let queries = std::str::from_utf8(&direct["queries.csv"]).unwrap();
    let phases = std::str::from_utf8(&direct["phases.csv"]).unwrap();
    assert_eq!(queries.lines().count(), 401);
    assert!(queries.lines().nth(1).unwrap().starts_with("15,fast,0,"));
    assert!(queries.lines().nth(200).unwrap().starts_with("15,slow,99,"));
    assert!(queries.lines().nth(201).unwrap().starts_with("30,fast,0,"));
    assert!(queries.lines().last().unwrap().starts_with("30,slow,99,"));
    let phases: Vec<_> = phases
        .lines()
        .map(|l| l.split_once(',').unwrap().0)
        .collect();
    assert_eq!(
        phases,
        [
            "phase",
            "village15",
            "walk_pause",
            "walk_close",
            "village30",
            "total15",
            "total30",
            "total"
        ]
    );
}

#[test]
fn given_a_corrupt_portable_cut_when_reopening_then_never_publish_or_dispatch() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let error = replay(std::iter::empty(), 0, || {
        portable::play(&gpu, 64, Some((b"HCF1LE\r\n", &[])), |_, _| {
            panic!("published")
        })
    })
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn given_a_corrupt_portable_walk_when_reopening_then_reject_before_publication() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/no-such-worker", root).unwrap();
    let mut direct = recorded_portable(None);
    let mut damaged = direct.remove("walk.hcw").unwrap();
    damaged[8] ^= 1;
    let market = market_rows();
    // Replaying the village and reissuing the supply and meal plan is
    // necessary to reproduce the origin. No walk command may follow.
    let rows = market[303..366].iter().copied();
    let error = replay(rows, 63, || {
        portable::play(&gpu, 64, Some((&direct["cut.hcf"], &damaged)), |_, _| {
            panic!("published")
        })
    })
    .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}
