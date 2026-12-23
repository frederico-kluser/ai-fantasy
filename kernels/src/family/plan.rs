//! A fact is reserved before running the timeline. Ties are losses,
//! moves, outcomes, midpoints and finally new opportunities.
use super::*;
pub(super) const MID: u32 = 120 * 86400;
pub(super) const TERM: u32 = 2 * MID;
#[derive(Clone, Copy)]
pub(super) struct Event {
    pub t: u32,
    pub kind: u32,
    pub fact: u32,
    pub i: u32,
}
impl Event {
    fn key(self) -> (u32, u32, u32) {
        (self.t, self.kind, self.fact)
    }
}
pub(super) struct Plan {
    pub cases: List,
    pub moves: List,
    pub losses: List,
}
impl Plan {
    pub fn read(c: &mut Call) -> Check<Self> {
        let p = Self {
            cases: c.table(7)?,
            moves: c.table(5)?,
            losses: c.table(3)?,
        };
        require(p.cases.n <= 8, Fault::Capacity)?;
        Ok(p)
    }
    fn check_case(&self, i: u32, floor: u32, allowed: u32) -> Check {
        let row = |j| self.cases.at(i, j);
        require(row(1) >= floor && row(1) < 1 << 24, Fault::Conflict)?;
        require(row(0) <= NONE - TERM, Fault::Time)?;
        require(
            (row(3) | row(4)) & !allowed == 0 && row(3).count_ones() <= 2,
            Fault::Invalid,
        )?;
        require(row(5) <= 1 && row(6) <= 2, Fault::Invalid)
    }
    fn unique(&self, fact: u32) -> Check {
        let mut n = 0;
        for t in [self.cases, self.moves, self.losses] {
            for i in 0..t.n {
                n += u32::from(t.at(i, 1) == fact)
            }
        }
        require(n == 1, Fault::Duplicate)
    }
    pub fn validate(&self, p: &care::People, since: u32, used: List, floor: u32) -> Check<u32> {
        let mut next = floor;
        for i in 0..used.n {
            next = next.max(used.at(i, 0).checked_add(1).ok_or(Fault::Range)?)
        }
        for t in [self.cases, self.moves, self.losses] {
            for i in 0..t.n {
                let fact = t.at(i, 1);
                require(t.at(i, 0) >= since && t.at(i, 2) < p.n, Fault::Invalid)?;
                require(
                    !(0..used.n).any(|j| used.at(j, 0) == fact),
                    Fault::Duplicate,
                )?;
                self.unique(fact)?;
                next = next.max(fact.checked_add(1).ok_or(Fault::Range)?)
            }
        }
        for i in 0..self.cases.n {
            self.check_case(i, floor, mask(p.n))?
        }
        for i in 0..self.moves.n {
            let l = self.moves;
            require(
                l.at(i, 3) < p.homes.n && l.at(i, 4) & !mask(p.n) == 0,
                Fault::Invalid,
            )?
        }
        let mut lost = p.dead;
        for i in 0..self.losses.n {
            let bit = 1 << self.losses.at(i, 2);
            require(lost & bit == 0, Fault::Invalid)?;
            lost |= bit
        }
        Ok(next)
    }
    pub fn next(&self, prev: Option<Event>, end: u32) -> Option<Event> {
        let mut best = None;
        for (kind, l, offset) in [
            (0, self.losses, 0),
            (1, self.moves, 0),
            (2, self.cases, TERM),
            (3, self.cases, MID),
            (4, self.cases, 0),
        ] {
            for i in 0..l.n {
                let e = Event {
                    t: l.at(i, 0) + offset,
                    kind,
                    fact: l.at(i, 1),
                    i,
                };
                let after = prev.is_none_or(|v| v.key() < e.key());
                let first = best.is_none_or(|v: Event| v.key() > e.key());
                if e.t <= end && after && first {
                    best = Some(e)
                }
            }
        }
        best
    }
}
