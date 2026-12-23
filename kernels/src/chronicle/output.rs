//! Stable order by character and then by fact, regardless of lane count.
use super::{
    Note,
    pledge::Pledge,
    report::{EDIT, EVIDENCE, OWN, RELAY, slot},
};
use crate::rules::{Call, Check, Fault, List, NONE, require};

#[inline(never)]
fn row(c: &mut Call, t: List, j: u32, width: u32) -> Check {
    for k in 0..width {
        c.put(t.at(j, k))?
    }
    Ok(())
}
#[inline(never)]
fn table(c: &mut Call, t: List, width: u32) -> Check {
    c.put(t.n)?;
    for j in 0..t.n {
        row(c, t, j, width)?
    }
    Ok(())
}
impl Note {
    #[inline(never)]
    pub(super) fn fact(&self, c: &mut Call) -> Check {
        c.emit([
            self.key,
            self.s.turns.tick,
            self.id,
            self.band,
            0,
            self.offenders,
        ])?;
        c.emit(self.label.words())
    }
    #[inline(never)]
    fn write(&self, c: &mut Call, at: u32, n: u32) -> Check {
        for k in 0..n {
            c.put(self.s.get(at + k))?
        }
        Ok(())
    }
    fn copies(&self, c: &mut Call) -> Check {
        let s = self.s;
        let mark = c.reserve(1)?;
        let mut n = 0;
        for id in s.ids() {
            for i in 0..s.book.facts.n {
                let m = s.known(id, i);
                if i == self.episode && s.get(slot(id)) == 1 {
                    self.write(c, slot(id) + EDIT, 12)?
                } else if m != NONE {
                    row(c, s.book.copies, m, 12)?
                } else {
                    continue;
                }
                n += 1;
            }
            if self.view[id as usize] != NONE {
                self.write(c, slot(id) + OWN, 12)?;
                n += 1;
            }
        }
        require(n <= 2048, Fault::Capacity)?;
        c.fill(mark, n);
        Ok(())
    }
    #[inline(never)]
    fn incoming(&self, c: &mut Call, id: u32) -> Check<u32> {
        let p = slot(id) + EVIDENCE;
        let n = self.s.get(p);
        for j in 0..n {
            c.emit([id, self.label.topic.arg])?;
            self.write(c, p + 1 + 6 * j, 6)?
        }
        Ok(n)
    }
    fn evidence(&self, c: &mut Call) -> Check {
        let s = self.s;
        let mark = c.reserve(1)?;
        let mut n = 0;
        let t = s.book.evidence;
        for id in s.ids() {
            let patch = s.get(slot(id) + RELAY) == 1;
            let mut pending = patch;
            for j in 0..t.n {
                if t.at(j, 0) != id {
                    continue;
                }
                let key = t.at(j, 1);
                if patch && key == self.label.topic.arg {
                    continue;
                }
                if pending && key > self.label.topic.arg {
                    n += self.incoming(c, id)?;
                    pending = false
                }
                row(c, t, j, 8)?;
                n += 1;
            }
            if pending {
                n += self.incoming(c, id)?
            }
        }
        require(n <= 1024, Fault::Capacity)?;
        c.fill(mark, n);
        Ok(())
    }
    #[inline(never)]
    pub(super) fn state(&self, c: &mut Call, pledge: Pledge) -> Check {
        let s = self.s;
        c.put(s.live)?;
        s.publish(c)?;
        let b = s.book;
        c.put(b.facts.n + 1)?;
        for i in 0..b.facts.n {
            row(c, b.facts, i, 17)?
        }
        self.fact(c)?;
        self.copies(c)?;
        self.evidence(c)?;
        table(c, b.debts, 8)?;
        table(c, b.bands, 3)?;
        table(c, b.walkers, 4)?;
        self.applied(c)?;
        pledge.emit(c, s)?;
        table(c, b.associations, 4)?;
        table(c, b.traits, 5)
    }
}

impl Note {
    #[inline(never)]
    fn rank(&self, i: u32) -> (bool, u32, u32) {
        let m = self.s.known(self.id, i);
        (i == self.episode, self.s.book.copies.at(m, 5), i)
    }
    fn top(&self) -> ([u32; 12], usize) {
        let mut used = 0;
        let mut best = [NONE; 12];
        for i in 0..self.s.book.facts.n {
            if !self.s.details(self.s.known(self.id, i)) {
                continue;
            }
            let priority = self.rank(i);
            let mut k = used;
            while k > 0 && self.rank(best[k - 1]) < priority {
                if k < 12 {
                    best[k] = best[k - 1]
                }
                k -= 1;
            }
            if k < 12 {
                best[k] = i;
                used = (used + 1).min(12)
            }
        }
        for i in 1..used {
            let mut k = i;
            while k > 0 && best[k] < best[k - 1] {
                best.swap(k, k - 1);
                k -= 1
            }
        }
        (best, used)
    }
    pub(super) fn revealed(&self, c: &mut Call) -> Check {
        let s = self.s;
        let (selected, n) = self.top();
        c.put(n as u32)?;
        for &i in &selected[..n] {
            let m = s.known(self.id, i);
            let fresh = i == self.episode && s.get(slot(self.id)) != 0;
            let copy = |j| s.book.copies.at(m, j);
            c.emit([
                copy(1),
                copy(2),
                copy(3 + u32::from(fresh)),
                s.offenders(m, i),
            ])?
        }
        Ok(())
    }
}
