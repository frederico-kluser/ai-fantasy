//! Compact a campaign only after its surviving memories are known.
//! Facts refer to earlier facts. One descending pass closes that chain.
use super::{Interval, carry::settled};
use crate::campaign::{owned, row};
use crate::rules::{Call, Check, Fault, NONE, require};

const MARK: u32 = 11648;
impl Interval {
    fn cite(&self, key: u32) {
        let i = self.s.book.index(key);
        if i != NONE {
            self.s.put(MARK + i, 1)
        }
    }
    fn evidence(&self, i: u32) -> bool {
        let s = self.s;
        let t = s.book.evidence;
        let owner = t.at(i, 0);
        let pos = s.book.index(t.at(i, 1));
        if pos == NONE {
            return false;
        }
        let m = s.known(owner, pos);
        m != NONE && s.get(9600 + m) != 0 && !self.faded(m)
    }
    #[inline(never)]
    fn references(&self) {
        let s = self.s;
        let b = s.book;
        for i in 0..b.copies.n {
            if s.get(9600 + i) != 0 {
                s.put(MARK + s.get(7424 + i), 1)
            }
        }
        for i in 0..b.evidence.n {
            if self.evidence(i) {
                self.cite(b.evidence.at(i, 3));
                self.cite(b.evidence.at(i, 5))
            }
        }
        for i in 0..b.commitments.n {
            for j in [1, 2, 7] {
                self.cite(b.commitments.at(i, j))
            }
        }
        for i in (0..b.facts.n).rev() {
            let field = |j| b.facts.at(i, j);
            if field(1) == NONE {
                s.put(MARK + i, 1)
            } else if s.get(MARK + i) != 0 && (3..=5).contains(&field(9)) {
                self.cite(field(10))
            }
        }
    }
    fn memories(&self, c: &mut Call) -> Check {
        let s = self.s;
        let count = c.reserve(1)?;
        let mut n = 0;
        for id in s.ids() {
            for i in 0..s.book.facts.n {
                let m = s.known(id, i);
                if m != NONE && s.get(9600 + m) != 0 {
                    self.memory(c, m)?;
                    n += 1
                }
            }
        }
        c.fill(count, n);
        Ok(())
    }
    fn commitments(&self, c: &mut Call, next: u32) -> Check {
        let t = self.s.book.commitments;
        c.put(t.n)?;
        for i in 0..t.n {
            let expired = t.at(i, 6) == 0 && t.at(i, 5) < next;
            for j in 0..8 {
                c.put(if j == 6 && expired { 3 } else { t.at(i, j) })?
            }
        }
        Ok(())
    }
    fn campaign(&self, c: &mut Call) -> Check {
        let s = self.s;
        let b = s.book;
        let mut key = s.turns.start;
        if b.facts.n != 0 {
            key = key.max(b.facts.at(b.facts.n - 1, 0) + 1)
        }
        let next = s.turns.slice + 1;
        require(next != NONE && key != NONE, Fault::Time)?;
        self.references();
        c.emit([self.seed, next, key, s.live])?;
        s.publish(c)?;
        let at = c.reserve(1)?;
        let mut n = 0;
        for i in 0..b.facts.n {
            if s.get(MARK + i) != 0 {
                row(c, b.facts, i, 17)?;
                n += 1
            }
        }
        c.fill(at, n);
        self.memories(c)?;
        owned(c, b.evidence, 8, |i| self.evidence(i))?;
        c.emit([0, 0, 0])?;
        owned(c, b.applied, 2, |_| true)?;
        self.commitments(c, next)?;
        owned(c, b.associations, 4, |_| true)?;
        owned(c, b.traits, 5, |i| !settled(b.traits, i))
    }
    pub(super) fn close(&self, c: &mut Call) -> Check {
        let s = self.s;
        let r = c.team();
        if s.here(r.lane) {
            self.adjust(s.actor(r.lane));
            self.keep(r.lane)
        }
        r.sync();
        let mut j = r.lane;
        while j < s.book.copies.n {
            self.age(j);
            j += r.width
        }
        r.sync();
        if r.lane != 0 {
            return Ok(());
        }
        self.campaign(c)
    }
}
