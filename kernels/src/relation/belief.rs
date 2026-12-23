//! A retraction changes the present belief, not the injury. Only new
//! witnesses reactivate its reputation cost within a thirty-day window.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Dispute {
    ver: u32,
    hurt: u32,
    flared: u32,
    pub debt: u32,
    pub forgiven: u32,
    seen: u32,
    revised: u32,
}
impl Dispute {
    pub const fn empty() -> Self {
        Self {
            ver: NONE,
            hurt: NONE,
            flared: NONE,
            debt: 0,
            forgiven: NONE,
            seen: 0,
            revised: 0,
        }
    }
    pub fn active(&self, at: u32) -> bool {
        self.flared != NONE && at - self.flared < 30 * 86400
    }
}
fn seen(mask: u32, origins: List, key: u32) -> bool {
    (0..origins.n).any(|i| mask & (1 << i) != 0 && origins.at(i, 2) == key)
}
impl Book {
    fn additions(&self, prior: u32, id: u32, at: u32) -> u32 {
        let t = self.witnesses;
        let mut extra = 0;
        for i in 0..t.n {
            if t.at(i, 0) == id && t.at(i, 1) == at && !seen(prior, t, t.at(i, 2)) {
                extra |= 1 << i
            }
        }
        extra
    }
    pub(super) fn revise(&mut self, i: u32) -> Check {
        let t = self.reviews;
        let (id, at, version) = (t.at(i, 0), t.at(i, 1), t.at(i, 2));
        let j = find(self.topics, id).ok_or(Fault::Conflict)?;
        let d = &mut self.disputes[j];
        if version != d.ver || d.revised == 0 {
            d.revised |= 1 << i
        }
        d.ver = version;
        if version != self.topics.at(j as u32, 1) {
            return Ok(());
        }
        let mask = d.seen;
        let extra = self.additions(mask, id, at);
        let d = &mut self.disputes[j];
        if d.hurt != NONE && extra == 0 {
            return Ok(());
        }
        d.flared = at;
        d.seen |= extra;
        if d.hurt == NONE {
            d.hurt = at;
            if self.topics.at(j as u32, 2) == self.owner {
                d.debt = 1;
                self.trust = (self.trust - 1500).max(-10000)
            }
        }
        Ok(())
    }
    fn history(&self, c: &mut Call, d: &Dispute) -> Check {
        let t = self.witnesses;
        let mut m = d.seen;
        c.put(m.count_ones())?;
        while m != 0 {
            let i = (0..t.n)
                .filter(|&i| m & (1 << i) != 0)
                .min_by_key(|&i| (t.at(i, 1), t.at(i, 2)))
                .ok_or(Fault::Conflict)?;
            c.put(t.at(i, 2))?;
            m &= !(1 << i)
        }
        let t = self.reviews;
        m = d.revised;
        c.put(m.count_ones())?;
        while m != 0 {
            let i = (0..t.n)
                .filter(|&i| m & (1 << i) != 0)
                .min_by_key(|&i| t.at(i, 1))
                .ok_or(Fault::Conflict)?;
            c.emit([t.at(i, 1), t.at(i, 2)])?;
            m &= !(1 << i)
        }
        Ok(())
    }
    pub(super) fn disputes(&self, c: &mut Call) -> Check {
        let t = self.topics;
        let active = |i: u32| self.disputes[i as usize].revised != 0;
        c.put((0..t.n).filter(|&i| active(i)).count() as u32)?;
        let mut last = 0;
        while let Some(i) = (0..t.n)
            .filter(|&i| active(i) && t.at(i, 0) > last)
            .min_by_key(|&i| t.at(i, 0))
        {
            let d = &self.disputes[i as usize];
            last = t.at(i, 0);
            c.emit([last, t.at(i, 3), d.hurt, d.flared, d.debt, d.forgiven])?;
            self.history(c, d)?
        }
        Ok(())
    }
}
