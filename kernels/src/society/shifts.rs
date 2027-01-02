//! VIV-03. One serial station, one opportunity and a whole private census per lane.
use crate::{Check, Fault, Page, require};

const PEOPLE: u32 = 100;
const HOUR: u32 = 3600;
const DAY: u32 = 86400;
const HEAD: u32 = 20;
const PERSON: u32 = 12;
const SUMMARY: u32 = 15;
const RECORD: u32 = 14;
const APPLY: u32 = 10;
const ADMITTED: u32 = 11;
const TURNED_AWAY: u32 = 12;

// Header: clock, day origin, CAL index/from/until, resource, live contract,
// holder, release, posted, gate, required skill, call delay, cycle, cost,
// wage, remaining inputs, employer cash, population, building.
fn contract(p: &Page) -> Check {
    require(p.get(6) <= 1 && p.get(8) <= p.get(6), Fault::Conflict)?;
    require(p.get(6) == 1 || p.get(7) == 0, Fault::Invalid)?;
    require(p.get(9) <= 1 && p.get(10) <= 1, Fault::Invalid)?;
    require(p.get(11) <= 10000 && p.get(5) != 0, Fault::Range)?;
    require((60..=HOUR).contains(&p.get(13)), Fault::Range)?;
    require((1..=16).contains(&p.get(14)), Fault::Range)?;
    require((1..=8).contains(&p.get(15)), Fault::Range)
}

struct Window {
    from: u32,
    until: u32,
    call: u32,
    begin: u32,
    end: u32,
}

fn window(p: &Page) -> Check<Window> {
    require(p.get(1).is_multiple_of(DAY), Fault::Time)?;
    require(p.get(2) < 8 && p.get(3) == p.get(2) * HOUR, Fault::Time)?;
    require(p.get(4) == p.get(3) + HOUR, Fault::Time)?;
    let until = p.get(1).checked_add(p.get(4)).ok_or(Fault::Time)?;
    let from = until - HOUR;
    require(p.get(0) <= from && until - p.get(0) <= DAY, Fault::Time)?;
    require(p.get(12) < HOUR, Fault::Time)?;
    let call = from + p.get(12);
    let begin = call + 1;
    let end = begin.checked_add(p.get(13)).ok_or(Fault::Time)?;
    require(end <= until, Fault::Time)?;
    Ok(Window {
        from,
        until,
        call,
        begin,
        end,
    })
}

// Each row has actor, home place, skill, availability bounds, hunger and
// remainder, directed costs out and back, personal cash, debt and fixed post.
fn valid(p: &Page, k: u32) -> Check {
    require(p.get(k + 2) <= 10000 && p.get(k + 11) <= 1, Fault::Range)?;
    require(p.get(k + 3) <= p.get(k + 4), Fault::Time)?;
    let home = p.get(k + 1) == p.get(5);
    require((p.get(k + 7) == 0) == home, Fault::Conflict)?;
    require((p.get(k + 8) == 0) == home, Fault::Conflict)?;
    let (points, remainder) = (p.get(k + 5), p.get(k + 6));
    require(points <= 10000 && remainder < HOUR, Fault::Range)?;
    require(points < 10000 || remainder == 0, Fault::Range)
}

// Stable ID order is independent of submission order, even for tied applicants.
fn rank(p: &Page, k: u32) -> Check<u32> {
    let actor = p.get(k);
    let mut index = 0;
    for j in 0..PEOPLE {
        let other = HEAD + PERSON * j;
        let id = p.get(other);
        require(k == other || id != actor, Fault::Duplicate)?;
        index += (id < actor) as u32;
    }
    Ok(SUMMARY + RECORD * index)
}

fn hunger(p: &Page, k: u32, at: u32) -> u32 {
    p.get(k + 5) * HOUR + p.get(k + 6) + (at - p.get(0)) * 250
}

fn eligibility(p: &Page, k: u32, w: &Window) -> u32 {
    if p.get(9) == 0 {
        return 0;
    }
    if hunger(p, k, w.from) >= 1000 * HOUR {
        return 1;
    }
    if p.get(6) != p.get(8) && p.get(7) != p.get(k) {
        return 2;
    }
    if p.get(k + 2) < p.get(11) {
        return 3;
    }
    if p.get(k + 11) != 0 {
        return 9;
    }
    if p.get(16) < p.get(14) {
        return 7;
    }
    if p.get(17) < p.get(13) * p.get(15) {
        return 8;
    }
    APPLY
}

