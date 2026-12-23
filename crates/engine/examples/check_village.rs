//! Real-device regression against the immutable historical projection.
//! Usage: check_village /path/to/hc-guard /path/to/reviewed.
use hermeneutic_core::{
    Error, Gpu, Output,
    village::{Day, Density, Plan, Village},
};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const REFERENCE: &str = include_str!("../../../eval/native/village.txt");

fn cases(days: u32) -> Vec<Plan> {
    let density = [
        Density::Quiet,
        Density::Routine,
        Density::Fair,
        Density::Crisis,
    ];
    REFERENCE
        .lines()
        .map(|line| {
            let mut values = line
                .split_whitespace()
                .take(4)
                .map(|v| v.parse::<u32>().unwrap());
            let [n, d, lo, hi] = std::array::from_fn(|_| values.next().unwrap());
            Plan::new(n, density[d as usize], [lo, hi], days)
        })
        .collect()
}

fn people(v: Village<'_>, words: &mut Vec<u32>) {
    for i in 0..v.population() {
        let p = v.resident(i).unwrap();
        words.extend([
            p.home,
            p.name,
            p.age_days,
            p.workplace.unwrap_or(u32::MAX),
            p.child.unwrap_or(u32::MAX),
            p.occupation,
            p.dead.into(),
        ]);
    }
    for i in 0..v.population() {
        let p = v.resident(i).unwrap();
        if !p.dead {
            words.push(i);
            words.extend(p.experience);
            words.push(p.last.unwrap_or(u32::MAX))
        }
    }
}

fn balances(v: Village<'_>, words: &mut Vec<u32>) {
    for i in 0..v.households() {
        let h = v.household(i).unwrap();
        for (kind, qty) in [0, 4, 5].into_iter().zip(h.balance) {
            words.extend([i, kind, qty])
        }
    }
    for i in 0..v.population() {
        if let Some(b) = v.business(i) {
            let k = i + v.households();
            words.extend([k, 0, b.cash, k, 1, b.grain])
        }
    }
}

fn journal(day: Day<'_>, words: &mut Vec<u32>) {
    let counts = day.counts();
    words.extend(counts);
    words.extend((0..counts[1]).map(|j| day.turn(j).unwrap()));
    for j in 0..counts[2] {
        let c = day.choice(j).unwrap();
        words.extend([
            c.actor,
            c.contact.unwrap_or(511),
            c.kind,
            c.initiated.into(),
        ]);
        if c.initiated {
            assert_eq!(c.contact, c.met)
        }
    }
    for j in 0..counts[7] {
        let p = day.purchase(j).unwrap();
        words.extend([p.event, p.household, p.vendor, p.buyer, p.cost, p.score]);
    }
    words.extend(day.phases());
    words.extend((0..counts[12]).map(|j| day.shock(j).unwrap()));
    words.push(day.rotation()[0])
}

fn hash(v: Village<'_>) -> String {
    let mut words = v.plan().words()[..5].to_vec();
    words.extend([v.living(), v.next()]);
    words.extend(v.totals());
    people(v, &mut words);
    balances(v, &mut words);
    for day in 0..v.days() {
        journal(v.day(day).unwrap(), &mut words)
    }
    let mut proc = Command::new("/usr/bin/sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let raw: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    proc.stdin.take().unwrap().write_all(&raw).unwrap();
    let out = proc.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout[..64].to_vec()).unwrap()
}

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
    let mut invalid = cases(365);
    invalid[2] = Plan::new(301, Density::Fair, [0, 0], 365);
    assert_eq!(g.villages(&invalid, 256).unwrap_err(), Error::Worker);
    println!("mixed invalid batch refused");
}
