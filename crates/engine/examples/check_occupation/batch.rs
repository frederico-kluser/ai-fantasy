//! Raw Geography rows. Distinct building IDs expose swapped or stale responses.
use hermeneutic_core::{Call, Decision, Error, LocalGpu, Refusal, Rule};

fn request(row: u32) -> [u32; 24] {
    let id = 1000 + row;
    [
        2, 100, 1, 0, 60, 2, 2, 11, 0, 1, 5, 0, 12, 1, 0, 5, 0, 2, 1, 0, 40, id, 1, 60,
    ]
}

fn excess() -> Vec<u32> {
    let mut words = vec![2, 100, 1, 0, 60, 1, 0, 17];
    for id in 0..17 {
        words.extend([id, 0, 6]);
    }
    words
}

fn call(row: u32, n: u32) -> Result<Call, Error> {
    let mut words = request(row);
    match row {
        1 => return Call::new(Rule::Geography, &excess()),
        2 => words[21] = 1,
        3 => words[22] = 2,
        4 => words[10] = 0,
        5 => words[2] = 2,
        i if i + 2 == n => return Call::new(Rule::Geography, &words[..23]),
        _ => {}
    }
    Call::new(Rule::Geography, &words)
}

fn verify(row: u32, n: u32, reply: &Decision) {
    let expected = match row {
        1 => Some(Refusal::Capacity),
        2 => Some(Refusal::Duplicate),
        3 => Some(Refusal::Missing),
        4 | 5 => Some(Refusal::Range),
        i if i + 2 == n => Some(Refusal::Invalid),
        _ => None,
    };
    assert_eq!(reply.rule, Rule::Geography);
    assert_eq!(reply.refusal, expected, "row {row}");
    if expected.is_some() {
        assert!(reply.values.is_empty());
    } else {
        let id = 1000 + row;
        let words = [
            2, 100, 1, 0, 60, 1, 0, 60, 0, 40, 2, 1, 0, 40, 40, id, 40, 60, 20,
        ];
        assert_eq!(reply.values, words, "row {row}");
    }
}

pub(super) fn check(gpu: &LocalGpu, block: u32) -> Result<(), Error> {
    let calls = vec![call(0, 1)?; 1026];
    assert_eq!(gpu.evaluate(&[], block), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls, block), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls[..1], block - 1), Err(Error::Shape));
    println!("geometry width={block} rejected=0,1026,bad_width reason=Shape");
    for n in [1, 31, 32, 33, 1025] {
        let input = (0..n)
            .map(|row| call(row, n))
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
