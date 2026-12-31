//! Fixed receipts. Each valid lane echoes a distinct 64-bit occurrence ID.
use hermeneutic_core::{Call, Decision, Error, LocalGpu, Refusal, Rule};

const INPUT: &[u32] = &[
    0, 130, 0, 100, 0, 91, 42, 3, 7, 8, 3, 17, 42, 0, 3, 0, 1500, 0, 0, 0, 0, 42, 1, 0, 0, 0, 0, 0,
    0, 99, 42, 2, 0, 0, 0, 0, 0, 0, 1, 66, 0, 17, 7, 1, 1, 130, 0,
];
const OUTPUT: &[u32] = &[
    0, 130, 0, 30, 91, 1, 66, 0, 0, 2, 7, 0, 3, 5000, 0, 0, 3, 17, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 1,
    0, 10, 17, 3, 3000, 10000, 5, 0, 99, 2, 0, 0, 0, 0, 0, 0, 5, 0,
];
const FAULTS: [(usize, u32, Refusal); 10] = [
    (9, 7, Refusal::Conflict),
    (20, 17, Refusal::Duplicate),
    (0, 9, Refusal::Unknown),
    (14, 5, Refusal::Range),
    (15, 17, Refusal::Invalid),
    (3, 131, Refusal::Time),
    (44, 2, Refusal::Range),
    (19, 10001, Refusal::Range),
    (2, 2, Refusal::Range),
    (45, 129, Refusal::Time),
];

fn limit(cast: u32, events: u32) -> Vec<u32> {
    let mut words = INPUT[..10].to_vec();
    words.push(cast);
    for id in 0..cast {
        words.extend([id, 42, 0, 0, 0, 0, 0, 0, 0]);
    }
    words.push(events);
    for id in 0..events {
        words.extend([id, 0, 0, 7, 1, 1, 130, 0]);
    }
    words
}

fn request(row: u32, n: u32) -> Call {
    let mut words = INPUT.to_vec();
    words[40] = row;
    match row {
        1..=10 => {
            let (index, fault, _) = FAULTS[row as usize - 1];
            words[index] = fault;
        }
        11 => words = limit(9, 16),
        12 => words = limit(8, 17),
        i if i + 2 == n => words.truncate(46),
        _ => {}
    }
    Call::new(Rule::Encounter, &words).unwrap()
}

fn verify(row: u32, n: u32, reply: &Decision) {
    let reason = match row {
        1..=10 => Some(FAULTS[row as usize - 1].2),
        11 | 12 => Some(Refusal::Capacity),
        i if i + 2 == n => Some(Refusal::Invalid),
        _ => None,
    };
    assert_eq!(reply.rule, Rule::Encounter);
    assert_eq!(reply.refusal, reason, "row {row}");
    if reason.is_some() {
        assert!(reply.values.is_empty());
    } else {
        let mut expected = OUTPUT.to_vec();
        expected[7] = row;
        assert_eq!(reply.values, expected, "row {row}");
    }
}

fn geometry(gpu: &LocalGpu, width: u32) {
    let calls = vec![request(0, 1); 1026];
    assert_eq!(gpu.evaluate(&[], width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls, width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls[..1], width - 1), Err(Error::Shape));
    let max = Call::new(Rule::Encounter, &limit(8, 16)).unwrap();
    let mut expected = vec![0, 130, 0, 30, 91, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8];
    for id in 0..8 {
        expected.extend([id, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    let quiet = Decision {
        rule: Rule::Encounter,
        refusal: None,
        values: expected,
    };
    assert_eq!(gpu.evaluate(&[max], width).unwrap(), [quiet]);
    println!(
        "geometry width={width} cast=8 events=16 phase=Conflict branch_mismatch=2 rejected=0,1026,bad_width reason=Shape"
    );
}

pub(super) fn check(gpu: &LocalGpu, width: u32) {
    geometry(gpu, width);
    for n in [1, 31, 32, 33, 1025] {
        let calls: Vec<_> = (0..n).map(|row| request(row, n)).collect();
        let batch = gpu.evaluate(&calls, width).unwrap();
        assert_eq!(batch.len(), n as usize);
        for (row, reply) in (0..n).zip(&batch) {
            verify(row, n, reply);
        }
        let refused = batch.iter().filter(|r| r.refusal.is_some()).count();
        let verified = batch.len() - refused;
        println!("batch width={width} rows={n} verified={verified} refused={refused}");
    }
}
