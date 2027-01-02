//! OFC-02. One forecourt, two trained providers and a serial station.
//! All references into the canonical census are one-based.
use crate::{Check, Fault, Page, require};

const DAY: u32 = 86400;
const HOUR: u32 = 3600;
const FULL: u32 = 10000 * HOUR;
const NONE: u32 = u32::MAX;

fn resident(i: u32) -> u32 {
    12 + (i - 1) * 12
}

fn record(i: u32) -> u32 {
    41 + (i - 1) * 4
}

// Mode, day origin, place, inputs, stalls, notices, outside option,
// provider positions, previous working hours, last station use, reserved.
fn header(p: &mut Page) -> Check {
    require(p.len() == 1212 && p.get(11) == 0, Fault::Invalid)?;
    require(p.get(1).is_multiple_of(DAY), Fault::Time)?;
    let end = p.get(1).checked_add(DAY).ok_or(Fault::Time)?;
    require(p.get(10) <= end - DAY + 21600, Fault::Time)?;
    require((1..=3).contains(&p.get(9)), Fault::Time)?;
    require(p.get(2) > 0 && p.get(2) != NONE, Fault::Invalid)?;
    require(p.get(4) <= 2 && p.get(5) <= p.get(4), Fault::Range)?;
    require(p.get(6) <= 10000, Fault::Range)?;
    p.emit([p.get(0), p.get(1), p.get(2)])?;
    p.emit([0; 38])
}

// ID, available cash, wear, work today, usage since repair at dawn,
// travel both ways, calendar bounds, aptitude, hunger after work, meals.
fn census(p: &mut Page) -> Check {
    let mut needs = 0;
    for i in 1..=100 {
        let k = resident(i);
        require(i == 1 || p.get(k - 12) < p.get(k), Fault::Duplicate)?;
        require(p.get(k) != NONE && p.get(k + 9) <= 10000, Fault::Invalid)?;
        let wear = p.get(k + 2);
        require(wear == NONE || wear <= FULL, Fault::Range)?;
        require(p.get(k + 3) <= HOUR * p.get(9), Fault::Time)?;
        require(p.get(k + 4) <= p.get(1), Fault::Time)?;
        require(p.get(k + 7) <= p.get(k + 8), Fault::Time)?;
        require(p.get(k + 10) <= FULL && p.get(k + 11) < 32, Fault::Range)?;
        let used = if wear == NONE {
            0
        } else {
            p.get(k + 3) + p.get(k + 4)
        };
        let demand = used >= 1800 && wear >= 1000 * HOUR;
        needs += u32::from(demand);
        p.emit([p.get(k), used, u32::from(demand), used])?;
    }
    p.fill(6, needs);
    Ok(())
}

// Protect a whole trip between meals, including the longest possible wait.
fn present(p: &Page, i: u32) -> bool {
    let k = resident(i);
    p.get(k + 5) <= 900
        && p.get(k + 6) <= 900
        && p.get(k + 7) <= p.get(1) + 21600
        && p.get(k + 8) >= p.get(1) + 24300
}

fn candidate(p: &Page, a: u32, b: u32) -> Check<u32> {
    let mut best = 0;
    for i in 1..=100 {
        let k = resident(i);
        if i == a || i == b || !present(p, i) {
            continue;
        }
        if p.get(k + 2) == NONE || p.get(k + 3) != 0 {
            continue;
        }
        if best == 0 || p.get(k + 9) > p.get(resident(best) + 9) {
            best = i;
        }
    }
    require(best != 0, Fault::Missing)?;
    Ok(best)
}

fn school(p: &mut Page) -> Check {
    require(p.get(1) | p.get(7) | p.get(8) == 0, Fault::Conflict)?;
    require(p.get(3) >= 2, Fault::Missing)?;
    let teacher = candidate(p, 0, 0)?;
    let first = candidate(p, teacher, 0)?;
    let second = candidate(p, teacher, first)?;
    p.fill(3, teacher);
    p.fill(4, first);
    p.fill(5, second);
    p.fill(8, 22500);
    Ok(())
}

// Calculate at the meeting, never using the four later meal outcomes.
fn hungry(p: &Page, k: u32) -> bool {
    let elapsed = 17280 - HOUR * p.get(9);
    let before = (p.get(k + 10) + elapsed * 250).min(FULL);
    let relief = (p.get(k + 11) & 1) * 1200 * HOUR;
    before.saturating_sub(relief) + (22500 - 17280) * 250 >= 1000 * HOUR
}

