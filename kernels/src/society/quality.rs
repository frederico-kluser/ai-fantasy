//! OFC-03. One daily appointment. A later inspection can reveal a defect.
//! Indices into the sorted census are one-based. No public profession label.
use crate::{Check, Fault, Page, require};

const DAY: u32 = 86400;
const NONE: u32 = u32::MAX;

fn row(i: u32) -> u32 {
    12 + (i - 1) * 15
}

fn date(p: &Page) -> Check {
    let day = p.get(1);
    require(day > 0 && day.is_multiple_of(DAY), Fault::Time)?;
    require(day <= NONE - DAY, Fault::Time)?;
    require(p.get(2) > 0 && p.get(2) != NONE, Fault::Invalid)
}

// Day, place, inputs, ceiling, additional delay, both providers, counts,
// latest station occupation and reserved. Counts derive from paid receipts.
fn header(p: &mut Page) -> Check {
    require(p.len() == 1512 && p.get(11) == 0, Fault::Invalid)?;
    date(p)?;
    require(p.get(4) <= 100000 && p.get(5) <= 600, Fault::Range)?;
    let a = p.get(6);
    let b = p.get(7);
    require(
        (1..=100).contains(&a) && (1..=100).contains(&b),
        Fault::Missing,
    )?;
    require(a != b, Fault::Duplicate)?;
    let total = p.get(8).checked_add(p.get(9)).ok_or(Fault::Range)?;
    require(total < p.get(1) / DAY, Fault::Conflict)?;
    require(p.get(10) <= p.get(1) + 21600, Fault::Time)?;
    p.emit([0, p.get(1), p.get(2)])?;
    p.emit([0; 24])
}

fn present(p: &Page, i: u32) -> bool {
    let k = row(i);
    p.get(k + 2) != NONE
        && p.get(k + 5) <= 900
        && p.get(k + 6) <= 900
        && p.get(k + 7) <= p.get(1) + 21600
        && p.get(k + 8) >= p.get(1) + 24300
}

// Previous delivery day, provider, productive lifetime and first detected
// failure. The inspection follows work. A missed appointment stays pending.
fn defect(p: &Page, i: u32) -> Check<bool> {
    let k = row(i);
    let old = p.get(k + 9);
    let who = p.get(k + 10);
    let lifetime = p.get(k + 11);
    let seen = p.get(k + 12);
    if old == 0 {
        require(who | lifetime | seen == 0, Fault::Conflict)?;
        return Ok(p.get(k + 4) == 1);
    }
    require(old.is_multiple_of(DAY) && old < p.get(1), Fault::Time)?;
    require(
        p.get(k + 2) != NONE && (1..=3333).contains(&lifetime),
        Fault::Range,
    )?;
    require(
        who != i && (who == p.get(6) || who == p.get(7)),
        Fault::Conflict,
    )?;
    let used = p.get(k + 3);
    require(used <= p.get(1) - old, Fault::Time)?;
    require(
        seen == 0 || (seen >= lifetime && seen <= used),
        Fault::Conflict,
    )?;
    Ok(used >= lifetime)
}

// ID, cash, wear, seconds of use, first maintenance need, journeys,
// availability, last work, and the holder's own signed evidence per bid.
fn owner(p: &Page, i: u32) -> Check {
    let k = row(i);
    require(i == 1 || p.get(k - 15) < p.get(k), Fault::Duplicate)?;
    require(p.get(k) != NONE && p.get(k + 4) <= 1, Fault::Invalid)?;
    let wear = p.get(k + 2);
    require(wear == NONE || wear <= 36000000, Fault::Range)?;
    if wear == NONE {
        require(p.get(k + 3) | p.get(k + 4) == 0, Fault::Conflict)?;
    }
    require(p.get(k + 3) <= p.get(1) + 10800, Fault::Time)?;
    require(p.get(k + 7) <= p.get(k + 8), Fault::Time)?;
    for j in 13..=14 {
        require(
            (-10000..=10000).contains(&(p.get(k + j) as i32)),
            Fault::Range,
        )?;
    }
    Ok(())
}

