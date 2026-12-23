//! Relay messages reference the earliest copy of the source. The copy
//! must already exist strictly before transmission.
use super::{Call, Check, Fault, NONE, Plan, require};
impl Plan {
    fn known(&self, id: u32) -> bool {
        id < self.n && id != self.id && self.dead & (1 << id) == 0
    }
    pub fn validate_news(&self) -> Check {
        let w = self.witness;
        let l = self.news;
        for i in 0..w.n {
            let id = w.at(i, 0);
            require(
                self.known(id) && (0..i).all(|j| w.at(j, 0) != id),
                Fault::Denied,
            )?
        }
        for i in 0..l.n {
            let (a, b) = (l.at(i, 0), l.at(i, 1));
            require(a != b && self.known(a) && self.known(b), Fault::Denied)?
        }
        Ok(())
    }
    pub fn publish(&self, c: &mut Call, terminal: Option<u32>) -> Check {
        let l = self.news;
        require(l.n <= 63, Fault::Capacity)?;
        let key = |i| (l.at(i, 2), l.at(i, 0), l.at(i, 1));
        let mut pending = (0..l.n)
            .filter(|&i| key(i).0 <= self.cut)
            .fold(0u64, |m, i| m | (1 << i));
        let Some(end) = terminal else {
            require(pending == 0, Fault::Denied)?;
            return c.put(0);
        };
        let count = self.witness.n + pending.count_ones();
        require(self.offset <= NONE - count, Fault::Range)?;
        c.put(count)?;
        let mut inbox = [(NONE, NONE); 32];
        let mut next = self.offset;
        for id in 0..self.n {
            if (0..self.witness.n).any(|i| self.witness.at(i, 0) == id) {
                inbox[id as usize] = (end, next);
                next += 1;
                c.emit([id, end, NONE])?
            }
        }
        while pending != 0 {
            let i = (0..l.n)
                .filter(|&i| pending & (1 << i) != 0)
                .min_by_key(|&i| key(i))
                .ok_or(Fault::Invalid)?;
            let (at, source, dest) = key(i);
            let (since, parent) = inbox[source as usize];
            require(since < at, Fault::Denied)?;
            if inbox[dest as usize].0 == NONE {
                inbox[dest as usize] = (at, next)
            }
            c.emit([dest, at, parent])?;
            pending &= !(1 << i);
            next += 1
        }
        Ok(())
    }
}
