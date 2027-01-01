//! FUT-08. One writer for one food lot, its accounts and its entitlements.
//! Replay only commands. All stock and money are derived in the private draft.
use crate::{Check, Fault, Page, require};

const H: u32 = 12;
const OP: u32 = 20;
const ROW: u32 = 7;
const RESERVED: u32 = 1;
const PAID: u32 = 2;
const BLOCKED: u32 = 3;
const TAKEN: u32 = 4;
const EATEN: u32 = 5;
const EXPIRED: u32 = 6;
const CANCELLED: u32 = 7;

const OK: u32 = 1;
const STOCK: u32 = 2;
const FUNDS: u32 = 3;
const CLOSED: u32 = 4;
const DENIED: u32 = 5;
const STALE: u32 = 6;
const OBSTRUCTED: u32 = 7;
const REFUND: u32 = 8;

fn base(p: &Page) -> u32 {
    5 + 5 * p.get(0)
}

fn account(p: &Page, actor: u32) -> Check<u32> {
    for i in 0..p.get(0) {
        let a = 5 + i * 5;
        if p.output(a) == actor {
            return Ok(a);
        }
    }
    Err(Fault::Missing)
}

fn accounts(p: &mut Page) -> Check<u64> {
    p.emit([p.get(7), 0, 0, 0, 0])?;
    let mut coins = 0;
    for i in 0..p.get(0) {
        let a = H + i * 4;
        let hunger = p.get(a + 2);
        let fraction = p.get(a + 3);
        require(hunger <= 10000 && fraction < 3600, Fault::Range)?;
        require(hunger < 10000 || fraction == 0, Fault::Range)?;
        for j in 0..i {
            require(p.get(a) != p.get(H + j * 4), Fault::Duplicate)?;
        }
        coins += p.get(a + 1) as u64;
        p.emit([p.get(a), p.get(a + 1), 0, hunger, fraction])?;
    }
    Ok(coins)
}

fn validate(p: &Page) -> Check {
    require(p.len() >= H, Fault::Invalid)?;
    require((2..=16).contains(&p.get(0)), Fault::Capacity)?;
    let start = H + p.get(0) * 4;
    require(p.len() >= start && p.get(10) >= start, Fault::Invalid)?;
    require(p.len() <= start + 64 * OP, Fault::Capacity)?;
    require(p.get(10) <= p.len(), Fault::Invalid)?;
    require((p.get(10) - start).is_multiple_of(OP), Fault::Invalid)?;
    require((p.len() - start).is_multiple_of(OP), Fault::Invalid)?;
    require(p.get(1) > 0 && p.get(2) > 0, Fault::Invalid)?;
    require((1..=10000).contains(&p.get(4)), Fault::Range)?;
    require(p.get(5) < p.get(6) && p.get(9) >= p.get(11), Fault::Time)
}

fn before(p: &Page, x: u32, y: u32) -> bool {
    if p.get(x) != p.get(y) {
        return p.get(x) < p.get(y);
    }
    if p.get(x + 2) != p.get(y + 2) {
        return p.get(x + 2) < p.get(y + 2);
    }
    p.get(x + 1) < p.get(y + 1)
}

// All operations share a phase, resource and priority. Break ties by actor, ID.
fn insert(p: &mut Page, k: u32) -> Check {
    let t = p.get(k);
    require(t <= p.get(9) && t > 0, Fault::Time)?;
    require((k < p.get(10)) == (t <= p.get(11)), Fault::Time)?;
    require(p.get(k + 1) > 0, Fault::Invalid)?;
    let mut j = H + 4 * p.get(0);
    while j < k {
        require(p.get(j + 1) != p.get(k + 1), Fault::Duplicate)?;
        j += OP;
    }
    let mut i = p.written();
    p.emit([0; 7])?;
    while i > base(p) && before(p, k, p.output(i - ROW)) {
        p.fill(i, p.output(i - ROW));
        i -= ROW;
    }
    p.fill(i, k);
    Ok(())
}

fn shift(p: &mut Page, from: u32, to: u32) {
    p.fill(from, p.output(from) - 1);
    p.fill(to, p.output(to) + 1);
}

fn funds(p: &Page, a: u32) -> u32 {
    p.output(a + 1) - p.output(a + 2)
}

fn transfer(p: &mut Page, src: u32, dst: u32, n: u32) -> Check {
    let credit = p.output(dst + 1).checked_add(n).ok_or(Fault::Range)?;
    p.fill(src + 1, p.output(src + 1) - n);
    p.fill(dst + 1, credit);
    Ok(())
}

