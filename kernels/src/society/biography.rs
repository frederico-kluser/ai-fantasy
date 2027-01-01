//! FUT-02. One genealogy per page, ordered references into its canonical facts.
use crate::{Check, Fault, Page, require};

const NONE: u32 = u32::MAX;
const F: u32 = 14;
const R: u32 = 7;
const BASE: u32 = 15;

fn fact(i: u32) -> u32 {
    BASE + i * F
}

fn notice(p: &Page, i: u32) -> u32 {
    fact(p.get(13)) + i * R
}

// Order is the one published by the clock. The sequence counts denied
// competitors too, and is never exposed to a resident.
fn follows(p: &Page, prev: u32, k: u32) -> bool {
    if p.get(k + 2) == p.get(prev + 2) {
        return p.get(k + 13) > p.get(prev + 13);
    }
    p.get(k + 2) > p.get(prev + 2) && p.get(k + 3) >= p.get(prev + 3)
}

fn stay_conflict(p: &Page, a: u32, b: u32) -> bool {
    p.get(a + 5) == 1
        && p.get(b + 5) == 1
        && p.get(a + 8) == p.get(b + 8)
        && p.get(a + 7) > p.get(b + 3)
}

fn validate_links(p: &Page, i: u32, k: u32) -> Check {
    let cause = p.get(k + 12);
    let mut found = cause == NONE;
    for j in 0..i {
        let prev = fact(j);
        require(p.get(k) != p.get(prev), Fault::Duplicate)?;
        require(!stay_conflict(p, prev, k), Fault::Conflict)?;
        if cause == p.get(prev) {
            let earlier = p.get(prev + 3) < p.get(k + 3) || p.get(prev + 4) < p.get(k + 4);
            require(earlier, Fault::Cycle)?;
            found = true;
        }
    }
    require(found, Fault::Missing)
}

fn validate_fact(p: &Page, i: u32) -> Check {
    let k = fact(i);
    require(p.get(k) != NONE && p.get(k + 1) != NONE, Fault::Invalid)?;
    require(p.get(k + 2) > 0 && p.get(k + 2) <= p.get(1), Fault::Range)?;
    let at = p.get(k + 3);
    require(at <= p.get(2) && at < p.get(k + 7), Fault::Time)?;
    require(p.get(k + 6) != NONE && p.get(k + 8) != NONE, Fault::Invalid)?;
    match p.get(k + 5) {
        1 => {}
        2 => require(
            p.get(k + 9) != NONE && p.get(k + 10) != NONE,
            Fault::Missing,
        )?,
        _ => return Err(Fault::Unknown),
    }
    if i != 0 {
        require(follows(p, k - F, k), Fault::Time)?;
    }
    validate_links(p, i, k)
}

fn validate_notice(p: &Page, i: u32) -> Check {
    let k = notice(p, i);
    require(p.get(k + 3) != NONE && p.get(k + 4) < 16, Fault::Invalid)?;
    require(p.get(k + 5) <= 1 && p.get(k + 6) <= 10000, Fault::Range)?;
    require(
        p.get(k + 1) <= p.get(1) && p.get(k + 2) <= p.get(2),
        Fault::Time,
    )?;
    if i > 0 {
        require(p.get(k + 1 - R) <= p.get(k + 1), Fault::Time)?;
    }
    validate_receipt(p, k)
}

fn validate_receipt(p: &Page, k: u32) -> Check {
    for j in 0..p.get(13) {
        let f = fact(j);
        if p.get(f) == p.get(k) {
            require(p.get(f + 2) <= p.get(k + 1), Fault::Time)?;
            require(p.get(f + 3) <= p.get(k + 2), Fault::Time)?;
            return require(
                p.get(k + 5) == 0 || p.get(k + 1) == p.get(f + 2),
                Fault::Time,
            );
        }
    }
    Err(Fault::Missing)
}

fn copy(p: &mut Page, k: u32, len: u32, count: u32) -> Check {
    for i in 0..len {
        p.put(p.get(k + i))?;
    }
    p.fill(count, p.output(count) + 1);
    Ok(())
}

