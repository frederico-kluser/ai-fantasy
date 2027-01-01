//! FUT-07. Rank private alternatives, then check the selected action at
//! its deadline against the observed world. A permit never moves money.
use crate::{Check, Fault, Page, require};

const HEADER: u32 = 16;
const OFFER: u32 = 16;
const LOG: u32 = 4;
const ROW: u32 = 7;
const CHECK: u32 = 35;
const EDGE: u32 = 5;

fn option(i: u32) -> u32 {
    HEADER + OFFER * i
}

fn validate(p: &Page) -> Check {
    require(p.len() >= HEADER, Fault::Invalid)?;
    require(p.get(14) <= 16 && p.get(15) < 64, Fault::Capacity)?;
    require(
        p.len() == option(p.get(14)) + LOG * p.get(15),
        Fault::Invalid,
    )?;
    require(p.get(2) > 0 && p.get(3) > 0, Fault::Invalid)?;
    require(p.get(1) == p.get(11), Fault::Denied)?;
    require(p.get(4) == p.get(12) && p.get(9) > p.get(4), Fault::Time)?;
    require(p.get(6) <= 10000 && p.get(7) < 3600, Fault::Range)?;
    require((p.get(13) as i32).unsigned_abs() <= 1000, Fault::Range)
}

fn terms(p: &Page, i: u32, k: u32) -> Check {
    require(p.get(k) > 0 && p.get(k + 1) < 4, Fault::Invalid)?;
    for j in 0..i {
        require(p.get(k) != p.get(option(j)), Fault::Duplicate)?;
    }
    require(p.get(k + 4) < p.get(k + 5) && p.get(k + 6) > 0, Fault::Time)?;
    for j in 7..12 {
        require(p.get(k + j) <= 10000, Fault::Range)?;
    }
    require(p.get(k + 12) < 8 && p.get(k + 15) <= 1, Fault::Invalid)
}

// Keep signed failures visible until the corresponding map or offer changes.
fn learned(p: &Page, k: u32) -> bool {
    let start = option(p.get(14));
    for j in 0..p.get(15) {
        let h = start + j * LOG;
        if p.get(h) != p.get(k) {
            continue;
        }
        let reason = p.get(h + 3);
        if reason == 2 && p.get(h + 2) == p.get(10) {
            return true;
        }
        if matches!(reason, 5..=7 | 9) && p.get(h + 1) == p.get(k + 3) {
            return true;
        }
    }
    false
}

fn excluded(p: &Page, k: u32) -> u32 {
    let known = p.get(k + 12);
    if known & 1 == 0 {
        return 1;
    }
    if known & 2 == 0 {
        return 2;
    }
    if known & 4 == 0 {
        return 3;
    }
    if learned(p, k) {
        return 4;
    }
    if p.get(k + 15) == 0 {
        return 5;
    }
    if p.get(k + 7) > p.get(8) {
        return 6;
    }
    if p.get(6) == 0 {
        return 7;
    }
    0
}

// V1 uses 3600 utility points per hour, 100 per coin. A civil
// second costs one point, including the wait before opening.
fn quote(p: &mut Page, k: u32) -> Check {
    p.put(p.get(k))?;
    let reason = excluded(p, k);
    if reason != 0 {
        return p.emit([reason, 0, 0, 0, 0, 0]);
    }
    let arrival = p.get(k + 14);
    require(arrival >= p.get(4), Fault::Time)?;
    let start = arrival.max(p.get(k + 4));
    let end = start.checked_add(p.get(k + 6)).ok_or(Fault::Range)?;
    if end > p.get(k + 5) {
        return p.emit([8, end, 0, 0, 0, 0]);
    }
    let time = end - p.get(4);
    let price = p.get(k + 7) * 100;
    let caution = (10000 + p.get(13) as i32) as u32;
    let risk = p.get(k + 11) * caution / 10000;
    let cost = time as i64 + price as i64 + p.get(k + 10) as i64 + risk as i64;
    let benefit = p.get(6).min(p.get(k + 8)) + p.get(k + 9);
    let value = benefit as i64 - cost;
    require(value >= i32::MIN as i64, Fault::Range)?;
    p.emit([0, end, time, price, risk, value as u32])
}

fn select(p: &Page) -> u32 {
    let mut best = 0;
    let mut score = 0;
    let mut id = 0;
    for i in 0..p.get(14) {
        let r = 6 + ROW * i;
        let value = p.output(r + 6) as i32;
        if value > score || (value == score && p.output(r) < id) {
            best = i + 1;
            score = value;
            id = p.output(r);
        }
    }
    best
}

