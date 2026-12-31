//! Keep adjacent rows distinguishable, including the tail of a partial block.
use hermeneutic_core::{Call, Decision, Error, LocalGpu, Refusal, Rule};

fn request(row: u32) -> [u32; 22] {
    // Frozen 12-second, two-hop route. Only the high word of departure varies.
    [
        1, 0, 2, 10, row, 3, 3, 17, 0, 2, 25, 0, 9, 0, 1, 7, 0, 0, 1, 2, 5, 0,
    ]
}

fn oversized() -> Vec<u32> {
    let mut words = vec![1, 0, 1, 0, 0, 2, 33];
    for i in 0..33 {
        words.extend([i, 0, 1, 1, 0]);
    }
    words
}

fn call(row: u32, n: u32) -> Result<Call, Error> {
    let mut words = request(row);
    match row {
        1 => return Call::new(Rule::Geography, &oversized()),
        2 => words[17] = 9,
        3 => words[20] = 0,
        4 => words[19] = 3,
        5 => words[5] = 17,
        i if i + 2 == n => return Call::new(Rule::Geography, &words[..21]),
        _ => {}
    }
    Call::new(Rule::Geography, &words)
}

fn verify(row: u32, n: u32, result: &Decision) {
    assert_eq!(result.rule, Rule::Geography);
    let reason = match row {
        1 | 5 => Some(Refusal::Capacity),
        2 => Some(Refusal::Duplicate),
        3 => Some(Refusal::Range),
        4 => Some(Refusal::Missing),
        i if i + 2 == n => Some(Refusal::Invalid),
        _ => None,
    };
    assert_eq!(result.refusal, reason, "row {row}");
    if reason.is_some() {
        assert!(result.values.is_empty());
    } else {
        assert_eq!(result.values, [1, 10, row, 22, row, 9, 0], "row {row}");
    }
}

pub(super) fn check(gpu: &LocalGpu, block: u32) -> Result<(), Error> {
    let calls = vec![call(0, 1)?; 1026];
    assert_eq!(gpu.evaluate(&[], block), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls, block), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&calls[..1], block - 1), Err(Error::Shape));
    println!(
        "geometry width={block} invalid=0,1026,{} reason=Shape",
        block - 1
    );
    for n in [1, 31, 32, 33, 1025] {
        let input = (0..n)
            .map(|row| call(row, n))
            .collect::<Result<Vec<_>, _>>()?;
        let batch = gpu.evaluate(&input, block)?;
        assert_eq!(batch.len(), n as usize);
        for (row, result) in (0..n).zip(&batch) {
            verify(row, n, result);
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
