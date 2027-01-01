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

#[derive(Clone, Copy)]
struct Layout {
    people: u32,
    start: u32,
    first: u32,
    count: u32,
}

impl Layout {
    fn account(self, p: &Page, actor: u32) -> Check<u32> {
        let mut found = 0;
        for i in 0..self.people {
            let a = 5 + 5 * i;
            if p.get(H + 4 * i) == actor {
                found = a;
            }
        }
        require(found != 0, Fault::Missing)?;
        Ok(found)
    }

    fn accounts(self, p: &mut Page) -> Check<u64> {
        p.fill(0, p.get(7));
        let mut coins = 0;
        for i in 0..self.people {
            let a = H + i * 4;
            let hunger = p.get(a + 2);
            let fraction = p.get(a + 3);
            require(hunger <= 10000 && fraction < 3600, Fault::Range)?;
            require(hunger < 10000 || fraction == 0, Fault::Range)?;
            for j in 0..i {
                require(p.get(a) != p.get(H + j * 4), Fault::Duplicate)?;
            }
            let cash = p.get(a + 1);
            coins += cash as u64;
            let pos = 5 + 5 * i;
            p.fill(pos, p.get(a));
            p.fill(pos + 1, cash);
            p.fill(pos + 3, hunger);
            p.fill(pos + 4, fraction);
        }
        Ok(coins)
    }
}

fn validate(p: &Page) -> Check<Layout> {
    require(p.len() >= H, Fault::Invalid)?;
    let people = p.get(0);
    require((2..=16).contains(&people), Fault::Capacity)?;
    let start = H + people * 4;
    let closed = p.get(10);
    require(p.len() >= start && closed >= start, Fault::Invalid)?;
    require(p.len() <= start + 64 * OP, Fault::Capacity)?;
    require(closed <= p.len(), Fault::Invalid)?;
    require((closed - start).is_multiple_of(OP), Fault::Invalid)?;
    require((p.len() - start).is_multiple_of(OP), Fault::Invalid)?;
    require(p.get(1) > 0 && p.get(2) > 0, Fault::Invalid)?;
    require((1..=10000).contains(&p.get(4)), Fault::Range)?;
    require(p.get(5) < p.get(6) && p.get(9) >= p.get(11), Fault::Time)?;
    Ok(Layout {
        people,
        start,
        first: 5 + 5 * people,
        count: (p.len() - start) / OP,
    })
}

impl Layout {
    // Count predecessors in the immutable input. All operations share a phase,
    // resource and priority. The unique key is (second, actor, operation).
    fn rank(self, p: &Page, k: u32) -> Check<u32> {
        let t = p.get(k);
        let id = p.get(k + 1);
        let actor = p.get(k + 2);
        require(t <= p.get(9) && t > 0, Fault::Time)?;
        require((k < p.get(10)) == (t <= p.get(11)), Fault::Time)?;
        require(id > 0, Fault::Invalid)?;
        let mut place = 0;
        let mut duplicate = false;
        for j in 0..self.count {
            let b = self.start + OP * j;
            let time = p.get(b);
            let other = p.get(b + 1);
            let owner = p.get(b + 2);
            duplicate |= (other == id) & (b != k);
            let ahead = (owner < actor) | ((owner == actor) & (other < id));
            place += ((time < t) | ((time == t) & ahead)) as u32;
        }
        require(!duplicate, Fault::Duplicate)?;
        Ok(place)
    }

    fn index(self, p: &mut Page) -> Check {
        for i in 0..self.count {
            let k = self.start + OP * i;
            let pos = self.rank(p, k)?;
            require(pos < self.count, Fault::Conflict)?;
            p.fill(self.first + ROW * pos, k);
        }
        Ok(())
    }
}

// Check both amounts before posting a quantity change to the private draft.
fn debit(p: &mut Page, at: u32, n: u32) -> Check {
    let left = p.output(at).checked_sub(n).ok_or(Fault::Conflict)?;
    p.fill(at, left);
    Ok(())
}

