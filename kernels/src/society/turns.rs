//! FUT-10. A single attention slot, a suspended reply and private hearing.
use crate::{Check, Fault, Page, require};

const NONE: u32 = u32::MAX;
const CAST: u32 = 24;
const ASK: u32 = 2;
const TELL: u32 = 3;
const REQUEST: u32 = 7;
const OFFER: u32 = 8;
const ACCEPT: u32 = 11;
const REFUSE: u32 = 12;
const SILENCE: u32 = 14;
const LEAVE: u32 = 18;

fn second(p: &Page, tick: u32) -> Check<u32> {
    let step = p.get(4);
    require((1..=3600).contains(&step), Fault::Range)?;
    let at = p.get(3) as u64 + tick as u64 * step as u64;
    require(at <= u32::MAX as u64, Fault::Range)?;
    Ok(at as u32)
}

fn person(p: &Page, i: u32) -> u32 {
    if i == NONE { NONE } else { p.get(CAST + i) }
}

fn slot(p: &Page, id: u32) -> u32 {
    for i in 0..p.get(9) {
        if person(p, i) == id {
            return i;
        }
    }
    NONE
}

fn bit(i: u32) -> u32 {
    if i == NONE { 0 } else { 1 << i }
}

// The persisted turn can link two people and a subject OR a versioned proposal.
fn pending(p: &Page, n: u32) -> Check {
    let (from, to, about) = (p.get(11), p.get(12), p.get(14));
    if from == NONE {
        return empty(p, 12);
    }
    require(from < n && to < n && from != to, Fault::Invalid)?;
    require((bit(from) | bit(to)) & p.get(10) == 0, Fault::Conflict)?;
    require(p.get(13) < p.get(6), Fault::Time)?;
    if about != NONE {
        require(about < n, Fault::Invalid)?;
        return empty(p, 15);
    }
    lineage(p, person(p, from), person(p, to))
}

fn lineage(p: &Page, from: u32, to: u32) -> Check {
    financial(p, 17)?;
    let (origin, previous, version) = (p.get(23), p.get(13), p.get(22));
    require(origin <= previous && previous < NONE, Fault::Time)?;
    require(
        version > 0 && version <= previous - origin + 1,
        Fault::Invalid,
    )?;
    require((version == 1) == (origin == previous), Fault::Conflict)?;
    let (creditor, debtor) = if version & 1 == 1 {
        (to, from)
    } else {
        (from, to)
    };
    require(
        p.get(15) == creditor && p.get(16) == debtor,
        Fault::Conflict,
    )
}

fn financial(p: &Page, k: u32) -> Check {
    require(p.get(k) != NONE && p.get(k + 1) != NONE, Fault::Invalid)?;
    require(
        p.get(k + 2) > 0 && p.get(k + 3) > 0 && p.get(k + 4) > 0,
        Fault::Range,
    )
}

fn empty(p: &Page, at: u32) -> Check {
    for i in at..CAST {
        require(p.get(i) == NONE, Fault::Invalid)?;
    }
    Ok(())
}

fn validate(p: &Page) -> Check<u32> {
    require(p.len() >= CAST, Fault::Invalid)?;
    let n = p.get(9);
    require((1..=8).contains(&n) && p.len() >= CAST + n, Fault::Capacity)?;
    require(
        p.get(1) == 1 && p.get(2) != NONE && p.get(6) != NONE,
        Fault::Invalid,
    )?;
    require(p.get(10) < (1 << n), Fault::Invalid)?;
    for i in 0..n {
        let id = person(p, i);
        require(id != NONE, Fault::Invalid)?;
        require(slot(p, id) == i, Fault::Duplicate)?;
    }
    pending(p, n)?;
    second(p, p.get(5))
}

fn row(p: &Page, i: u32) -> u32 {
    CAST + p.get(9) + i * 20
}

fn bounds(p: &Page, k: u32, at: u32) -> Check {
    require(
        p.get(k + 4) <= 10000 && p.get(k + 5) <= 2 && p.get(k + 6) <= 1,
        Fault::Range,
    )?;
    require(
        p.get(k + 8) <= 10000 && p.get(k + 11) <= 10000,
        Fault::Range,
    )?;
    for i in 9..11 {
        require((p.get(k + i) as i32).unsigned_abs() <= 10000, Fault::Range)?;
    }
    if p.get(k + 13) == NONE {
        return require(p.get(k + 14) == 0, Fault::Conflict);
    }
    require(
        p.get(k + 12) == at && p.get(k + 13) == p.get(k),
        Fault::Conflict,
    )?;
    require((p.get(k + 14) as i32).unsigned_abs() <= 1000, Fault::Range)
}

