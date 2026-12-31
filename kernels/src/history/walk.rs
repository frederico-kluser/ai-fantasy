//! External walks stay pending until the game reports an outcome.
//! The event clock and the resident kernels apply only accepted intervals.
use crate::rules::{Call, Check, Fault, require};

#[inline(always)]
fn time(c: &mut Call) -> Check<u64> {
    let lo = c.next()?;
    let hi = c.next()?;
    Ok(lo as u64 | ((hi as u64) << 32))
}

#[inline(always)]
fn pause(c: &mut Call, now: u64, expected: u64) -> Check {
    let until = time(c)?;
    let stop = time(c)?;
    require(now <= expected && until >= now && stop >= now, Fault::Time)?;
    let cut = until.min(stop).min(expected);
    // A physical barrier takes precedence if both conditions coincide.
    let reason = if cut == expected {
        2
    } else {
        (cut == stop) as u32
    };
    c.emit([
        3,
        reason,
        cut as u32,
        (cut >> 32) as u32,
        (cut != now) as u32,
    ])
}

#[inline(always)]
fn confirm(c: &mut Call, now: u64, expected: u64) -> Check {
    let previous = c.range(0, 3)?;
    let prior = time(c)?;
    let outcome = c.range(1, 3)?;
    let at = time(c)?;
    if previous == 0 {
        require(prior == 0, Fault::Invalid)?;
        require(now <= expected && at >= now, Fault::Time)?;
    } else {
        require(prior == now, Fault::Invalid)?;
        require(previous == outcome && prior == at, Fault::Conflict)?;
    }
    // 1 arrived, 2 obstructed on the road, 3 reached a locked door.
    require(outcome == 2 || at >= expected, Fault::Time)?;
    c.emit([
        4,
        outcome,
        at as u32,
        (at >> 32) as u32,
        (previous != 0) as u32,
    ])
}

#[inline(always)]
pub(super) fn apply(c: &mut Call, mode: u32) -> Check {
    let departure = time(c)?;
    let expected = time(c)?;
    let now = time(c)?;
    require(departure < expected && now >= departure, Fault::Time)?;
    if mode == 3 {
        pause(c, now, expected)
    } else {
        confirm(c, now, expected)
    }
}
