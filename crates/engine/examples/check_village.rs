//! Real-device regression against the immutable historical projection.
//! Usage: check_village /path/to/hc-guard /path/to/reviewed.
use hermeneutic_core::{
    Error, Gpu, Output,
    village::{Density, Plan, Village},
};
#[path = "support/projection.rs"]
mod projection;
use projection::{REFERENCE, cases, hash};

fn inspect(batch: &Output, reverse: bool) {
    assert_eq!(batch.count(), 16);
    for (i, line) in REFERENCE.lines().enumerate() {
        let offset = if reverse { 15 - i } else { i };
        let world = batch.village(offset).unwrap();
        let goal = line
            .split_whitespace()
            .nth(if world.days() == 365 { 5 } else { 4 })
            .unwrap();
        assert_eq!(hash(world), goal, "case {i}");
    }
    println!("16 villages checked {:?}", batch.timing)
}

fn save(v: Village<'_>) -> Vec<u8> {
    let mut bytes = Vec::new();
    v.save(&mut bytes).unwrap();
    bytes
}

fn verify_history(g: &Gpu, june: &Output, full: &Output) {
    let mut data = save(june.village(3).unwrap());
    let obs = g.reopen(data.as_slice(), 128).unwrap();
    let resumed = obs.village(0).unwrap();
    assert_eq!(data, save(resumed));
    let mut plans: Vec<_> = (0..16).map(|i| (june.village(i).unwrap(), 365)).collect();
    plans[3].0 = resumed;
    let end = g.advance(&plans, 256).unwrap();
    inspect(&end, false);
    for i in 0..16 {
        let v = end.village(i).unwrap();
        assert_eq!(
            save(v),
            save(full.village(15 - i).unwrap()),
            "discontinuity {i}"
        );
    }
    data[1024] ^= 4;
    assert_eq!(g.reopen(data.as_slice(), 256).unwrap_err(), Error::Diverged);
    println!("verified checkpoints, replay, continuation and tamper detection")
}

fn verify_multiple(g: &Gpu, june: &Output, full: &Output) {
    let mut rows: Vec<_> = (0..64)
        .map(|i| save(june.village(15 - i % 16).unwrap()))
        .collect();
    let mut readers: Vec<_> = rows.iter().map(Vec::as_slice).collect();
    let verified = g.reopen_villages(&mut readers, 128).unwrap();
    for (i, data) in rows.iter().enumerate() {
        assert!(save(verified.village(i).unwrap()) == *data, "archive {i}");
    }
    let branch: Vec<_> = (32..64)
        .map(|i| (verified.village(i).unwrap(), 365))
        .collect();
    let next = g.advance(&branch, 256).unwrap();
    for i in 0..32 {
        assert!(
            save(next.village(i).unwrap()) == save(full.village(i % 16).unwrap()),
            "branch {i}"
        );
    }
    rows[63][1024] ^= 4;
    let mut tampered: Vec<_> = rows.iter().map(Vec::as_slice).collect();
    assert_eq!(
        g.reopen_villages(&mut tampered, 64).unwrap_err(),
        Error::Diverged
    );
    println!(
        "64 saved villages checked {:?} and 32 advances {:?}, changed final archive refused",
        verified.timing, next.timing
    )
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    let june = g.villages(&cases(181), 64).unwrap();
    inspect(&june, false);
    let mut plans = cases(365);
    plans.reverse();
    let full = g.villages(&plans, 128).unwrap();
    inspect(&full, true);
    verify_history(&g, &june, &full);
    verify_multiple(&g, &june, &full);
    let mut invalid = cases(365);
    invalid[2] = Plan::new(301, Density::Fair, [0, 0], 365);
    assert_eq!(g.villages(&invalid, 256).unwrap_err(), Error::Worker);
    println!("mixed invalid batch refused");
}
