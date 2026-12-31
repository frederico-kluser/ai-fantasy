//! Reduced dispatch audit. Reference event 91 comes from eval/native/history.txt.
use hermeneutic_core::{Call, Decision, Error, LocalGpu, Refusal, Rule};

const fn request(row: u32) -> [u32; 19] {
    [
        0, 0, 15, 0, 0, 0, 0, 0, 1, 91, row, 42, 3, 1, 7, 10, 0, 20, 0,
    ]
}

// Preserve the known one-row input and make an adjacent-row replay visible.
const _: () = assert!(request(0)[10] == 0 && request(1)[10] == 1 && request(1024)[10] == 1024);

fn expected(row: u32) -> [u32; 21] {
    [
        15, 0, 0, 0, 1713891541, 3781805453, 3159862348, 2600524760, 1, 91, row, 42, 3, 1, 7, 10,
        0, 20, 0, 1, 0,
    ]
}

fn verify(row: u32, n: u32, decision: &Decision) {
    assert_eq!(decision.rule, Rule::Timeline);
    let reason = match row {
        1 => Some(Refusal::Capacity),
        i if i + 2 == n => Some(Refusal::Invalid),
        _ => None,
    };
    assert_eq!(decision.refusal, reason, "row {row}");
    if reason.is_some() {
        assert!(decision.values.is_empty());
    } else {
        assert_eq!(decision.values, expected(row), "row {row}");
    }
}

// Use the raw rule to exercise the GPU capacity check beyond the typed API.
// Exactly 17 distinct events (170 words), with all nine header words intact.
fn over_capacity(row: u32) -> Result<Call, Error> {
    let mut words = [0; 179];
    let sample = request(row);
    words[..9].copy_from_slice(&sample[..9]);
    words[8] = 17;
    for (id, event) in (91..=107).zip(words[9..].as_chunks_mut::<10>().0) {
        event.copy_from_slice(&sample[9..]);
        event[0] = id;
    }
    Call::new(Rule::Timeline, &words)
}

fn call(row: u32, n: u32) -> Result<Call, Error> {
    if row == 1 {
        return over_capacity(row);
    }
    let words = request(row);
    if row + 2 == n {
        return Call::new(Rule::Timeline, &words[..18]);
    }
    Call::new(Rule::Timeline, &words)
}

fn geometry(gpu: &LocalGpu, width: u32) -> Result<(), Error> {
    let too_many = (0..1026)
        .map(|row| Call::new(Rule::Timeline, &request(row)))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(gpu.evaluate(&[], width), Err(Error::Shape));
    assert_eq!(gpu.evaluate(&too_many, width), Err(Error::Shape));
    println!("geometry width={width} rejected=0,1026 reason=Shape");
    Ok(())
}

pub(super) fn check(gpu: &LocalGpu, width: u32) -> Result<(), Error> {
    geometry(gpu, width)?;
    for n in [1, 31, 32, 33, 1025] {
        let input = (0..n)
            .map(|row| call(row, n))
            .collect::<Result<Vec<_>, _>>()?;
        let results = gpu.evaluate(&input, width)?;
        assert_eq!(results.len(), n as usize);
        for (row, decision) in (0..n).zip(&results) {
            verify(row, n, decision);
        }
        let refused: Vec<_> = results
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.refusal.map(|r| (i, r)))
            .collect();
        println!(
            "batch width={width} rows={n} verified={} refused={refused:?}",
            results.len() - refused.len()
        );
    }
    Ok(())
}