fn queue(p: &mut Page) -> Check<u32> {
    let mut client = 0;
    let mut most = 0;
    let mut demand = 0;
    for i in 1..=100 {
        owner(p, i)?;
        let k = row(i);
        let request = defect(p, i)? && i != p.get(6) && i != p.get(7);
        let found = request && p.get(k + 9) != 0 && p.get(k + 12) == 0;
        let used = p.get(k + 3);
        p.emit([p.get(k), request.into(), found.into(), used])?;
        if !request {
            continue;
        }
        demand += 1;
        if present(p, i) && (client == 0 || used > most) {
            client = i;
            most = used;
        }
    }
    p.fill(3, client);
    p.fill(26, demand);
    Ok(client)
}

// Ask one coin more after a completed commercial job. The customer
// compares only asking price, announced delay and personal evidence.
fn bid(p: &mut Page, client: u32, n: u32) {
    let provider = p.get(6 + n);
    let completed = p.get(8 + n);
    let wait = if completed > 0 { p.get(5) } else { 0 };
    let price = 6 + u32::from(completed > 0);
    let trust = p.get(row(client) + 13 + n) as i32;
    let expected = (4800 + trust).clamp(0, 10000);
    let score = (100 * price + 4 * wait) as i32 - trust;
    let slot = 10 + 8 * n;
    p.fill(slot, provider);
    p.fill(slot + 1, completed);
    p.fill(slot + 2, price);
    p.fill(slot + 3, wait);
    p.fill(slot + 4, trust as u32);
    p.fill(slot + 5, expected as u32);
    p.fill(slot + 6, score as u32);
    p.fill(slot + 7, u32::from(p.get(3) > 0 && present(p, provider)));
}

fn reason(p: &Page, best: u32) -> u32 {
    let other = 28 - best;
    if p.output(other + 7) == 0 {
        return 2;
    }
    if p.output(other + 2) > p.output(6) {
        return 1;
    }
    let winner = (100 * p.output(best + 2)) as i32 - p.output(best + 4) as i32;
    let rival = (100 * p.output(other + 2)) as i32 - p.output(other + 4) as i32;
    if winner > rival {
        return 5;
    }
    if p.output(best + 2) >= p.output(other + 2) && winner < rival {
        return 4;
    }
    3
}

fn choose(p: &mut Page, client: u32) -> u32 {
    let budget = p.get(4).min(p.get(row(client) + 1));
    p.fill(6, budget);
    let mut best = 0;
    let mut cause = 2;
    for n in 0..2 {
        bid(p, client, n);
        let k = 10 + 8 * n;
        if p.output(k + 7) == 0 {
            continue;
        }
        cause = 1;
        if p.output(k + 2) > budget {
            continue;
        }
        if best == 0 || (p.output(k + 6) as i32) < p.output(best + 6) as i32 {
            best = k;
        }
    }
    if best != 0 {
        cause = reason(p, best);
    }
    p.fill(4, cause);
    best
}

fn appointment(p: &mut Page) -> Check {
    header(p)?;
    let client = queue(p)?;
    if client == 0 {
        return Ok(());
    }
    let best = choose(p, client);
    if best == 0 {
        return Ok(());
    }
    let provider = p.output(best);
    let price = p.output(best + 2);
    let cash = p
        .get(row(provider) + 1)
        .checked_add(price)
        .ok_or(Fault::Range)?;
    p.fill(5, provider);
    p.fill(7, p.get(row(client) + 1) - price);
    p.fill(8, cash);
    p.fill(9, p.get(1) + 22500 + p.output(best + 3));
    p.fill(27 + (client - 1) * 4 + 3, 0);
    Ok(())
}

// Only the executed OFC-01 receipt supplies precision. The owner observes
// the result on delivery. Productive exposure, not elapsed days, tests it.
fn inspect(p: &mut Page) -> Check {
    require(p.len() == 10, Fault::Invalid)?;
    date(p)?;
    require(p.get(3) != NONE && p.get(4) != NONE, Fault::Invalid)?;
    require(p.get(3) != p.get(4), Fault::Conflict)?;
    let from = p.get(1) + 22500;
    require((from..=from + 600).contains(&p.get(5)), Fault::Time)?;
    require((6..=7).contains(&p.get(6)), Fault::Range)?;
    for i in 7..=9 {
        require(p.get(i) <= 10000, Fault::Range)?;
    }
    for i in 0..10 {
        p.put(p.get(i))?;
    }
    let quality = (p.get(9) + p.get(8) / 2).min(10000);
    p.emit([quality, quality, (quality / 3).max(1)])
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    match p.get(0) {
        0 => appointment(p),
        1 => inspect(p),
        _ => Err(Fault::Unknown),
    }
}
