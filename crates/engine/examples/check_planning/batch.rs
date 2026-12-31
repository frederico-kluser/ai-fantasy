//! Fixed Planning rows, with a different owner per lane.
use hermeneutic_core::{Call, Decision, Error, LocalGpu, Refusal, Rule};

// No extra launches. Keep independent, valid controls at both sides of the
// routine threshold and test the same gain with three personal histories.
fn controls(words: &mut Vec<u32>, row: u32) {
    let owner = words[1];
    match row {
        7 => words[4] = 999,
        8 => words[4] = 1000,
        9..=11 => {
            words[16] = 1;
            words.extend([owner, (row != 10) as u32, 0, 9, 7500, 10000, 90, 1]);
            if row == 11 {
                words[16] = 2;
                words.extend([owner, 1, 0, 0, 1000, 10000, 95, 1]);
            }
        }
        _ => {}
    }
}

fn request(row: u32, n: u32) -> Result<Call, Error> {
    let owner = 1000 + row;
    let mut words = vec![
        1, owner, 100, 1, 1500, 0, 0, 500, 42, 8, 5, 1, 130, 1, 0, 0, 0,
    ];
    match row {
        1 => {
            words[16] = 9;
            words.extend([owner, 1, 0, 9, 6000, 10000, 100, 1].repeat(9));
        }
        2 => words[4] = 10001,
        3 => words[12] = 99,
        4 => {
            words[16] = 1;
            words.extend([7, 1, 0, 9, 6000, 10000, 100, 1]);
        }
        5 => words[15] = 1,
        6 => {
            words[0] = 2;
            words[14] = owner;
            words[15] = 4;
        }
        i if i + 2 == n => words.truncate(16),
        _ => controls(&mut words, row),
    }
    Call::new(Rule::Planning, &words)
}

fn accepted(row: u32) -> [u32; 15] {
    let (hunger, action) = match row {
        7 => (999, 0),
        8 => (1000, 1),
        9 => (1500, 3),
        _ => (1500, 1),
    };
    [
        1,
        1000 + row,
        100,
        1,
        hunger,
        0,
        42,
        8,
        5,
        1,
        130,
        1,
        action,
        0,
        0,
    ]
}

fn verify(row: u32, n: u32, reply: &Decision) {
    let expected = match row {
        1 => Some(Refusal::Capacity),
        2 => Some(Refusal::Range),
        3 => Some(Refusal::Time),
        4 => Some(Refusal::Denied),
        5 => Some(Refusal::Invalid),
        6 => Some(Refusal::Conflict),
        i if i + 2 == n => Some(Refusal::Invalid),
        _ => None,
    };
    assert_eq!(reply.rule, Rule::Planning);
    assert_eq!(reply.refusal, expected, "row {row}");
    if expected.is_some() {
        assert!(reply.values.is_empty());
    } else {
        assert_eq!(reply.values, accepted(row), "row {row}");
    }
}

pub(super) fn check(gpu: &LocalGpu, block: u32) -> Result<(), Error> {
    let calls = vec![request(0, 1)?; 1026];
    assert_eq!(gpu.evaluate(&[], block), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls, block), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls[..1], block - 1), Err(Error::Shape));
    println!("geometry width={block} rejected=0,1026,bad_width reason=Shape");
    for n in [1, 31, 32, 33, 1025] {
        let input = (0..n)
            .map(|row| request(row, n))
            .collect::<Result<Vec<_>, _>>()?;
        let batch = gpu.evaluate(&input, block)?;
        assert_eq!(batch.len(), n as usize);
        for (row, reply) in (0..n).zip(&batch) {
            verify(row, n, reply);
        }
        let refused = batch
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.refusal.map(|reason| (i, reason)))
            .collect::<Vec<_>>();
        println!(
            "batch width={block} rows={n} verified={} refused={refused:?}",
            batch.len() - refused.len()
        );
    }
    Ok(())
}
