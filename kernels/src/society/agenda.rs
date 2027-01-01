//! FUT-01. Four pages reduce into one canonical stream per clock.
use crate::draws::{Key, philox};
use crate::{Check, Fault, Page, require};

fn wide(p: &Page, i: u32) -> u64 {
    p.get(i) as u64 | ((p.get(i + 1) as u64) << 32)
}

fn split(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}

fn draw(p: &Page, cursor: u64) -> [u32; 4] {
    let [lo, hi] = split(cursor);
    philox([lo, hi, 0, 0], Key(p.get(4), p.get(5)))
}

#[derive(Clone, Copy)]
struct Candidate {
    i: u32,
    due: u64,
    phase: u32,
    resource: u32,
    priority: u32,
    actor: u32,
    id: u64,
}

fn offset(i: u32) -> u32 {
    9 + 10 * i
}

impl Candidate {
    fn at(p: &Page, i: u32) -> Self {
        let k = offset(i);
        Self {
            i,
            due: wide(p, k + 8),
            phase: p.get(k + 3),
            resource: p.get(k + 4),
            priority: p.get(k + 5),
            actor: p.get(k + 2),
            id: wide(p, k),
        }
    }

    fn earlier(self, b: Self) -> bool {
        if self.due != b.due {
            return self.due < b.due;
        }
        if self.phase != b.phase {
            return self.phase < b.phase;
        }
        if self.resource != b.resource {
            return self.resource < b.resource;
        }
        if self.priority != b.priority {
            return self.priority > b.priority;
        }
        if self.actor != b.actor {
            return self.actor < b.actor;
        }
        self.id < b.id
    }

    fn competes(self, b: Self) -> bool {
        self.resource != 0
            && self.resource == b.resource
            && self.due == b.due
            && self.phase == b.phase
    }
}

fn validate(p: &Page, n: u32, until: u64) -> Check<u64> {
    let now = wide(p, 0);
    require(now <= until, Fault::Time)?;
    let mut count = 0;
    for i in 0..n {
        let c = Candidate::at(p, i);
        require(c.due >= now && wide(p, offset(i) + 6) <= c.due, Fault::Time)?;
        for j in 0..i {
            require(c.id != wide(p, offset(j)), Fault::Duplicate)?;
        }
        count += (c.due <= until) as u64;
    }
    Ok(count)
}

fn bids(p: &Page, n: u32) -> Check {
    let base = offset(n);
    require(p.len() > base, Fault::Invalid)?;
    let count = p.get(base);
    require(
        count <= n && p.len() == base + 1 + count * 7,
        Fault::Invalid,
    )?;
    for i in 0..count {
        let k = base + 1 + i * 7;
        let id = wide(p, k);
        let mut found = false;
        for j in 0..n {
            found |= id == wide(p, offset(j));
        }
        require(found, Fault::Missing)?;
        for j in 0..i {
            require(id != wide(p, base + 1 + j * 7), Fault::Duplicate)?;
        }
    }
    Ok(())
}

// Eligibility is evaluated at dispatch, before reserving an exclusive unit.
fn quote(p: &Page, id: u64) -> Option<u32> {
    let base = offset(p.get(8));
    for i in 0..p.get(base) {
        let k = base + 1 + i * 7;
        if wide(p, k) == id {
            let fresh = p.get(k + 2) == p.get(k + 3);
            let price = p.get(k + 4);
            let funded = p.get(k + 5) >= price;
            return (fresh && funded && p.get(k + 6) != 0).then_some(price);
        }
    }
    Some(0)
}

fn minimum(p: &Page, used: u64, start: u32, end: u32) -> Option<Candidate> {
    let mut head = None;
    for i in start..end {
        if used & (1u64 << i) == 0 {
            let c = Candidate::at(p, i);
            if head.is_none_or(|old| c.earlier(old)) {
                head = Some(c);
            }
        }
    }
    head
}

// Count all proposals at the next deadline and phase across every page.
fn group(p: &Page, used: u64, n: u32) -> Check<u32> {
    let mut head = None;
    for page in 0..n.div_ceil(16) {
        if let Some(c) = minimum(p, used, 16 * page, n.min(16 * page + 16)) {
            if head.is_none_or(|old| c.earlier(old)) {
                head = Some(c);
            }
        }
    }
    let first = head.ok_or(Fault::Missing)?;
    let mut count = 0;
    for i in 0..n {
        let k = offset(i);
        let same = wide(p, k + 8) == first.due && p.get(k + 3) == first.phase;
        count += (same && used & (1u64 << i) == 0) as u32;
    }
    Ok(count)
}

struct Cut {
    until: u64,
    cursor: u64,
    granted: Option<Candidate>,
}

impl Cut {
    fn emit(&mut self, p: &mut Page, c: Candidate) -> Check {
        let k = offset(c.i);
        for j in 0..10 {
            p.put(p.get(k + j))?;
        }
        if c.due > self.until {
            let active = wide(p, k + 6) <= self.until;
            return p.emit([active as u32, 0, 0, 0, 0]);
        }
        let block = draw(p, self.cursor);
        self.cursor += 1;
        let price = quote(p, c.id);
        let taken = self.granted.is_some_and(|other| c.competes(other));
        if let Some(fee) = price.filter(|_| !taken) {
            self.granted = Some(c);
            return p.emit([2, block[0], fee, 0, 0]);
        }
        let [lo, hi] = split(self.until.checked_add(1).ok_or(Fault::Time)?);
        p.emit([3, block[0], 0, lo, hi])
    }
}

fn compact(p: &mut Page, n: u32, mut cut: Cut) -> Check {
    let mut used = 0;
    let mut remaining = n;
    while remaining != 0 {
        let count = group(p, used, n)?;
        require(count > 0 && count <= remaining, Fault::Invalid)?;
        for _ in 0..count {
            let c = minimum(p, used, 0, n).ok_or(Fault::Missing)?;
            used |= 1u64 << c.i;
            cut.emit(p, c)?;
        }
        remaining -= count;
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    require(p.len() >= 9, Fault::Invalid)?;
    let n = p.get(8);
    require(n <= 64, Fault::Capacity)?;
    bids(p, n)?;
    let until = wide(p, 2);
    let count = validate(p, n, until)?;
    let cursor = wide(p, 6);
    let next = cursor.checked_add(count).ok_or(Fault::Range)?;
    p.emit(split(until))?;
    p.emit(split(next))?;
    p.emit(draw(p, next))?;
    p.put(n)?;
    compact(
        p,
        n,
        Cut {
            until,
            cursor,
            granted: None,
        },
    )
}
