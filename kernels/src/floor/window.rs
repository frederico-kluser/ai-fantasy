//! Five-second windows. One lane per incoming event verifies identities,
//! filters idempotent retries and ranks by (instant, ID) in device memory.
//! The first urgency suppresses the interrupted tick. A peer with the
//! same timestamp is still published. The upper time edge is exclusive.
use crate::{
    device::Row,
    rules::{Call, Check, Fault, List, NONE, require},
};

#[derive(Clone, Copy)]
struct Window {
    at: u32,
    carry: u32,
    ticks: u32,
    past: List,
    events: List,
}

pub(super) fn moment(e: [u32; 5]) -> Check<()> {
    let [at, id, kind, who, amount] = e;
    require(at != NONE && id != NONE && kind < 3, Fault::Range)?;
    let valid = match kind {
        0 => who < 32 && amount == 0,
        1 => who == NONE && amount == 0,
        _ => who < 32,
    };
    require(valid, Fault::Invalid)
}
fn duplicate(e: [u32; 5], rows: List, n: u32) -> Check<bool> {
    let mut seen = false;
    for i in 0..n {
        if rows.at(i, 1) == e[1] {
            require(rows.fields::<5>(i) == e, Fault::Conflict)?;
            seen = true
        }
    }
    Ok(seen)
}

impl Window {
    fn read(c: &mut Call) -> Check<Self> {
        let at = c.range(0, NONE - 1)?;
        let carry = c.next()?;
        let ticks = c.range(0, 6)?;
        let past = c.table(5)?;
        let events = c.table(5)?;
        require(past.n <= 128 && events.n <= 64, Fault::Capacity)?;
        Ok(Self {
            at,
            carry,
            ticks,
            past,
            events,
        })
    }
    fn filter(self, i: u32) -> Check<u32> {
        let e = self.events.fields(i);
        moment(e)?;
        if duplicate(e, self.past, self.past.n)? || duplicate(e, self.events, i)? {
            return Ok(NONE);
        }
        require(e[0] >= self.at, Fault::Time)?;
        Ok(0)
    }
    fn history(self, i: u32) -> Check {
        let e = self.past.fields(i);
        moment(e)?;
        require(e[0] <= self.at, Fault::Time)?;
        require(!duplicate(e, self.past, i)?, Fault::Duplicate)
    }
    fn key(self, i: u32) -> (u32, u32) {
        (self.events.at(i, 0), self.events.at(i, 1))
    }
    fn order(self, r: Row) {
        let base = r.mode.workspace() as u32;
        let mut j = r.lane;
        while j < self.past.n {
            r.put(
                base + 128 + j,
                self.history(j).err().map_or(0, |e| e as u32),
            );
            j += r.width
        }
        let i = r.lane;
        if i < self.events.n {
            r.put(base + i, self.filter(i).unwrap_or_else(|e| e as u32))
        }
        r.sync();
        if i < self.events.n && r.get(base + i) == 0 {
            let key = self.key(i);
            let rank = (0..self.events.n)
                .filter(|&k| r.get(base + k) == 0 && self.key(k) < key)
                .count();
            r.put(base + 64 + rank as u32, i)
        }
        r.sync()
    }
    fn count(self, r: Row) -> Check<u32> {
        let base = r.mode.workspace() as u32;
        let mut n = 0;
        for i in 0..self.past.n {
            if let Some(f) = Fault::decode(r.get(base + 128 + i)) {
                return Err(f);
            }
        }
        for i in 0..self.events.n {
            let status = r.get(base + i);
            if let Some(f) = Fault::decode(status) {
                return Err(f);
            }
            n += (status == 0) as u32
        }
        Ok(n)
    }
    fn event(self, r: Row, i: u32) -> [u32; 5] {
        self.events
            .fields(r.get(r.mode.workspace() as u32 + 64 + i))
    }
    fn write(self, c: &mut Call, start: u32, end: u32) -> Check {
        c.put(end - start)?;
        for i in start..end {
            c.emit(self.event(c.team(), i))?
        }
        Ok(())
    }
    fn run(self, c: &mut Call) -> Check {
        let r = c.team();
        let n = self.count(r)?;
        let mut due = self
            .at
            .checked_add(self.ticks * 5)
            .filter(|&t| t < NONE)
            .ok_or(Fault::Time)?;
        let mut urgent = NONE;
        let mut cursor = 0;
        while cursor < n {
            let [at, id, kind, _, _] = self.event(r, cursor);
            if at > due || at == due && urgent == NONE {
                break;
            }
            if kind == 1 && urgent == NONE {
                urgent = id;
                due = at;
            }
            cursor += 1;
        }
        let elapsed = due - self.at;
        let ticks = elapsed / 5;
        let carry = self.carry.checked_add(elapsed % 5).ok_or(Fault::Time)?;
        require(cursor + self.past.n <= 128, Fault::Capacity)?;
        c.emit([self.at, due, carry, ticks, self.ticks - ticks, urgent])?;
        self.write(c, 0, cursor)?;
        self.write(c, cursor, n)
    }
}

pub(super) fn run(c: &mut Call) -> Check {
    let window = Window::read(c)?;
    window.order(c.team());
    if c.team().lane == 0 {
        window.run(c)
    } else {
        Ok(())
    }
}