fn timing(p: &Page, k: u32, w: &Window, depart: u32) -> u32 {
    if depart > w.call || w.end > p.get(k + 4) {
        return 4;
    }
    if p.get(k + 7) > w.call - depart {
        return 5;
    }
    let latest = w.until.min(p.get(k + 4));
    if p.get(k + 8) > latest - w.end {
        return 6;
    }
    APPLY
}

fn assess(p: &mut Page, k: u32, w: &Window) -> Check {
    valid(p, k)?;
    let r = rank(p, k)?;
    let depart = w.from.max(p.get(k + 3));
    let mut reason = eligibility(p, k, w);
    if reason == APPLY {
        reason = timing(p, k, w, depart);
    }
    p.fill(r, p.get(k));
    p.fill(r + 1, reason);
    if reason == APPLY {
        p.fill(r + 2, depart);
        p.fill(r + 3, depart + p.get(k + 7));
        p.fill(r + 5, p.get(k + 8));
    }
    let need = hunger(p, k, w.until);
    let remaining = if need >= 10000 * HOUR {
        10000 * HOUR
    } else {
        need
    };
    p.fill(r + 9, remaining / HOUR);
    p.fill(r + 10, remaining % HOUR);
    p.fill(r + 11, p.get(k + 9));
    p.fill(r + 12, p.get(k + 10));
    p.fill(r + 13, p.get(k + 2));
    Ok(())
}

// Retain a live contract until an explicit release. Among willing applicants
// choose the highest food aptitude, with the first stable ID breaking a tie.
fn select(p: &mut Page) -> Check<u32> {
    let mut found = false;
    let mut chosen = 0;
    let mut count = 0;
    for i in 0..PEOPLE {
        let r = SUMMARY + i * RECORD;
        found |= p.output(r) == p.get(7);
        if p.output(r + 1) != APPLY {
            continue;
        }
        if chosen == 0 || p.output(r + 13) > p.output(chosen + 13) {
            chosen = r;
        }
        count += 1;
    }
    require(p.get(6) == 0 || found, Fault::Missing)?;
    p.fill(6, count);
    if chosen != 0 {
        p.fill(7, 1);
        p.fill(8, p.output(chosen));
        p.fill(9, p.get(10));
    }
    Ok(chosen)
}

// Every applicant is physically present at the forecourt for one common
// second. The selected resident meets the first other applicant in ID order.
fn attend(p: &mut Page, w: &Window, chosen: u32) {
    let mut first = 0;
    for i in 0..PEOPLE {
        let r = SUMMARY + i * RECORD;
        if p.output(r + 1) != APPLY {
            continue;
        }
        let mut exit = w.begin;
        if r != chosen {
            first = if first == 0 { r } else { first };
            p.fill(r + 6, 1);
            p.fill(r + 7, p.output(chosen));
            p.fill(r + 8, w.call);
        } else if p.get(10) == 1 {
            exit = w.end;
            p.fill(r + 1, ADMITTED);
        } else {
            p.fill(r + 1, TURNED_AWAY);
        }
        p.fill(r + 4, exit);
        p.fill(r + 5, exit + p.output(r + 5));
    }
    if first != 0 {
        p.fill(chosen + 6, 1);
        p.fill(chosen + 7, p.output(first));
        p.fill(chosen + 8, w.call);
    }
}

/// Decisions precede the serial clock grant and MER-01 settlement.
pub fn run(p: &mut Page) -> Check {
    require(p.len() == HEAD + PEOPLE * PERSON, Fault::Invalid)?;
    require(p.get(18) == PEOPLE, Fault::Capacity)?;
    contract(p)?;
    let w = window(p)?;
    p.emit([w.from, w.until, w.call, w.begin, w.end, p.get(8)])?;
    p.emit([0, 0, 0, 0, 0, 0, p.get(2), p.get(19), p.get(5)])?;
    for _ in 0..PEOPLE {
        p.emit([0; RECORD as usize])?;
    }
    for i in 0..PEOPLE {
        assess(p, HEAD + i * PERSON, &w)?;
    }
    let chosen = select(p)?;
    if p.output(9) == 1 {
        p.fill(10, 1);
        p.fill(11, p.output(chosen));
    } else if p.get(6) != p.get(8) {
        p.fill(10, 1);
        p.fill(11, p.get(7));
    }
    attend(p, &w, chosen);
    Ok(())
}
