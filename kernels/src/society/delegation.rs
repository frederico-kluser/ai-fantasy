//! FUT-13. Physical authority, barriers and the receipt of one paid pickup.
//! Agenda owns deadlines and contention. Pickup owns food and money.
use crate::{Check, Fault, Page, require};

const COMMAND: u32 = 36;
const CLOCK: u32 = 46;
const EVENTS: u32 = 55;
const NONE: u32 = u32::MAX;
const COLLECTED: u32 = 1;
const OBSTACLE: u32 = 2;
const DOOR: u32 = 3;
const EXPIRED: u32 = 4;
const CONTESTED: u32 = 5;

fn wide(p: &Page, i: u32) -> u64 {
    p.get(i) as u64 | ((p.get(i + 1) as u64) << 32)
}

fn set_pair(p: &mut Page, i: u32, v: u64) {
    p.fill(i, v as u32);
    p.fill(i + 1, (v >> 32) as u32);
}

fn bump(p: &mut Page) -> Check<u64> {
    let revision = wide(p, 6).checked_add(1).ok_or(Fault::Range)?;
    set_pair(p, 6, revision);
    Ok(revision)
}

fn validate(p: &Page) -> Check {
    require(p.len() >= EVENTS, Fault::Invalid)?;
    let n = p.get(54);
    require(n <= 64 && p.len() == EVENTS + n * 10, Fault::Capacity)?;
    require(p.get(18) <= 1 && p.get(35) <= 3, Fault::Invalid)?;
    require(p.get(11) < p.get(12) && p.get(21) >= p.get(11), Fault::Time)?;
    require(wide(p, CLOCK) <= p.get(21) as u64, Fault::Time)?;
    require(
        p.get(31) > 0 && p.get(31) < NONE && p.get(32) > 0,
        Fault::Range,
    )
}

fn opening(p: &Page) -> Check {
    require(p.get(54) <= 63, Fault::Capacity)?;
    require(p.get(44) == 0 && p.get(45) == 0, Fault::Duplicate)?;
    require(p.get(14) > 0 && p.get(15) > 0, Fault::Invalid)?;
    require(
        p.get(9) != p.get(10) && p.get(13) != p.get(8),
        Fault::Invalid,
    )?;
    require(
        p.get(37) == p.get(11) && p.get(37) == p.get(46),
        Fault::Time,
    )?;
    require(
        p.get(38) == p.get(8) && p.get(39) == p.get(11),
        Fault::Conflict,
    )?;
    require(p.get(40) > p.get(11) && p.get(40) <= p.get(12), Fault::Time)?;
    if p.get(41) == 1 {
        require(
            p.get(16) > 0 && p.get(42) == p.get(8) && p.get(43) == p.get(14),
            Fault::Denied,
        )?;
        require(p.get(17) >= p.get(11), Fault::Time)?;
    }
    Ok(())
}

// Reserve both future event IDs before closing any other deadline.
fn names(p: &Page) -> Check {
    let arrival = wide(p, 4);
    let next = ((p.get(32) as u64) << 32) | 1;
    let retry = (((p.get(31) as u64) + 1) << 32) | 0x8000_0000;
    require(arrival != next && arrival != retry, Fault::Duplicate)?;
    let mut local = false;
    for i in 0..p.get(54) {
        let k = EVENTS + 10 * i;
        let id = wide(p, k);
        require(id != arrival && id != next && id != retry, Fault::Duplicate)?;
        require(wide(p, k + 8) > p.get(11) as u64, Fault::Time)?;
        local |= id == wide(p, 33);
    }
    require(local, Fault::Missing)
}

fn lock(p: &mut Page) -> Check {
    require(p.get(35) < 2 && p.get(20) == 0, Fault::Conflict)?;
    require(
        p.get(37) == p.get(13) && p.get(38) == p.get(10),
        Fault::Denied,
    )?;
    let (start, end) = (p.get(39), p.get(40));
    require(
        start >= p.get(21) && start <= end && end < NONE,
        Fault::Time,
    )?;
    bump(p)?;
    p.fill(19, start);
    p.fill(20, end);
    p.emit([0, 0, 0, 0])
}

fn fork(p: &mut Page) -> Check {
    let child = wide(p, 37);
    require(p.get(35) < 2, Fault::Conflict)?;
    require(child != wide(p, 0) && child != wide(p, 27), Fault::Conflict)?;
    let revision = bump(p)?;
    set_pair(p, 27, wide(p, 0));
    set_pair(p, 29, wide(p, 2));
    set_pair(p, 0, child);
    set_pair(p, 2, revision);
    p.emit([0, 0, 0, 0])
}

fn observation(p: &mut Page) -> Check {
    let place = p.get(37);
    let visible =
        (p.get(21) == p.get(11) && place == p.get(9)) || (p.get(35) >= 2 && place == p.get(25));
    p.emit([7, p.get(21), visible as u32, p.get(8) * visible as u32])
}

// Decide the earliest matching instant without relying on queue order.
fn first(p: &Page, limit: u32) -> Check<(u32, u32)> {
    let filter = p.get(38);
    require(filter <= 3, Fault::Invalid)?;
    let mut at = limit;
    let mut reason = 0;
    for i in 0..p.get(54) {
        let k = EVENTS + 10 * i;
        let due = wide(p, k + 8);
        let matches = match filter {
            1 => true,
            2 => p.get(k + 2) == p.get(39),
            3 => wide(p, k) == wide(p, 39),
            _ => false,
        };
        if matches && due <= at as u64 {
            require(due > p.get(21) as u64, Fault::Time)?;
            at = due as u32;
            reason = 1;
        }
    }
    Ok((at, reason))
}

