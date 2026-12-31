//! Raw mixed Planning rows. Distinct pause times detect stale or exchanged lanes.
use hermeneutic_core::{Call, Decision, Error, LocalGpu, Refusal, Rule};

fn observation(row: u32) -> [u32; 13] {
    match row {
        1 => [4, 100, 0, 130, 0, 100, 0, 0, 0, 0, 4, 135, 0],
        4 => [4, 100, 0, 130, 0, 135, 0, 1, 135, 0, 2, 135, 0],
        5 => [4, 100, 0, 130, 0, 100, 0, 0, 99, 0, 1, 135, 0],
        6 => [4, 100, 0, 130, 0, 100, 0, 0, 0, 0, 2, 115, 0],
        7 => [4, 100, 0, 130, 0, 135, 0, 1, 135, 0, 1, 135, 0],
        8 => [4, 100, 0, 130, 0, 100, 0, 0, 0, 0, 3, 137, 0],
        _ => [4, 100, 0, 130, 0, 100, 0, 0, 0, 0, 3, 129, 0],
    }
}

fn request(row: u32, n: u32) -> Result<Call, Error> {
    let mut pause = [3, 100, 1, 1500, 1, 100, 1, 1600, 1, 110 + row, 1];
    match row {
        1 | 4..=9 => return Call::new(Rule::Planning, &observation(row)),
        2 => pause[3] = 100,
        3 => pause[9] = 99,
        i if i + 2 == n => return Call::new(Rule::Planning, &pause[..10]),
        _ => {}
    }
    Call::new(Rule::Planning, &pause)
}

fn verify(row: u32, n: u32, reply: &Decision) {
    let expected = match row {
        1 => Some(Refusal::Range),
        2 | 3 | 9 => Some(Refusal::Time),
        4 => Some(Refusal::Conflict),
        5 => Some(Refusal::Invalid),
        i if i + 2 == n => Some(Refusal::Invalid),
        _ => None,
    };
    assert_eq!(reply.rule, Rule::Planning);
    assert_eq!(reply.refusal, expected, "row {row}");
    if expected.is_some() {
        assert!(reply.values.is_empty());
        return;
    }
    let words = match row {
        6 => [4, 2, 115, 0, 0],
        7 => [4, 1, 135, 0, 1],
        8 => [4, 3, 137, 0, 0],
        _ => [3, 1, 110 + row, 1, 1],
    };
    assert_eq!(reply.values, words, "row {row}");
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
