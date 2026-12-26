//! Only a known promise directed at this individual can be accepted.
//! A matching personal currency transfer can settle at most one claim.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Promise(pub [u32; 9]);
impl Promise {
    pub const fn empty() -> Self {
        Self([NONE; 9])
    }
    fn key(&self) -> (u32, u32) {
        (self.0[2], self.0[0])
    }
}
impl Book {
    pub(super) fn hear(&mut self, i: u32) -> Check {
        let t = |k| self.hearings.at(i, k);
        if t(5) != 1 || t(6) != self.owner {
            return Ok(());
        }
        if self.contact == 2 && self.mediator == t(4) && t(7) == 3 && t(8) == self.other {
            self.mediated = t(2)
        }
        if self.contact != 0 || t(4) != self.other || t(7) != 2 || t(9) != 1 {
            return Ok(());
        }
        let p = self.links;
        let Some(j) = (0..p.n).find(|&j| p.at(j, 1) == t(0) && p.at(j, 2) == t(1)) else {
            return Ok(());
        };
        let (id, topic) = (p.at(j, 0), p.at(j, 3));
        if topic != NONE {
            let d = find(self.topics, topic).ok_or(Fault::Conflict)?;
            if self.disputes[d].debt != 1 {
                return Ok(());
            }
        }
        require(self.used < N && t(11) > 0, Fault::Invalid)?;
        let mut pos = self.used;
        let new = Promise([id, topic, t(2), t(10), t(11), 0, NONE, NONE, NONE]);
        while pos > 0 && self.accepted[pos - 1].key() > new.key() {
            self.accepted[pos] = self.accepted[pos - 1];
            pos -= 1
        }
        self.accepted[pos] = new;
        self.used += 1;
        Ok(())
    }
    pub(super) fn answer(&mut self, i: u32) -> Check {
        let t = |k| self.notices.at(i, k);
        let Some(p) = self.accepted[..self.used]
            .iter_mut()
            .find(|p| p.0[0] == t(10))
        else {
            return Ok(());
        };
        let choice = if t(8) == ACCEPT { 2 } else { 1 };
        if p.0[5] != 0 {
            return require(p.0[5] == choice, Fault::Conflict);
        }
        if self.contact != 0 || t(11) != 0 || t(0) <= p.0[2] {
            return Ok(());
        }
        p.0[5] = choice;
        p.0[6] = t(0);
        if choice == 1 {
            self.contact = 1
        }
        Ok(())
    }
    fn proved(&self, p: Promise, i: u32) -> bool {
        let code = self.notices.at(i, 11);
        let Some(j) = find(self.lines, code) else {
            return false;
        };
        let line = |k| self.lines.at(j as u32, k);
        let who = |a| find(self.accounts, a).map(|k| self.accounts.at(k as u32, 1));
        if line(1) <= p.0[6] || line(1) > self.notices.at(i, 1) {
            return false;
        }
        if line(4) != p.0[3] || line(5) != p.0[4] || line(6) != 1 {
            return false;
        }
        who(line(2)) == Some(self.other) && who(line(3)) == Some(self.owner)
    }
    pub(super) fn settle(&mut self, i: u32) {
        let t = |k| self.notices.at(i, k);
        let list = &self.accepted[..self.used];
        let Some(j) = list.iter().position(|p| p.0[0] == t(10)) else {
            return;
        };
        let p = list[j];
        if p.0[5] != 2 || p.0[7] != NONE || list.iter().any(|p| p.0[8] == t(11)) {
            return;
        }
        if !self.proved(p, i) {
            return;
        }
        if let Some(k) = find(self.topics, p.0[1]) {
            if self.disputes[k].debt == 2 {
                return;
            }
            self.disputes[k].debt = 2
        }
        self.accepted[j].0[7] = t(0);
        self.accepted[j].0[8] = t(11);
        self.trust = (self.trust + 500).min(10000)
    }
}
