//! FUT-04. One founder and one serial work station per continuation.
use crate::{
    Check, Fault, Page,
    draws::{Key, philox},
    require,
};

const NONE: u32 = u32::MAX;

// Identity lookup over the actual MAP-03 allotments, independent of kin.
fn building(p: &Page) -> Check<u32> {
    for i in 0..p.get(9) {
        let k = 12 + 3 * i;
        let first = p.get(k + 1);
        if p.get(1) >= first && p.get(1) - first < p.get(k + 2) {
            return Ok(p.get(k));
        }
    }
    Err(Fault::Missing)
}

fn address(p: &Page, id: u32) -> Check<u32> {
    let start = 12 + 3 * p.get(9);
    for i in 0..p.get(10) {
        let k = start + 2 * i;
        if p.get(k) == id {
            return Ok(p.get(k + 1));
        }
    }
    Err(Fault::Missing)
}

fn ties(p: &Page, start: u32) -> Check {
    for i in 0..p.get(11) {
        let k = start + 5 * i;
        require(p.get(k + 3) < p.get(k + 4), Fault::Time)?;
        let other = p.get(k + 1);
        match p.get(k) {
            1 => require(other != p.get(1) && other < p.get(8), Fault::Missing)?,
            2 => require(other != NONE, Fault::Invalid)?,
            _ => return Err(Fault::Unknown),
        }
    }
    Ok(())
}

fn register(p: &mut Page) -> Check {
    require(p.len() >= 12, Fault::Invalid)?;
    require(
        p.get(9) <= 16 && p.get(10) <= 16 && p.get(11) <= 8,
        Fault::Capacity,
    )?;
    let start = 12 + 3 * p.get(9) + 2 * p.get(10);
    require(p.len() == start + 5 * p.get(11), Fault::Invalid)?;
    require(p.get(2) < p.get(3) && p.get(4) < p.get(5), Fault::Time)?;
    require(p.get(6) != p.get(1) && p.get(6) < p.get(8), Fault::Missing)?;
    let id = building(p)?;
    let place = address(p, id)?;
    ties(p, start)?;
    p.emit([p.get(1), id, place, p.get(7)])
}

fn dismiss(p: &mut Page) -> Check {
    require(p.len() == 5, Fault::Invalid)?;
    let at = p.get(4);
    require(
        p.get(1) <= at && p.get(2) < at && at < p.get(3),
        Fault::Time,
    )?;
    p.put(at)
}

fn validate(p: &Page) -> Check {
    require(p.len() == 30, Fault::Invalid)?;
    require(p.get(12) > p.get(2) && p.get(12) != NONE, Fault::Duplicate)?;
    require(p.get(13) >= p.get(1) && p.get(14) < p.get(15), Fault::Time)?;
    require(
        p.get(16) > 0 && p.get(17) > 0 && p.get(18) > 0,
        Fault::Range,
    )?;
    require(p.get(19) <= 10000 && p.get(20) <= 10000, Fault::Range)?;
    if p.get(25) != NONE {
        require(
            p.get(25) != p.get(3) && p.get(25) < p.get(29),
            Fault::Missing,
        )?;
        require(p.get(27) < p.get(28), Fault::Time)?;
    }
    Ok(())
}

fn in_time(p: &Page) -> bool {
    let arrival = p.get(21);
    p.get(14) <= arrival
        && arrival < p.get(15)
        && arrival as u64 + p.get(16) as u64 <= p.get(6) as u64
}

// One cycle per shift. One addressed word breaks a tie with company.
fn choose(p: &Page, live: bool, word: u32) -> u32 {
    let work = live && in_time(p);
    let pay = p.get(16) as u64 * p.get(18) as u64;
    let value = 5000 + if work { pay.min(3000) as u32 } else { 0 };
    let company = p.get(20) > value || (p.get(20) == value && word & 1 == 1);
    if p.get(19) >= value {
        return 0;
    }
    if company {
        return 3;
    }
    if work {
        return 1;
    }
    2
}

fn visit(p: &mut Page, action: u32) -> Check {
    let place = match action {
        0 => p.get(8),
        1 => p.get(7),
        _ => p.get(9),
    };
    let start = match action {
        0 => p.get(13),
        1 => p.get(21),
        _ => p.get(22),
    };
    let back = match action {
        0 => 0,
        1 => p.get(23),
        _ => p.get(24),
    };
    let until = start.checked_add(p.get(16)).ok_or(Fault::Range)?;
    let home = until.checked_add(back).ok_or(Fault::Range)?;
    require(start >= p.get(13) && home < p.get(4), Fault::Time)?;
    p.emit([place, start, until, home])?;
    let at = start.max(p.get(27));
    if p.get(25) != NONE && place == p.get(26) && at < until.min(p.get(28)) {
        return p.emit([p.get(25), at]);
    }
    p.emit([NONE, 0])
}

fn journey(p: &mut Page) -> Check {
    validate(p)?;
    let key = Key(p.get(10), p.get(11));
    let word = philox([p.get(12), p.get(3), 4, 0], key)[0];
    let live = p.get(5) <= p.get(13) && p.get(13) < p.get(6);
    let action = choose(p, live, word);
    p.emit([p.get(12), live as u32, action, word])?;
    visit(p, action)
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() > 0, Fault::Invalid)?;
    match p.get(0) {
        0 => register(p),
        1 => dismiss(p),
        2 => journey(p),
        _ => Err(Fault::Unknown),
    }
}