// Each fork physically removes the unavailable suffix, including later
// disclosures of facts already known to the parent.
fn materialize(p: &mut Page) -> Check {
    let cut = p.get(3);
    require(cut > 0 && cut <= p.get(1), Fault::Range)?;
    p.put(0)?;
    p.put(0)?;
    for i in 0..p.get(13) {
        validate_fact(p, i)?;
        let k = fact(i);
        if p.get(k + 2) <= cut {
            copy(p, k, F, 0)?;
        }
    }
    for i in 0..p.get(14) {
        validate_notice(p, i)?;
        let k = notice(p, i);
        if p.get(k + 1) <= cut {
            copy(p, k, R, 1)?;
        }
    }
    Ok(())
}

// Bit 4 means that the fact itself is known even without any optional
// attributes. Bit 5 authorizes private provenance in a technical query.
fn access(p: &Page, k: u32) -> u32 {
    if p.get(4) == NONE {
        return 63;
    }
    let mut mask = 0;
    for i in 0..p.get(14) {
        let r = notice(p, i);
        if p.get(r) == p.get(k) && p.get(r + 3) == p.get(4) && p.get(r + 2) <= p.get(7) {
            mask |= 16 | (p.get(r + 4) & 15);
        }
    }
    mask
}

fn field(p: &Page, k: u32, mask: u32, slot: u32) -> u32 {
    if mask & (1 << slot) == 0 {
        NONE
    } else {
        p.get(k + 8 + slot)
    }
}

fn matches_filter(p: &Page, k: u32, mask: u32) -> bool {
    let x = p.get(9);
    let actor = field(p, k, mask, 0);
    let target = field(p, k, mask, 1);
    match p.get(8) {
        0 => true,
        1 => actor == x || target == x,
        2 => actor == x,
        3 => target == x,
        4 => field(p, k, mask, 2) == x,
        5 => actor == x && target == p.get(10),
        6 => p.get(k + 6) == x,
        _ => mask & 32 != 0 && p.get(k + 12) == x,
    }
}

fn references(p: &Page) -> u64 {
    let mut index = 0;
    for i in 0..p.get(13) {
        let k = fact(i);
        let mask = access(p, k);
        let overlaps = p.get(k + 3) < p.get(6) && p.get(k + 7) > p.get(5);
        if mask != 0 && overlaps && matches_filter(p, k, mask) {
            index |= 1_u64 << i;
        }
    }
    index
}

fn project(p: &mut Page, k: u32) -> Check {
    let mask = access(p, k);
    for slot in 0..F {
        let value = match slot {
            3 | 5 | 6 => p.get(k + slot),
            7 => p.get(k + 7).min(p.get(7) + 1),
            8..=11 => field(p, k, mask, slot - 8),
            _ if mask & 32 != 0 => p.get(k + slot),
            _ => NONE,
        };
        p.put(value)?;
    }
    Ok(())
}

fn validate_query(p: &Page) -> Check {
    require(p.get(5) < p.get(6) && p.get(6) - 1 <= p.get(7), Fault::Time)?;
    require(p.get(7) <= p.get(2) && p.get(7) != NONE, Fault::Time)?;
    require(
        p.get(8) <= 7 && p.get(9) != NONE && p.get(10) != NONE,
        Fault::Invalid,
    )?;
    require(p.get(12) > 0 && p.get(12) <= 64, Fault::Range)
}

fn query(p: &mut Page) -> Check {
    validate_query(p)?;
    let index = references(p);
    let mut skip = p.get(11);
    let mut remaining = p.get(12);
    p.put(0)?;
    for i in 0..p.get(13) {
        if index & (1_u64 << i) == 0 {
            continue;
        }
        if skip > 0 {
            skip -= 1;
            continue;
        }
        if remaining == 0 {
            p.fill(0, 1);
            break;
        }
        project(p, fact(i))?;
        remaining -= 1;
    }
    Ok(())
}

/// Validate and publish a candidate root, or query a confirmed root.
pub fn run(p: &mut Page) -> Check {
    require(p.len() >= BASE, Fault::Invalid)?;
    require(p.get(13) <= 64 && p.get(14) <= 64, Fault::Capacity)?;
    require(p.len() == notice(p, p.get(14)), Fault::Invalid)?;
    match p.get(0) {
        0 => materialize(p),
        1 => query(p),
        _ => Err(Fault::Unknown),
    }
}
