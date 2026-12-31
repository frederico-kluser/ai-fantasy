//! Each valid row echoes its own event ID, including the final partial block.
use hermeneutic_core::{Call, Error, LocalGpu, Refusal, Rule};

const FAULTS: [(usize, u32, Refusal); 12] = [
    (5, 11, Refusal::Missing),
    (6, 239, Refusal::Funds),
    (4, u32::MAX, Refusal::Range),
    (8, u32::MAX, Refusal::Range),
    (21, u32::MAX, Refusal::Range),
    (22, u32::MAX, Refusal::Range),
    (20, 0, Refusal::Range),
    (21, 0, Refusal::Range),
    (22, 0, Refusal::Range),
    (17, 1, Refusal::Range),
    (13, 2, Refusal::Range),
    (16, 100, Refusal::Time),
];

fn call(row: u32, n: u32) -> Call {
    let mut words = [
        3, 80, 0, 42, 5, 12, 500, 7, 10, 3, 9, row, 7, 1, 100, 0, 220, 0, 220, 1, 30, 3, 2,
    ];
    if let Some(&(at, value, _)) = row.checked_sub(1).and_then(|i| FAULTS.get(i as usize)) {
        words[at] = value;
    }
    let length = if row + 2 == n { 22 } else { words.len() };
    Call::new(Rule::Production, &words[..length]).unwrap()
}

fn reason(row: u32, n: u32) -> Option<Refusal> {
    if row + 2 == n {
        return Some(Refusal::Invalid);
    }
    FAULTS
        .get(row.checked_sub(1)? as usize)
        .map(|fault| fault.2)
}

pub(super) fn check(gpu: &LocalGpu, width: u32) {
    let excess = vec![call(0, 1); 1026];
    assert_eq!(gpu.evaluate(&[], width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&excess, width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&excess[..1], width - 1), Err(Error::Shape));
    println!("geometry width={width} rejected=0,1026,bad_width reason=Shape");
    for n in [1, 31, 32, 33, 1025] {
        let requests: Vec<_> = (0..n).map(|row| call(row, n)).collect();
        let replies = gpu.evaluate(&requests, width).unwrap();
        assert_eq!(replies.len(), n as usize);
        let mut refused = 0;
        for (row, reply) in (0..n).zip(replies) {
            assert_eq!(reply.rule, Rule::Production);
            assert_eq!(reply.refusal, reason(row, n), "row {row}");
            if reply.refusal.is_some() {
                refused += 1;
                assert!(reply.values.is_empty());
            } else {
                let words = [4, 220, 0, 42, 9, 0, 260, 7, 250, 9, row, 120, 4, 12, 240];
                assert_eq!(reply.values, words, "row {row}");
            }
        }
        println!(
            "batch width={width} rows={n} verified={} refused={refused}",
            n - refused
        );
    }
}