fn intention(p: &Page, k: u32, at: u32) -> Check {
    let target = p.get(k + 2);
    require(target != p.get(k), Fault::Invalid)?;
    require(target == NONE || slot(p, target) != NONE, Fault::Missing)?;
    match p.get(k + 1) {
        0 | 4 | 5 => require(target == NONE, Fault::Invalid),
        1 | 2 => require(slot(p, p.get(k + 3)) != NONE, Fault::Missing),
        3 => {
            require(target != NONE, Fault::Missing)?;
            financial(p, k + 15)?;
            require(p.get(k + 19) > at, Fault::Time)
        }
        _ => Err(Fault::Invalid),
    }
}

fn reason(p: &Page, i: u32, k: u32) -> u32 {
    let kind = p.get(k + 1);
    let target = slot(p, p.get(k + 2));
    let occupied = p.get(11) != NONE;
    if p.get(10) & (bit(i) | bit(target)) != 0 {
        return 4;
    }
    if i == p.get(12) {
        return 2;
    }
    if kind == 0 {
        return 0;
    }
    if occupied && (kind == 3 || (kind == 1 && target != NONE)) {
        return 3;
    }
    2
}

fn choose(p: &mut Page, at: u32) -> Check {
    let mut best = NONE;
    let mut urgency = 0;
    for i in 0..p.get(9) {
        let k = row(p, i);
        require(p.get(k) == person(p, i), Fault::Conflict)?;
        bounds(p, k, at)?;
        intention(p, k, at)?;
        let reason = reason(p, i, k);
        p.put(reason)?;
        let floor = if i == p.get(12) { 5000 } else { 0 };
        let weight = p.get(k + 4).max(floor);
        let tie = weight == urgency && person(p, i) < person(p, best);
        if reason == 2 && (weight > urgency || tie) {
            urgency = weight;
            best = i;
        }
    }
    if best == NONE {
        return Ok(());
    }
    p.fill(18 + best, 1);
    let k = row(p, best);
    p.fill(0, best);
    p.fill(4, tone(p.get(k + 14) as i32));
    p.fill(5, urgency);
    p.fill(6, p.get(k + 5));
    if best == p.get(12) {
        return answer(p, k, at);
    }
    p.fill(9, (p.get(11) != NONE) as u32);
    initiate(p, k);
    Ok(())
}

fn tone(modifier: i32) -> u32 {
    if modifier >= 500 {
        5
    } else if modifier <= -500 {
        0
    } else {
        1
    }
}

fn initiate(p: &mut Page, k: u32) {
    let (target, about) = (p.get(k + 2), p.get(k + 3));
    let act = match p.get(k + 1) {
        1 => ASK,
        2 => TELL,
        3 => REQUEST,
        5 => LEAVE,
        _ => SILENCE,
    };
    p.fill(1, slot(p, target));
    p.fill(2, act);
    p.fill(3, slot(p, about));
    if act == REQUEST {
        p.fill(8, 2);
        p.fill(10, target);
        p.fill(11, p.get(k));
        for i in 0..5 {
            p.fill(12 + i, p.get(k + 15 + i));
        }
        p.fill(17, 1);
    }
}

fn disposition(p: &Page, k: u32, at: u32) -> u32 {
    let cost = p.get(k + 11);
    let choice = p.get(k + 1);
    if choice == 5 || cost == 10000 {
        return LEAVE;
    }
    if choice == 4 || cost >= 9000 || p.get(k + 6) == 0 {
        return SILENCE;
    }
    if p.get(14) != NONE {
        return ASK;
    }
    let attitude = p.get(k + 9) as i32 as i64 + p.get(k + 10) as i32 as i64;
    let score = attitude - p.get(k + 8) as i64 - cost as i64;
    credit(p, score, p.get(k + 7), at)
}

fn credit(p: &Page, score: i64, resources: u32, at: u32) -> u32 {
    if score <= -3000 || resources == 0 || at >= p.get(21) {
        REFUSE
    } else if score < 0 {
        ASK
    } else if resources < p.get(20) {
        OFFER
    } else {
        ACCEPT
    }
}