fn plan(p: &mut Page) -> Check {
    validate(p)?;
    p.emit([0, 0, 0, p.get(3), p.get(9), 0])?;
    for i in 0..p.get(14) {
        let k = option(i);
        terms(p, i, k)?;
        quote(p, k)?;
    }
    let winner = select(p);
    if winner == 0 {
        return Ok(());
    }
    let i = winner - 1;
    let k = option(i);
    p.fill(1, winner);
    let arrival = p.get(k + 14);
    if arrival > p.get(4) {
        require(p.get(15) < 63, Fault::Capacity)?;
        p.fill(2, 1);
        p.fill(4, arrival);
    } else {
        p.fill(2, 2);
        p.fill(4, p.output(6 + ROW * i + 2));
        p.fill(5, p.get(k));
    }
    Ok(())
}

fn identical(p: &Page, k: u32, j: u32) -> bool {
    for i in 0..EDGE {
        if p.get(k + i) != p.get(j + i) {
            return false;
        }
    }
    true
}

fn present(p: &Page, k: u32) -> bool {
    let base = CHECK + EDGE * p.get(26);
    for j in 0..p.get(27) {
        if identical(p, k, base + j * EDGE) {
            return true;
        }
    }
    false
}

// Revalidate the exact itinerary. Stop at the first lost edge, even
// when the physical map contains a different path to the same place.
fn travel(p: &mut Page) -> Check<bool> {
    let mut here = p.get(5);
    for i in 0..p.get(26) {
        let k = CHECK + i * EDGE;
        require(p.get(k + 1) == here, Fault::Conflict)?;
        if !present(p, k) {
            return Ok(false);
        }
        here = p.get(k + 2);
        p.fill(2, here);
    }
    require(here == p.get(11), Fault::Conflict)?;
    Ok(true)
}

fn held(p: &Page) -> bool {
    p.get(14) == 0
        || (p.get(22) == p.get(14)
            && p.get(23) == p.get(1)
            && p.get(24) == p.get(9)
            && p.get(25) >= p.get(13))
}

fn changed(p: &Page) -> bool {
    p.get(10) != p.get(16)
        || p.get(12) != p.get(17)
        || p.get(28) != p.get(31)
        || p.get(29) != p.get(32)
        || p.get(30) != p.get(33)
        || p.get(11) != p.get(34)
}

fn refusal(p: &Page) -> u32 {
    if p.get(20) != 0 {
        return 3;
    }
    if p.get(18) == 0 {
        return 5;
    }
    if changed(p) {
        return 6;
    }
    if p.get(19) == 0 {
        return 7;
    }
    if p.get(12) > p.get(21) {
        return 8;
    }
    if !held(p) {
        return 9;
    }
    0
}

fn evidence(p: &Page) -> Check {
    require(p.len() >= CHECK, Fault::Invalid)?;
    require(p.get(26) <= 15 && p.get(27) <= 32, Fault::Capacity)?;
    require(
        p.len() == CHECK + EDGE * (p.get(26) + p.get(27)),
        Fault::Invalid,
    )?;
    require(p.get(6) <= 2 && p.get(8) <= 1, Fault::Invalid)?;
    require(p.get(7) > p.get(4), Fault::Time)?;
    for j in 18..21 {
        require(p.get(j) <= 1, Fault::Invalid)?;
    }
    if p.get(6) != 0 {
        require(p.get(9) == p.get(15), Fault::Conflict)?;
    }
    Ok(())
}

fn check(p: &mut Page) -> Check {
    evidence(p)?;
    let next = p.get(3).checked_add(1).ok_or(Fault::Range)?;
    p.emit([1, 0, p.get(5), p.get(7) - p.get(4), next, 0, 0, p.get(21)])?;
    if p.get(6) == 0 {
        p.fill(1, 1);
        return Ok(());
    }
    if p.get(8) == 0 {
        p.fill(1, 4);
        return Ok(());
    }
    if !travel(p)? {
        p.fill(1, 2);
        return Ok(());
    }
    let why = refusal(p);
    p.fill(1, why);
    if why == 0 && p.get(6) == 1 {
        require(p.get(13) > p.get(7), Fault::Time)?;
        p.fill(5, p.get(13));
        p.fill(6, p.get(9));
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    match p.get(0) {
        0 => plan(p),
        1 => check(p),
        _ => Err(Fault::Unknown),
    }
}
