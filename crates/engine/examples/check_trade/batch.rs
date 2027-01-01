//! Frozen independent rows. Each success echoes a different high event word.
use hermeneutic_core::{Call, Error, LocalGpu, Refusal, Rule};

const CASH: &[u32] = &[
    0, 4, 21599, 0, 42, 1, 0, 260, 7, 250, 12, 0, 10, 21600, 0, 0, 0, 4, 7, 1, 7, 21600, 0, 42, 4,
];
const CREDIT: &[u32] = &[
    1, 4, 21599, 0, 42, 1, 0, 260, 7, 250, 12, 0, 10, 21600, 0, 22000, 0, 4, 7, 1, 7, 21600, 0, 42,
    4,
];
const PAY: &[u32] = &[
    2, 5, 21600, 0, 42, 0, 0, 260, 7, 250, 12, 0, 10, 22010, 0, 22000, 0, 42, 7, 21600, 0, 21601,
    0, 10,
];
const EAT: &[u32] = &[3, 12, 0, 7, 21600, 0, 1, 7, 21601, 0, 1500, 250];
const SMALL: &[u32] = &[3, 12, 0, 7, 21600, 0, 1, 7, 21601, 0, 1199, 3599];

const FAULTS: [(&[u32], usize, u32, Refusal); 17] = [
    (CASH, 5, 0, Refusal::Missing),
    (CASH, 9, 9, Refusal::Funds),
    (CASH, 7, u32::MAX, Refusal::Range),
    (CASH, 12, 0, Refusal::Range),
    (CASH, 24, 2, Refusal::Denied),
    (CASH, 20, 8, Refusal::Conflict),
    (CASH, 21, 21599, Refusal::Time),
    (CASH, 19, 2, Refusal::Range),
    (CASH, 15, 1, Refusal::Invalid),
    (EAT, 6, 0, Refusal::Duplicate),
    (EAT, 11, 3600, Refusal::Range),
    (EAT, 7, 8, Refusal::Denied),
    (EAT, 8, 21599, Refusal::Time),
    (PAY, 19, 21601, Refusal::Time),
    (PAY, 23, 0, Refusal::Duplicate),
    (PAY, 17, 44, Refusal::Conflict),
    (CREDIT, 0, 5, Refusal::Range),
];

fn row(i: u32, n: u32) -> (Call, Option<Refusal>) {
    let make = |words: &[u32]| Call::new(Rule::Trade, words).unwrap();
    if i + 2 == n {
        return (make(&CASH[..24]), Some(Refusal::Invalid));
    }
    if let Some(&(input, k, value, why)) = i.checked_sub(1).and_then(|j| FAULTS.get(j as usize)) {
        let mut words = input.to_vec();
        words[k] = value;
        return (make(&words), Some(why));
    }
    let mut words = [CASH, CREDIT, PAY, EAT, SMALL][i as usize % 5].to_vec();
    let high = if words[0] == 3 { 2 } else { 11 };
    words[high] = i;
    (make(&words), None)
}

fn receipt(i: u32) -> Vec<u32> {
    match i % 5 {
        0 => vec![
            0, 5, 21600, 0, 42, 0, 0, 270, 7, 240, 12, i, 10, 0, 0, 10, 0,
        ],
        1 => vec![
            1, 5, 21600, 0, 42, 0, 0, 260, 7, 250, 12, i, 10, 22000, 0, 0, 10,
        ],
        2 => vec![
            2, 6, 22010, 0, 42, 0, 0, 270, 7, 240, 12, i, 10, 22000, 0, 10, 0,
        ],
        3 => vec![3, 12, i, 7, 21601, 0, 0, 300, 250],
        _ => vec![3, 12, i, 7, 21601, 0, 0, 0, 0],
    }
}

pub(super) fn check(gpu: &LocalGpu, width: u32) {
    let excess = vec![row(0, 1).0; 1026];
    assert_eq!(gpu.evaluate(&[], width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&excess, width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&excess[..1], width - 1), Err(Error::Shape));
    println!("geometry width={width} rejected=0,1026,bad_width reason=Shape");
    for n in [1, 31, 32, 33, 1025] {
        let (requests, expected): (Vec<_>, Vec<_>) = (0..n).map(|i| row(i, n)).unzip();
        let replies = gpu.evaluate(&requests, width).unwrap();
        assert_eq!(replies.len(), n as usize);
        let mut refused = 0;
        for (i, (reply, reason)) in (0..n).zip(replies.into_iter().zip(expected)) {
            assert_eq!(reply.rule, Rule::Trade);
            assert_eq!(reply.refusal, reason, "row {i}");
            if reason.is_some() {
                refused += 1;
                assert!(reply.values.is_empty());
            } else {
                assert_eq!(reply.values, receipt(i), "row {i}");
            }
        }
        println!(
            "batch width={width} rows={n} verified={} refused={refused}",
            n - refused
        );
    }
}