fn transfer(p: &mut Page, from: u32, to: u32, n: u32) -> Check {
    let credit = p.output(to).checked_add(n).ok_or(Fault::Range)?;
    debit(p, from, n)?;
    p.fill(to, credit);
    Ok(())
}

fn funds(p: &Page, a: u32) -> Check<u32> {
    p.output(a + 1)
        .checked_sub(p.output(a + 2))
        .ok_or(Fault::Conflict)
}

impl Layout {
    fn expire(self, p: &mut Page, end: u32, now: u32) -> Check {
        let mut i = self.first;
        while i < end {
            let k = p.output(i);
            if p.output(i + 2) == RESERVED && p.get(k + 6) < now {
                let a = self.account(p, p.get(k + 2))?;
                debit(p, a + 2, p.output(i + 6))?;
                p.fill(i + 2, EXPIRED);
                p.fill(i + 3, p.get(k + 6) + 1);
                p.fill(i + 6, 0);
                transfer(p, 1, 0, 1)?;
            }
            i += ROW;
        }
        Ok(())
    }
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

impl Layout {
    fn authorized(self, p: &Page, i: u32, k: u32) -> Check<bool> {
        if p.get(k + 9) != p.get(k + 2) || p.get(k + 2) == p.get(8) {
            return Ok(false);
        }
        require(p.get(k + 10) > 0 && p.get(k + 11) > 0, Fault::Invalid)?;
        let mut j = self.first;
        while j < i {
            let b = p.output(j);
            if p.output(j + 2) != 0 && p.get(b + 10) == p.get(k + 10) {
                require(p.get(b + 11) != p.get(k + 11), Fault::Duplicate)?;
            }
            j += ROW;
        }
        Ok(true)
    }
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

impl Layout {
    fn reserve(self, p: &mut Page, i: u32, k: u32, a: u32) -> Check<u32> {
        if !self.authorized(p, i, k)? {
            return Ok(DENIED);
        }
        if !matches_offer(p, k) {
            return Ok(STALE);
        }
        let hold = terms(p, k)?;
        if p.output(0) == 0 {
            return Ok(STOCK);
        }
        if funds(p, a)? < hold {
            return Ok(FUNDS);
        }
        transfer(p, 0, 1, 1)?;
        p.fill(a + 2, p.output(a + 2) + hold);
        p.fill(i + 2, RESERVED);
        p.fill(i + 3, p.get(k));
        p.fill(i + 6, hold);
        Ok(OK)
    }
}
fn schedule(p: &mut Page, i: u32, k: u32) -> Check<u32> {
    let due = p.get(k).checked_add(1).ok_or(Fault::Time)?;
    p.fill(i + 2, PAID);
    p.fill(i + 3, p.get(k));
    p.fill(i + 4, p.get(k + 1));
    p.fill(i + 5, due);
    Ok(OK)
}

fn pay(p: &mut Page, i: u32, a: u32, seller: u32) -> Check {
    let held = p.output(i + 6);
    debit(p, a + 2, held)?;
    transfer(p, a + 1, seller + 1, held)?;
    p.fill(i + 6, p.get(4) - held);
    transfer(p, 1, 2, 1)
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
    transfer(p, 2, 3, 1)?;
    finish(p, i, k, TAKEN);
    Ok(OK)
}

fn cancel(p: &mut Page, i: u32, k: u32, a: u32, seller: u32) -> Check<u32> {
    if p.get(k + 6) != 1 {
        return Ok(DENIED);
    }
    let refund = p.get(4) - p.output(i + 6);
    if funds(p, seller)? < refund {
        return Ok(REFUND);
    }
    transfer(p, seller + 1, a + 1, refund)?;
    transfer(p, 2, 0, 1)?;
    p.fill(i + 6, 0);
    finish(p, i, k, CANCELLED);
    Ok(OK)
}

fn eat(p: &mut Page, i: u32, k: u32, a: u32) -> Check<u32> {
    let hunger = p.output(a + 3) * 3600 + p.output(a + 4);
    let remaining = hunger.saturating_sub(1200 * 3600);
    p.fill(a + 3, remaining / 3600);
    p.fill(a + 4, remaining % 3600);
    transfer(p, 3, 4, 1)?;
    finish(p, i, k, EATEN);
    Ok(OK)
}

fn repay(p: &mut Page, i: u32, a: u32, seller: u32) -> Check<u32> {
    let n = p.output(i + 6);
    if n == 0 {
        return Ok(CLOSED);
    }
    if funds(p, a)? < n {
        return Ok(FUNDS);
    }
    transfer(p, a + 1, seller + 1, n)?;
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
        (2, RESERVED) => {
            pay(p, i, a, seller)?;
            schedule(p, i, k)
        }
        (3, PAID) => collect(p, i, k),
        (4, BLOCKED) => schedule(p, i, k),
        (5, PAID | BLOCKED) => cancel(p, i, k, a, seller),
        (6, TAKEN) => eat(p, i, k, a),
        (7, TAKEN | EATEN) => repay(p, i, a, seller),
        _ => Ok(CLOSED),
    }
}

impl Layout {
    fn spend(self, p: &mut Page, k: u32, a: u32) -> Check<u32> {
        let dst = self.account(p, p.get(k + 5))?;
        let n = p.get(k + 6);
        require(n > 0 && dst != a, Fault::Invalid)?;
        if funds(p, a)? < n {
            return Ok(FUNDS);
        }
        transfer(p, a + 1, dst + 1, n)?;
        Ok(OK)
    }