fn answer(p: &mut Page, k: u32, at: u32) -> Check {
    let act = disposition(p, k, at);
    p.fill(1, p.get(11));
    p.fill(2, act);
    p.fill(7, p.get(13));
    if act >= SILENCE {
        return Ok(());
    }
    p.fill(3, p.get(14));
    if p.get(14) != NONE {
        return Ok(());
    }
    p.fill(8, 2);
    for i in 0..8 {
        p.fill(10 + i, p.get(15 + i));
    }
    if act == OFFER {
        require(p.get(22) < NONE, Fault::Range)?;
        p.fill(15, p.get(k + 7));
        p.fill(17, p.get(22) + 1);
    }
    Ok(())
}

fn receipt(p: &mut Page, id: u32, channel: u32) -> Check<bool> {
    require(channel <= 2, Fault::Invalid)?;
    let mut heard = channel;
    let mut tone = p.output(4);
    let i = slot(p, id);
    if i != NONE {
        let k = row(p, i);
        if p.get(k + 6) == 0 || p.get(10) & bit(i) != 0 {
            heard = 0;
        }
        if (p.get(k + 9) as i32) <= -3000 {
            tone = 5;
        }
    }
    p.emit([id, heard])?;
    if heard != 1 {
        p.emit([NONE; 12])?;
        return Ok(false);
    }
    let mentioned = person(p, p.output(3));
    p.emit([tone, p.output(2), mentioned, person(p, p.output(0))])?;
    let addressed = i != NONE && i == p.output(1);
    for t in 10..18 {
        p.put(if addressed { p.output(t) } else { NONE })?;
    }
    Ok(addressed)
}

fn suspend(p: &mut Page, base: u32, heard: bool) {
    let (from, to, act) = (p.output(0), p.output(1), p.output(2));
    if act == LEAVE {
        p.fill(base + 9, p.get(10) | bit(from));
    }
    let reply = p.output(7) != NONE;
    let left = act == LEAVE && from == p.get(11);
    let pending = heard && (act == REQUEST || act == OFFER || (act == ASK && !reply));
    if pending {
        p.fill(base + 10, from);
        p.fill(base + 11, to);
        p.fill(base + 12, p.get(6));
        p.fill(base + 13, p.output(3));
        if act == REQUEST {
            p.fill(base + 22, p.get(6));
        }
        for t in 0..8 {
            p.fill(base + 14 + t, p.output(10 + t));
        }
    } else if reply || left {
        for i in 10..23 {
            p.fill(base + i, NONE);
        }
    }
    let busy = bit(p.output(base + 10)) | bit(p.output(base + 11));
    p.fill(base + CAST + p.get(9), ((1 << p.get(9)) - 1) & !busy);
    p.fill(base + CAST + p.get(9) + 1, (act == ACCEPT && heard) as u32);
}

fn finish(p: &mut Page, end: u32) -> Check {
    require(p.len() > end, Fault::Invalid)?;
    let m = p.get(end);
    require(m <= 100 && p.len() == end + 1 + 2 * m, Fault::Invalid)?;
    let vocal = p.output(2) < SILENCE;
    require(if vocal { m >= p.get(9) } else { m == 0 }, Fault::Missing)?;
    let base = p.written();
    for i in 1..CAST + p.get(9) {
        p.put(p.get(i))?;
    }
    let tick = p.get(5).checked_add(p.output(8)).ok_or(Fault::Range)?;
    require(p.get(6) < NONE - 1, Fault::Range)?;
    p.fill(base + 4, tick);
    p.fill(base + 5, p.get(6) + 1);
    p.emit([second(p, tick)?, 0, 0])?;
    let mut heard = false;
    for i in 0..m {
        heard |= receipt(p, p.get(end + 1 + i * 2), p.get(end + 2 + i * 2))?;
    }
    suspend(p, base, heard);
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    let at = validate(p)?;
    let mode = p.get(0);
    if mode == 0 {
        require(p.len() == CAST + p.get(9), Fault::Invalid)?;
        return p.put(at);
    }
    let end = row(p, p.get(9));
    require(
        (mode == 1 && p.len() == end) || (mode == 2 && p.len() > end),
        Fault::Invalid,
    )?;
    p.emit([NONE, NONE, SILENCE, NONE, 1, 0, 1, NONE, 1, 0])?;
    p.emit([NONE; 8])?;
    choose(p, at)?;
    if mode == 2 {
        finish(p, end)?;
    }
    Ok(())
}