fn eligibility(p: &Page, n: u32) -> u32 {
    if n >= p.get(4) {
        return 0;
    }
    let i = p.get(7 + n);
    if !present(p, i) || p.get(resident(i) + 2) == NONE {
        return 4;
    }
    if p.get(3) == 0 {
        return 5;
    }
    if p.output(6) == 0 {
        return 1;
    }
    3
}

fn quote(p: &mut Page, n: u32, rival: bool) {
    let i = p.get(7 + n);
    let slot = 9 + n * 7;
    let mut status = eligibility(p, n);
    let mut price = 0;
    if status == 3 {
        price = 7 + p.output(6).min(2) + u32::from(hungry(p, resident(i)));
        if rival {
            price -= 3;
        }
        if price <= p.get(6) {
            status = 2;
        }
    }
    let sent = status == 3 && n < p.get(5);
    p.fill(slot, price);
    p.fill(slot + 1, sent.into());
    p.fill(slot + 2, status);
    p.fill(slot + 6, if status == 3 { 600 } else { 0 });
}

// Each customer sees just the posted bids. A repeat appointment requires
// a 300-second reset, whereas a waiting rival can use the station immediately.
fn choose(p: &Page, customer: u32) -> u32 {
    let mut choice = 0;
    let mut best = NONE;
    for n in 0..2 {
        let s = 9 + 7 * n;
        let price = p.output(s);
        if p.output(s + 1) == 0 || p.get(resident(customer) + 1) < price {
            continue;
        }
        let score = price + 3 * p.output(s + 3);
        if score < best {
            choice = s;
            best = score;
        }
    }
    choice
}

fn deliver(p: &mut Page, i: u32, s: u32) -> Check {
    let job = p.output(7);
    let k = 23 + job * 9;
    let price = p.output(s);
    let provider = p.get(if s == 9 { 7 } else { 8 });
    let paid = p.output(s + 5) + price;
    let cash = p
        .get(resident(provider) + 1)
        .checked_add(paid)
        .ok_or(Fault::Range)?;
    let wait = 300 * (job + p.output(s + 3));
    let start = p.get(1) + 22500 + wait;
    p.fill(k, i);
    p.fill(k + 1, provider);
    p.fill(k + 2, start);
    p.fill(k + 3, start + 300);
    p.fill(k + 4, price);
    p.fill(k + 5, p.get(resident(i) + 1) - price);
    p.fill(k + 6, cash);
    p.fill(k + 7, wait);
    p.fill(k + 8, 0); // restored tool, conditional on a successful OFC-01 receipt
    p.fill(record(i) + 3, 0);
    p.fill(7, job + 1);
    p.fill(s + 3, p.output(s + 3) + 1);
    p.fill(s + 4, p.output(s + 4) + 300);
    p.fill(s + 5, paid);
    p.fill(s + 6, p.output(s + 6) - 300);
    Ok(())
}

fn market(p: &mut Page) -> Check {
    let a = p.get(7);
    let b = p.get(8);
    require(
        (1..=100).contains(&a) && (1..=100).contains(&b),
        Fault::Missing,
    )?;
    require(a != b && p.get(1) > 0, Fault::Conflict)?;
    p.fill(4, a);
    p.fill(5, b);
    let competition = p.get(5) == 2 && eligibility(p, 0) == 3 && eligibility(p, 1) == 3;
    quote(p, 0, competition);
    quote(p, 1, competition);
    for i in 1..=100 {
        if p.output(7) >= p.get(3).min(2) {
            break;
        }
        if i == a || i == b || p.output(record(i) + 2) == 0 || !present(p, i) {
            continue;
        }
        let winner = choose(p, i);
        if winner != 0 {
            deliver(p, i, winner)?;
        }
    }
    Ok(())
}

// Retrospective coordinator view. The journal is never passed to market().
fn label(p: &mut Page) -> Check {
    require((3..=63).contains(&p.len()), Fault::Capacity)?;
    require(
        p.get(1) != NONE && (1..=60).contains(&p.get(2)),
        Fault::Range,
    )?;
    let mut count = 0;
    for k in 3..p.len() {
        require(p.get(k) != NONE, Fault::Invalid)?;
        count += u32::from(p.get(k) == p.get(1));
    }
    p.emit([p.get(1), count, u32::from(count >= p.get(2))])
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    if p.get(0) == 2 {
        return label(p);
    }
    header(p)?;
    census(p)?;
    match p.get(0) {
        0 => school(p),
        1 => market(p),
        _ => Err(Fault::Unknown),
    }
}