fn expire(p: &mut Page, end: u32, now: u32) -> Check {
    let mut i = base(p);
    while i < end {
        let k = p.output(i);
        if p.output(i + 2) == RESERVED && p.get(k + 6) < now {
            let a = account(p, p.get(k + 2))?;
            p.fill(a + 2, p.output(a + 2) - p.output(i + 6));
            p.fill(i + 2, EXPIRED);
            p.fill(i + 3, p.get(k + 6) + 1);
            p.fill(i + 6, 0);
            shift(p, 1, 0);
        }
        i += ROW;
    }
    Ok(())
}

fn matches_offer(p: &Page, k: u32) -> bool {
    p.get(k + 12) == p.get(1)
        && p.get(k + 13) == p.get(2)
        && p.get(k + 14) == p.get(4)
        && p.get(k + 15) == p.get(3)
        && p.get(k + 16) == 1
        && p.get(k + 17) == p.get(5)
        && p.get(k + 18) == p.get(6)
}

fn authorized(p: &Page, i: u32, k: u32) -> Check<bool> {
    if p.get(k + 9) != p.get(k + 2) || p.get(k + 2) == p.get(8) {
        return Ok(false);
    }
    require(p.get(k + 10) > 0 && p.get(k + 11) > 0, Fault::Invalid)?;
    let mut j = base(p);
    while j < i {
        let b = p.output(j);
        if p.output(j + 2) != 0 && p.get(b + 10) == p.get(k + 10) {
            require(p.get(b + 11) != p.get(k + 11), Fault::Duplicate)?;
        }
        j += ROW;
    }
    Ok(true)
}

fn terms(p: &Page, k: u32) -> Check<u32> {
    let until = p.get(k + 6);
    require(
        p.get(5) <= p.get(k + 19) && p.get(k + 19) <= p.get(k),
        Fault::Time,
    )?;
    require(p.get(k) < until && until <= p.get(6), Fault::Time)?;
    let due = p.get(k + 7);
    require(p.get(k + 8) == (due > 0) as u32, Fault::Time)?;
    require(due == 0 || due > until, Fault::Time)?;
    Ok(if due == 0 { p.get(4) } else { 0 })
}

fn reserve(p: &mut Page, i: u32, k: u32, a: u32) -> Check<u32> {
    if !authorized(p, i, k)? {
        return Ok(DENIED);
    }
    if !matches_offer(p, k) {
        return Ok(STALE);
    }
    let hold = terms(p, k)?;
    if p.output(0) == 0 {
        return Ok(STOCK);
    }
    if funds(p, a) < hold {
        return Ok(FUNDS);
    }
    shift(p, 0, 1);
    p.fill(a + 2, p.output(a + 2) + hold);
    p.fill(i + 2, RESERVED);
    p.fill(i + 3, p.get(k));
    p.fill(i + 6, hold);
    Ok(OK)
}

fn schedule(p: &mut Page, i: u32, k: u32) -> Check<u32> {
    let due = p.get(k).checked_add(1).ok_or(Fault::Time)?;
    p.fill(i + 2, PAID);
    p.fill(i + 3, p.get(k));
    p.fill(i + 4, p.get(k + 1));
    p.fill(i + 5, due);
    Ok(OK)
}

fn pay(p: &mut Page, i: u32, k: u32, a: u32, seller: u32) -> Check<u32> {
    let held = p.output(i + 6);
    p.fill(a + 2, p.output(a + 2) - held);
    transfer(p, a, seller, held)?;
    p.fill(i + 6, p.get(4) - held);
    shift(p, 1, 2);
    schedule(p, i, k)
}

fn grant(p: &Page, i: u32, k: u32) -> bool {
    p.get(k + 9) == p.get(k + 2)
        && p.get(k + 10) == p.output(i + 4)
        && p.get(k + 11) == 0x8000_0000
        && p.get(k + 12) == 5
        && p.get(k + 13) == 0
        && p.get(k + 14) == 0
        && p.get(k + 15) == p.output(i + 3)
        && p.get(k + 16) == p.output(i + 5)
}

fn finish(p: &mut Page, i: u32, k: u32, state: u32) {
    p.fill(i + 2, state);
    p.fill(i + 3, p.get(k));
    p.fill(i + 4, 0);
    p.fill(i + 5, 0);
}

fn collect(p: &mut Page, i: u32, k: u32) -> Check<u32> {
    if !grant(p, i, k) {
        return Ok(DENIED);
    }
    require(p.get(k) >= p.output(i + 5), Fault::Time)?;
    if p.get(k + 6) != p.get(3) || p.get(k + 7) != 1 || p.get(k + 8) != 1 {
        finish(p, i, k, BLOCKED);
        return Ok(OBSTRUCTED);
    }
    shift(p, 2, 3);
    finish(p, i, k, TAKEN);
    Ok(OK)
}

