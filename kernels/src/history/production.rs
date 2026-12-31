//! One independent workshop per lane. No stock or payment is published on refusal.
use crate::rules::{Call, Check, Fault, require};

fn time(c: &mut Call) -> Check<u64> {
    Ok(c.next()? as u64 | ((c.next()? as u64) << 32))
}

fn duration(start: u64, due: u64, now: u64, closed: u64) -> Check<u32> {
    require(start >= closed && start < due && due <= now, Fault::Time)?;
    let elapsed = due - start;
    require(elapsed <= u32::MAX as u64, Fault::Range)?;
    Ok(elapsed as u32)
}

fn price(count: u32, rate: u32) -> Check<u32> {
    let amount = count as u64 * rate as u64;
    require(amount <= u32::MAX as u64, Fault::Range)?;
    Ok(amount as u32)
}

pub(super) fn settle(c: &mut Call) -> Check {
    let revision = c.next()?;
    let closed = time(c)?;
    let place = c.next()?;
    let food = c.next()?;
    let inputs = c.next()?;
    let cash = c.next()?;
    let worker = c.next()?;
    let balance = c.next()?;
    require(c.next()? == revision, Fault::Conflict)?;
    let event = time(c)?;
    require(c.next()? == worker, Fault::Conflict)?;
    require(c.range(0, 1)? == 1, Fault::Denied)?;
    let start = time(c)?;
    let due = time(c)?;
    let seconds = duration(start, due, time(c)?, closed)?;
    let period = c.range(1, u32::MAX)?;
    require(seconds.is_multiple_of(period), Fault::Time)?;
    let produced = seconds / period;
    let consumed = price(produced, c.range(1, u32::MAX)?)?;
    let paid = price(seconds, c.range(1, u32::MAX)?)?;
    let stock = inputs.checked_sub(consumed).ok_or(Fault::Missing)?;
    let treasury = cash.checked_sub(paid).ok_or(Fault::Funds)?;
    let output = food.checked_add(produced).ok_or(Fault::Range)?;
    let received = balance.checked_add(paid).ok_or(Fault::Range)?;
    let next = revision.checked_add(1).ok_or(Fault::Range)?;
    c.emit([next, due as u32, (due >> 32) as u32, place])?;
    c.emit([output, stock, treasury, worker, received])?;
    c.emit([event as u32, (event >> 32) as u32])?;
    c.emit([seconds, produced, consumed, paid])
}
