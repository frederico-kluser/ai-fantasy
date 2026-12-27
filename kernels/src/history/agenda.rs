//! TEM-03. Roots are applied before the instant. Children are evaluated
//! only for consumed causes, using the next wave at the same second. A
//! consumed revision keeps its slot, so its event can be scheduled again.
use crate::rules::{Call, Check, Fault, List, NONE, require};
const LIMIT: usize = 30;
const PENDING: u32 = 0;
const PROCESSED: u32 = 1;
const CANCELLED: u32 = 2;

#[derive(Clone, Copy, Default)]
struct Event {
    id: u32,
    rev: u32,
    at: u32,
    wave: u32,
    phase: u32,
    parent: u32,
    state: u32,
}

impl Event {
    fn key(self) -> [u32; 5] {
        [self.at, self.wave, self.phase, self.id, self.rev]
    }
    fn emit(self, c: &mut Call) -> Check {
        if self.state == CANCELLED {
            c.emit([self.id, self.rev])
        } else {
            c.emit([
                self.id,
                self.rev,
                self.at,
                self.wave,
                self.phase,
                self.parent,
            ])
        }
    }
}
struct Queue {
    now: u32,
    slots: u32,
    depth: u32,
    children: u32,
    n: usize,
    charged: u32,
    list: [Event; LIMIT],
    outcomes: [u32; LIMIT],
}
impl Queue {
    /// The newest revision of an event.
    fn find(&self, id: u32) -> Option<usize> {
        (0..self.n).rev().find(|&i| self.list[i].id == id)
    }
    fn next(&self, state: u32) -> Option<usize> {
        (0..self.n)
            .filter(|&i| self.list[i].state == state)
            .min_by_key(|&i| {
                let e = self.list[i];
                if state == CANCELLED {
                    [e.id, 0, 0, 0, 0]
                } else {
                    e.key()
                }
            })
    }
    fn reserve(&mut self, at: u32, parent: Option<Event>, ignore: usize) -> Check {
        let active = (0..self.n)
            .filter(|&j| j != ignore && self.list[j].state == PENDING && self.list[j].at == at)
            .count() as u32;
        require(active < self.slots, Fault::Budget)?;
        if parent.is_some() && at == self.now {
            require(self.charged < self.slots, Fault::Budget)?;
            self.charged += 1
        }
        Ok(())
    }
    fn cancel(&mut self, id: u32, revision: u32) -> Check<u32> {
        require(revision > 0, Fault::Invalid)?;
        let i = self.find(id).ok_or(Fault::Missing)?;
        let item = &mut self.list[i];
        if revision != item.rev || item.state == PROCESSED {
            return Ok(2);
        }
        if item.state == CANCELLED {
            return Ok(4);
        }
        item.state = CANCELLED;
        Ok(3)
    }
    /// Slot and number of the next revision. Only a pending one is replaced.
    fn revision(&self, id: u32, rev: u32, kind: u32) -> Check<(usize, u32)> {
        let Some(i) = self.find(id) else {
            require(kind == 0, Fault::Missing)?;
            return Ok((self.n, rev.checked_add(1).ok_or(Fault::Range)?));
        };
        let e = self.list[i];
        require(kind == 1 || e.state != PROCESSED, Fault::Cycle)?;
        require(kind == 1, Fault::Duplicate)?;
        require(rev == e.rev && e.state != CANCELLED, Fault::Conflict)?;
        let slot = if e.state == PROCESSED { self.n } else { i };
        Ok((slot, rev.checked_add(1).ok_or(Fault::Range)?))
    }
    fn action(&mut self, q: List, i: u32, parent: Option<Event>) -> Check<u32> {
        let f = |j| q.at(i, j);
        let (kind, id, rev, at, phase) = (f(2), f(3), f(4), f(5), f(6));
        require(kind <= 2 && id != NONE, Fault::Invalid)?;
        if kind == 2 {
            return self.cancel(id, rev);
        }
        require(phase < 7, Fault::Range)?;
        require(parent.is_none() || at >= self.now, Fault::Time)?;
        let (j, rev) = self.revision(id, rev, kind)?;
        let wave = if at > self.now {
            0
        } else {
            parent.map_or(0, |e| e.wave + 1)
        };
        require(wave <= self.depth, Fault::Budget)?;
        self.reserve(at, parent, j)?;
        self.list[j] = Event {
            id,
            rev,
            at,
            wave,
            phase,
            parent: f(0),
            state: PENDING,
        };
        self.n = self.n.max(j + 1);
        Ok(1)
    }
    fn children(&mut self, q: List, cause: Option<Event>) -> Check {
        let source = cause.map_or([NONE, 0], |e| [e.id, e.rev]);
        let mut count = 0;
        for i in 0..q.n {
            if [q.at(i, 0), q.at(i, 1)] == source {
                count += 1;
                require(cause.is_none() || count <= self.children, Fault::Budget)?;
                self.outcomes[i as usize] = self.action(q, i, cause)?;
            }
        }
        Ok(())
    }
    /// A child names the revision that caused it. Only a root may continue
    /// from a revision consumed before this instant.
    fn open(&mut self, q: List) -> Check {
        for i in 0..q.n {
            let child = q.at(i, 0) != NONE;
            let fresh = q.at(i, 2) != 0 || q.at(i, 4) == 0;
            require(child == (q.at(i, 1) != 0), Fault::Invalid)?;
            require(!child || fresh, Fault::Invalid)?
        }
        self.children(q, None)?;
        // A past second is valid only in a root that another root removed.
        let first = self.next(PENDING).map_or(self.now, |i| self.list[i].at);
        require(first >= self.now, Fault::Time)
    }
    fn run(&mut self, q: List) -> Check {
        self.open(q)?;
        self.charged = self.list[..self.n]
            .iter()
            .filter(|e| e.at == self.now && e.state == PENDING)
            .count() as u32;
        while let Some(index) = self.next(PENDING) {
            let head = self.list[index];
            if head.at != self.now {
                break;
            }
            self.consume(q, head)?
        }
        Ok(())
    }
    fn consume(&mut self, q: List, head: Event) -> Check {
        // Remove the entire due phase before invoking any of its rules.
        let mut due = [0; LIMIT];
        let mut n = 0;
        while let Some(i) = self.next(PENDING) {
            let e = self.list[i];
            if (e.at, e.wave, e.phase) != (head.at, head.wave, head.phase) {
                break;
            }
            due[n] = i;
            n += 1;
            self.list[i].state = PROCESSED
        }
        for &i in &due[..n] {
            self.children(q, Some(self.list[i]))?
        }
        Ok(())
    }
    fn publish(&mut self, c: &mut Call, n: usize) -> Check {
        let groups = [PROCESSED, PENDING, CANCELLED];
        for state in groups {
            c.put(
                self.list[..self.n]
                    .iter()
                    .filter(|e| e.state == state)
                    .count() as u32,
            )?
        }
        for &outcome in &self.outcomes[..n] {
            c.put(outcome)?
        }
        for state in groups {
            while let Some(i) = self.next(state) {
                self.list[i].emit(c)?;
                self.list[i].state = NONE
            }
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut queue = Queue {
        now: c.next()?,
        slots: c.range(1, 65536)?,
        depth: c.range(0, 63)?,
        children: c.range(0, 256)?,
        n: 0,
        charged: 0,
        list: [Event::default(); LIMIT],
        outcomes: [0; LIMIT],
    };
    let input = c.table(7)?;
    require(input.n <= LIMIT as u32, Fault::Capacity)?;
    queue.run(input)?;
    queue.publish(c, input.n as usize)
}
