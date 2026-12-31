//! Shared historical projection for the two hardware checks.
use hermeneutic_core::village::{Day, Density, Plan, Village};
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub(super) const REFERENCE: &str = include_str!("../../../../eval/native/village.txt");

pub(super) fn cases(days: u32) -> Vec<Plan> {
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

/// Every field compared with the former engine, in its historical order.
pub(super) fn state(v: Village<'_>) -> Vec<u32> {
    let mut words = v.plan().words()[..5].to_vec();
    words.extend([v.living(), v.next()]);
    words.extend(v.totals());
    people(v, &mut words);
    balances(v, &mut words);
    for day in 0..v.days() {
        journal(v.day(day).unwrap(), &mut words)
    }
    words
}

fn digest_command() -> Command {
    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("/usr/bin/shasum");
        cmd.args(["-a", "256"]);
        cmd
    }
    #[cfg(not(target_os = "macos"))]
    Command::new("/usr/bin/sha256sum")
}

pub(super) fn digest(words: &[u32]) -> String {
    let mut proc = digest_command()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let raw: Vec<_> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    proc.stdin.take().unwrap().write_all(&raw).unwrap();
    let out = proc.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout[..64].to_vec()).unwrap()
}

pub(super) fn hash(v: Village<'_>) -> String {
    digest(&state(v))
}
