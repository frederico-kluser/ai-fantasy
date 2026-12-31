//! Bounded chronological merge. One lane owns a clock and its receipts.
use crate::draws::{Key, philox};
use crate::rules::{Call, Check, Fault, List, require};

const MAX_EVENTS: u32 = 16;

fn join(lo: u32, hi: u32) -> u64 {
    lo as u64 | ((hi as u64) << 32)
}

fn read(c: &mut Call) -> Check<u64> {
    Ok(join(c.next()?, c.next()?))
}

fn split(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}

fn block(key: Key, cursor: u64) -> [u32; 4] {
    let [lo, hi] = split(cursor);
    philox([lo, hi, 0, 0], key)
}

#[derive(Clone, Copy)]
struct Event {
    id: u64,
    actor: u32,
    phase: u32,
    resource: u32,
    priority: u32,
    start: u64,
    due: u64,
}

impl Event {
    fn at(list: List, i: u32) -> Self {
        Self {
            id: join(list.at(i, 0), list.at(i, 1)),
            actor: list.at(i, 2),
            phase: list.at(i, 3),
            resource: list.at(i, 4),
            priority: list.at(i, 5),
            start: join(list.at(i, 6), list.at(i, 7)),
            due: join(list.at(i, 8), list.at(i, 9)),
        }
    }

    fn precedes(self, other: Self) -> bool {
        if self.due != other.due {
            return self.due < other.due;
        }
        if self.phase != other.phase {
            return self.phase < other.phase;
        }
        if self.resource != other.resource {
            return self.resource < other.resource;
        }
        if self.priority != other.priority {
            return self.priority > other.priority;
        }
        if self.actor != other.actor {
            return self.actor < other.actor;
        }
        self.id < other.id
    }

    fn competes(self, other: Self) -> bool {
        self.resource != 0
            && self.due == other.due
            && self.phase == other.phase
            && self.resource == other.resource
    }

    fn emit(self, c: &mut Call, status: u32, draw: u32) -> Check {
        c.emit(split(self.id))?;
        c.emit([self.actor, self.phase, self.resource, self.priority])?;
        c.emit(split(self.start))?;
        c.emit(split(self.due))?;
        c.emit([status, draw])
    }
}

fn validate(list: List, now: u64, until: u64) -> Check<u64> {
    require(until >= now, Fault::Time)?;
    require(list.n <= MAX_EVENTS, Fault::Capacity)?;
    let mut count = 0u64;
    for i in 0..list.n {
        let item = Event::at(list, i);
        require(item.due >= now && item.start <= item.due, Fault::Time)?;
        for j in 0..i {
            let id = join(list.at(j, 0), list.at(j, 1));
            require(item.id != id, Fault::Duplicate)?;
        }
        count += (item.due <= until) as u64;
    }
    Ok(count)
}

// No per-lane heap or stack array. The mask only indexes validated rows.
fn first(list: List, used: u32) -> Check<(u32, Event)> {
    let mut best: Option<(u32, Event)> = None;
    for i in 0..list.n {
        let bit = 1u32 << i;
        if used & bit == 0 {
            let item = Event::at(list, i);
            if best.is_none_or(|(_, old)| item.precedes(old)) {
                best = Some((bit, item));
            }
        }
    }
    best.ok_or(Fault::Missing)
}

fn emit(c: &mut Call, list: List, until: u64, key: Key, mut cursor: u64) -> Check {
    let mut used = 0;
    let mut previous = None;
    for _ in 0..list.n {
        let (bit, item) = first(list, used)?;
        used |= bit;
        if item.due > until {
            item.emit(c, (item.start <= until) as u32, 0)?;
        } else {
            let denied = previous.is_some_and(|other| item.competes(other));
            item.emit(c, 2 + denied as u32, block(key, cursor)[0])?;
            previous = Some(item);
            cursor += 1;
        }
    }
    Ok(())
}

pub(super) fn advance(c: &mut Call) -> Check {
    let now = read(c)?;
    let until = read(c)?;
    let key = Key(c.next()?, c.next()?);
    let cursor = read(c)?;
    let list = c.table(10)?;
    let count = validate(list, now, until)?;
    let next = cursor.checked_add(count).ok_or(Fault::Range)?;
    c.emit(split(until))?;
    c.emit(split(next))?;
    c.emit(block(key, next))?;
    c.put(list.n)?;
    emit(c, list, until, key, cursor)
}