    fn apply(self, p: &mut Page, i: u32, k: u32, seller: u32) -> Check<u32> {
        let a = self.account(p, p.get(k + 2))?;
        let op = p.get(k + 4);
        require((1..=8).contains(&op), Fault::Invalid)?;
        if p.get(k + 3) != p.get(2) {
            return Ok(STALE);
        }
        if op == 1 {
            return self.reserve(p, i, k, a);
        }
        if op == 8 {
            return self.spend(p, k, a);
        }
        let mut j = self.first;
        let wanted = p.get(k + 5);
        let mut parent = 0;
        while j < i {
            if p.get(p.output(j) + 1) == wanted {
                parent = j;
            }
            j += ROW;
        }
        if parent == 0 {
            return Ok(CLOSED);
        }
        update(p, parent, k, a, seller)
    }

    fn audit(self, p: &Page, coins: u64) -> Check {
        let mut units = 0;
        for i in 0..5 {
            units += p.output(i) as u64;
        }
        require(units == p.get(7) as u64, Fault::Conflict)?;
        let mut sum = 0;
        for i in 0..self.people {
            let a = 5 + i * 5;
            require(p.output(a + 2) <= p.output(a + 1), Fault::Conflict)?;
            sum += p.output(a + 1) as u64;
        }
        require(coins == sum, Fault::Conflict)
    }
}
pub fn run(p: &mut Page) -> Check {
    let layout = validate(p)?;
    // Allocate the exact draft before initializing any derived references.
    for _ in 0..layout.first + ROW * layout.count {
        p.put(0)?;
    }
    let coins = layout.accounts(p)?;
    let seller = layout.account(p, p.get(8))?;
    layout.index(p)?;
    for j in 0..layout.count {
        let i = layout.first + ROW * j;
        let k = p.output(i);
        require(k >= layout.start && k <= p.len() - OP, Fault::Invalid)?;
        layout.expire(p, i, p.get(k))?;
        let result = layout.apply(p, i, k, seller)?;
        p.fill(i + 1, result);
    }
    layout.expire(p, p.written(), p.get(9))?;
    layout.audit(p, coins)
}
