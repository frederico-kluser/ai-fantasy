//! UNI-03. Authorize a local connection and project a confirmed physical fact.
//! The immutable audience and control mode belong to the world coordinator.
use crate::{Check, Fault, Page, require};

const HEAD: u32 = 8;
const ENGINE: u32 = 1;
const DELEGATED: u32 = 2;
const SERVICE: u32 = 3;
const MEAL: u32 = 1;

// Common prefix: operation, mode, witness, player, active flag, active site,
// closed, number of map sites, followed by the original IDs in map order.
fn layout(p: &Page) -> Check<u32> {
    require(p.len() >= HEAD, Fault::Invalid)?;
    require((ENGINE..=SERVICE).contains(&p.get(1)), Fault::Unknown)?;
    require(
        p.get(2) <= 1 && p.get(4) <= 1 && p.get(6) <= 1,
        Fault::Invalid,
    )?;
    require(p.get(2) == 0 || p.get(1) == ENGINE, Fault::Denied)?;
    require(p.get(4) == 1 || p.get(5) == 0, Fault::Invalid)?;
    require((1..=16).contains(&p.get(7)), Fault::Capacity)?;
    let end = HEAD + p.get(7);
    require(p.len() >= end, Fault::Invalid)?;
    require(site(p, p.get(3)), Fault::Missing)?;
    require(p.get(4) == 0 || site(p, p.get(5)), Fault::Missing)?;
    Ok(end)
}

fn site(p: &Page, id: u32) -> bool {
    for i in 0..p.get(7) {
        if p.get(HEAD + i) == id {
            return true;
        }
    }
    false
}

fn catalog(p: &mut Page, end: u32) -> Check {
    require(p.len() == end, Fault::Invalid)?;
    let mode = p.get(1);
    let open = p.get(6) == 0;
    let advance = open && mode != SERVICE && p.get(2) == 0;
    let report = mode == DELEGATED; // A receipt can still be replayed.
    let service = if open && mode == SERVICE { MEAL } else { 0 };
    p.emit([mode, p.get(2), p.get(3), p.get(4), p.get(5)])?;
    p.emit([advance as u32, report as u32, service, p.get(7)])?;
    for i in HEAD..end {
        p.put(p.get(i))?;
    }
    Ok(())
}

fn request(p: &mut Page, i: u32) -> Check {
    require(p.len() == i + 3, Fault::Invalid)?;
    require(p.get(i) == MEAL, Fault::Unknown)?;
    require(p.get(1) == SERVICE, Fault::Denied)?;
    require(p.get(6) == 0, Fault::Duplicate)?;
    let counter = p.get(i + 1);
    require(site(p, counter), Fault::Missing)?;
    require(p.get(i + 2) <= 1, Fault::Invalid)?;
    let shown = p.get(i + 2) == 1 && p.get(4) == 1 && p.get(5) == counter;
    p.emit([MEAL, counter, shown as u32])
}

// Phase 0 departs, 1..5 are the five FUT-13 findings, 6 reaches the
// represented counter, 7 returns home from the completed UNI-02 visit.
fn movement(p: &Page, i: u32) -> Check {
    let phase = p.get(i);
    let departure = p.get(i + 4);
    let deadline = p.get(i + 5);
    let at = p.get(i + 6);
    let origin = phase == 0 || phase == 2;
    let point = if origin { p.get(i + 2) } else { p.get(i + 3) };
    require(point == p.get(i + 7), Fault::Conflict)?;
    require(departure < deadline && at >= departure, Fault::Time)?;
    if phase == 0 {
        return require(at == departure, Fault::Time);
    }
    require(origin || at >= deadline, Fault::Time)
}

fn fact(p: &Page, i: u32) -> Check {
    require(p.len() >= i + 10, Fault::Invalid)?;
    let n = p.get(i + 9);
    require((1..=15).contains(&n), Fault::Capacity)?;
    require(p.len() == i + 10 + n, Fault::Invalid)?;
    require(
        site(p, p.get(i + 2)) && site(p, p.get(i + 3)),
        Fault::Missing,
    )?;
    let service = p.get(1) == SERVICE;
    let phase = p.get(i);
    require(phase <= 7 && p.get(i + 8) <= 1, Fault::Invalid)?;
    require(phase == 0 || (phase >= 6) == service, Fault::Conflict)?;
    require(service || p.get(i + 8) == 1, Fault::Conflict)?;
    if service && p.get(i + 8) == 1 {
        let counter = if phase == 7 {
            p.get(i + 2)
        } else {
            p.get(i + 3)
        };
        require(p.get(4) == 1 && p.get(5) == counter, Fault::Denied)?;
    }
    movement(p, i)
}

fn kind(phase: u32) -> u32 {
    match phase {
        0 => 0,
        2..=5 => 2,
        7 => 3,
        _ => 1,
    }
}

fn cause(phase: u32) -> u32 {
    match phase {
        1..=3 => phase,
        4 | 5 => 4, // Unavailable. No pass details or rival's identity.
        7 => 5,
        _ => 0,
    }
}

fn project(p: &mut Page, i: u32) -> Check {
    fact(p, i)?;
    let phase = p.get(i);
    let point = p.get(i + 7);
    let shown = p.get(i + 8) == 1;
    let witness = p.get(2) == 1;
    if (witness && p.get(3) != point) || (phase == 6 && !shown) {
        return Ok(());
    }
    let reason = if witness { 0 } else { cause(phase) };
    p.emit([kind(phase), p.get(i + 1), p.get(i + 6), point, reason])?;
    if phase != 0 || witness || !shown {
        return p.emit([0; 5]);
    }
    let due = p.get(i + 5);
    p.emit([1, p.get(i + 3), due - p.get(i + 4), due, p.get(i + 9)])?;
    for k in 0..p.get(i + 9) {
        p.put(p.get(i + 10 + k))?;
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    let i = layout(p)?;
    match p.get(0) {
        0 => catalog(p, i),
        1 => request(p, i),
        2 => project(p, i),
        _ => Err(Fault::Unknown),
    }
}