fn arrival(p: &mut Page, outcome: u32, at: u32) -> Check {
    let revision = bump(p)?;
    require(revision > wide(p, 2), Fault::Conflict)?;
    p.fill(21, at);
    p.fill(22, outcome);
    p.fill(23, at);
    p.emit([2, at, 3, 0])?;
    // An obstructed trip consumes its own deadline but no counter slot.
    let resource = if access(p, outcome, at) == COLLECTED {
        p.get(14)
    } else {
        0
    };
    p.emit([p.get(4), p.get(5), p.get(8), 5, resource, 0, p.get(11), at])
}

fn advance(p: &mut Page) -> Check {
    let limit = p.get(37);
    require(limit >= p.get(21), Fault::Time)?;
    require(p.get(35) < 2, Fault::Conflict)?;
    if p.get(35) == 1 {
        return p.emit([0, 0, 2, 0]);
    }
    let (at, reason) = first(p, limit)?;
    if at == p.get(21) {
        return p.emit([0, 0, 0, 0]);
    }
    let due = p.get(12);
    if at >= due && p.get(18) == 0 {
        return arrival(p, 1, due);
    }
    bump(p)?;
    if at >= due {
        // Leave the entire arrival second open for the eventual contender.
        p.fill(21, due);
        p.fill(35, 1);
        return p.emit([1, due.checked_sub(1).ok_or(Fault::Time)?, 2, 0]);
    }
    p.fill(21, at);
    p.emit([1, at, reason, 0])
}

fn reply(p: &mut Page) -> Check {
    require(p.get(18) == 1, Fault::Denied)?;
    for i in 0..6 {
        require(p.get(i) == p.get(37 + i), Fault::Conflict)?;
    }
    let (kind, at) = (p.get(43), p.get(44));
    require((1..=3).contains(&kind) && p.get(45) == 0, Fault::Range)?;
    if p.get(35) >= 2 {
        require(p.get(22) == kind && p.get(23) == at, Fault::Conflict)?;
        return p.emit([3, 0, 3, 0]);
    }
    require(at >= p.get(21) && at > p.get(46), Fault::Time)?;
    require(kind == OBSTACLE || at >= p.get(12), Fault::Time)?;
    arrival(p, kind, at)
}

fn locked(p: &Page, at: u32) -> bool {
    p.get(19) <= at && at <= p.get(20)
}

fn access(p: &Page, outcome: u32, at: u32) -> u32 {
    if outcome == OBSTACLE {
        return OBSTACLE;
    }
    if outcome == DOOR || locked(p, at) {
        return DOOR;
    }
    if p.get(16) != 0 && at > p.get(17) {
        return EXPIRED;
    }
    COLLECTED
}

fn verdict(p: &Page, at: u32) -> u32 {
    let admission = access(p, p.get(22), at);
    if admission == COLLECTED && (p.get(37) != 1 || p.get(38) != 1) {
        return CONTESTED;
    }
    admission
}

fn check_grants(p: &Page, at: u32) -> Check {
    require(p.get(35) < 2 && p.get(21) == at, Fault::Conflict)?;
    require(p.get(37) <= 1 && p.get(38) <= 1, Fault::Invalid)?;
    require(
        wide(p, 39) == wide(p, 4) && wide(p, 43) == wide(p, 33),
        Fault::Conflict,
    )?;
    require(
        p.get(41) == p.get(8) && p.get(45) == p.get(8),
        Fault::Conflict,
    )?;
    require(p.get(42) == at && (1..=3).contains(&p.get(22)), Fault::Time)
}

fn complete(p: &mut Page) -> Check {
    let at = p.get(23);
    check_grants(p, at)?;
    let result = verdict(p, at);
    let local = if result == OBSTACLE {
        p.get(9)
    } else {
        p.get(10)
    };
    let wait = if result == DOOR && locked(p, at) {
        p.get(20)
    } else {
        at
    };
    let next = wait.checked_add(1).ok_or(Fault::Time)?;
    p.fill(24, result);
    p.fill(25, local);
    p.fill(26, next);
    p.fill(35, 2);
    p.emit([6, at, 3, p.get(31)])?;
    p.emit([1, p.get(32), p.get(8), 0, 0, 0, at, next])
}

fn follow(p: &mut Page) -> Check {
    require(p.get(35) == 2 && p.get(24) > 0, Fault::Conflict)?;
    let kind = if p.get(24) == COLLECTED { 5 } else { 4 };
    let operation = p.get(31).checked_add(1).ok_or(Fault::Range)?;
    let at = p.get(26);
    require(at > p.get(21), Fault::Time)?;
    bump(p)?;
    p.fill(21, at);
    p.fill(35, 3);
    p.emit([kind, at, 3, operation])
}

pub fn run(p: &mut Page) -> Check {
    validate(p)?;
    for i in 0..COMMAND {
        p.put(p.get(i))?;
    }
    match p.get(COMMAND) {
        0 => {
            opening(p)?;
            names(p)?;
            p.emit([0, 0, 0, 0])
        }
        1 => advance(p),
        2 => reply(p),
        3 => lock(p),
        4 => fork(p),
        5 => follow(p),
        6 => complete(p),
        7 => observation(p),
        _ => Err(Fault::Invalid),
    }
}