fn cancel(p: &mut Page, i: u32, k: u32, a: u32, seller: u32) -> Check<u32> {
    if p.get(k + 6) != 1 {
        return Ok(DENIED);
    }
    let refund = p.get(4) - p.output(i + 6);
    if funds(p, seller) < refund {
        return Ok(REFUND);
    }
    transfer(p, seller, a, refund)?;
    shift(p, 2, 0);
    p.fill(i + 6, 0);
    finish(p, i, k, CANCELLED);
    Ok(OK)
}

fn eat(p: &mut Page, i: u32, k: u32, a: u32) -> u32 {
    let hunger = p.output(a + 3) * 3600 + p.output(a + 4);
    let remaining = hunger.saturating_sub(1200 * 3600);
    p.fill(a + 3, remaining / 3600);
    p.fill(a + 4, remaining % 3600);
    shift(p, 3, 4);
    finish(p, i, k, EATEN);
    OK
}

fn repay(p: &mut Page, i: u32, a: u32, seller: u32) -> Check<u32> {
    let n = p.output(i + 6);
    if n == 0 {
        return Ok(CLOSED);
    }
    if funds(p, a) < n {
        return Ok(FUNDS);
    }
    transfer(p, a, seller, n)?;
    p.fill(i + 6, 0);
    Ok(OK)
}

fn update(p: &mut Page, i: u32, k: u32, a: u32, seller: u32) -> Check<u32> {
    if p.get(p.output(i) + 2) != p.get(k + 2) {
        return Ok(DENIED);
    }
    if p.get(k) <= p.output(i + 3) {
        return Ok(CLOSED);
    }
    match (p.get(k + 4), p.output(i + 2)) {
        (2, RESERVED) => pay(p, i, k, a, seller),
        (3, PAID) => collect(p, i, k),
        (4, BLOCKED) => schedule(p, i, k),
        (5, PAID | BLOCKED) => cancel(p, i, k, a, seller),
        (6, TAKEN) => Ok(eat(p, i, k, a)),
        (7, TAKEN | EATEN) => repay(p, i, a, seller),
        _ => Ok(CLOSED),
    }
}

fn spend(p: &mut Page, k: u32, a: u32) -> Check<u32> {
    let dst = account(p, p.get(k + 5))?;
    let n = p.get(k + 6);
    require(n > 0 && dst != a, Fault::Invalid)?;
    if funds(p, a) < n {
        return Ok(FUNDS);
    }
    transfer(p, a, dst, n)?;
    Ok(OK)
}

fn apply(p: &mut Page, i: u32, k: u32, seller: u32) -> Check<u32> {
    let a = account(p, p.get(k + 2))?;
    let op = p.get(k + 4);
    require((1..=8).contains(&op), Fault::Invalid)?;
    if p.get(k + 3) != p.get(2) {
        return Ok(STALE);
    }
    if op == 1 {
        return reserve(p, i, k, a);
    }
    if op == 8 {
        return spend(p, k, a);
    }
    let mut j = base(p);
    while j < i {
        if p.get(p.output(j) + 1) == p.get(k + 5) {
            return update(p, j, k, a, seller);
        }
        j += ROW;
    }
    Ok(CLOSED)
}

fn audit(p: &Page, coins: u64) -> Check {
    let mut units = 0;
    for i in 0..5 {
        units += p.output(i) as u64;
    }
    require(units == p.get(7) as u64, Fault::Conflict)?;
    let mut sum = 0;
    for i in 0..p.get(0) {
        let a = 5 + i * 5;
        require(p.output(a + 2) <= p.output(a + 1), Fault::Conflict)?;
        sum += p.output(a + 1) as u64;
    }
    require(coins == sum, Fault::Conflict)
}

pub fn run(p: &mut Page) -> Check {
    validate(p)?;
    let coins = accounts(p)?;
    let seller = account(p, p.get(8))?;
    let mut k = H + p.get(0) * 4;
    while k < p.len() {
        insert(p, k)?;
        k += OP;
    }
    let mut i = base(p);
    while i < p.written() {
        let k = p.output(i);
        expire(p, i, p.get(k))?;
        let result = apply(p, i, k, seller)?;
        p.fill(i + 1, result);
        i += ROW;
    }
    expire(p, i, p.get(9))?;
    audit(p, coins)
}
