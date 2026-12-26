//! An experiment consumes stock even when it fails. Correct steps are
//! recorded as personal exposure, with no witness and no practice credit.
use super::*;
use crate::milling::Cost;
impl Workshop {
    pub(super) fn experiment(&mut self, c: &mut Call, e: Event, from: u32) -> Check<Receipt> {
        let m = e.method()?;
        if !self.qualified(e.p, m, e.at()) {
            return Ok(e.receipt(6));
        }
        let n = self.recall(e.p, m, e.at());
        let full = e.len() == 6 + m.n();
        let repeated = full
            && n.count() == m.n()
            && (0..m.n()).all(|i| e.get(6 + i) == n.parts[i as usize].understood);
        if repeated {
            return Ok(e.receipt(11));
        }
        if !self.present(e, from) {
            return Ok(e.receipt(4));
        }
        let why = self.consume(e, m)?;
        if why != 0 {
            return Ok(e.receipt(why));
        }
        self.until[e.p] = e.at();
        let correct = full && (0..m.n()).all(|i| e.get(6 + i) == m.value(7 + i));
        if correct {
            self.idea(c, e, m)?
        }
        Ok(Receipt([
            e.id(),
            0,
            m.duration(),
            m.value(4),
            0,
            u32::from(correct),
            0,
        ]))
    }
    fn credential(&self, p: usize, m: Method, until: u32) -> u32 {
        let n = self.recall(p, m, self.cut);
        if self.status(&n, m, self.cut) != 2 || n.present().any(|t| t.expires <= until) {
            return NONE;
        }
        n.cause
    }
    fn decide(&self, s: &mut Study) -> Check {
        require(self.catalog.n == 2, Fault::Invalid)?;
        let basic = self.catalog.find(s.base)?;
        let other = self.catalog.find(s.alt)?;
        require(
            self.catalog.deps[basic.index] == 0
                && self.catalog.deps[other.index] == 1 << basic.index,
            Fault::Invalid,
        )?;
        let same = basic.n() == other.n()
            && (0..basic.n()).all(|i| basic.value(7 + i) == other.value(7 + i));
        require(!same, Fault::Invalid)?;
        let person = self.person(s.worker)?;
        let first = self.credential(person, basic, s.until);
        if first == NONE {
            return Ok(());
        }
        s.method = s.base;
        s.practice = first;
        let next = self.credential(person, other, s.until);
        s.reason = if !s.offered {
            2
        } else if next == NONE {
            4
        } else if s.switching >= 30 {
            3
        } else {
            s.method = s.alt;
            s.practice = next;
            0
        };
        Ok(())
    }
    fn payment(&self, s: &mut Study, e: Event, amount: u32) -> Check {
        let m = e.method()?;
        let t = s.visits;
        let present = |j| t.at(j, 0) == e.get(2) && t.at(j, 2) < e.at() && e.at() <= t.at(j, 3);
        let mut ids = (0..t.n).filter(|&j| present(j));
        let j = ids.next().ok_or(Fault::Conflict)?;
        require(ids.next().is_none(), Fault::Conflict)?;
        s.cost[s.n] = Cost {
            event: e.id(),
            at: e.at(),
            account: e.get(5),
            place: t.at(j, 1),
            material: m.value(3),
            tool: m.value(2),
            amount,
        };
        s.n += 1;
        Ok(())
    }
    pub(super) fn account(
        &self,
        s: &mut Study,
        rows: &[Option<List>],
        receipts: &[Receipt],
    ) -> Check {
        require(s.latest <= self.cut && self.focus.0 == NONE, Fault::Denied)?;
        if !receipts.is_empty() {
            let v = s.visits;
            require(v.n == self.stays.n, Fault::Conflict)?;
            for i in 0..v.n {
                require(
                    self.stays.at(i, 0) == v.at(i, 0)
                        && self.stays.at(i, 1) == v.at(i, 2)
                        && self.stays.at(i, 2) == v.at(i, 3),
                    Fault::Conflict,
                )?
            }
        }
        s.cut = self.cut;
        s.time = self.time;
        s.opening = Some(self.stock);
        s.prior = Some(self.ledger);
        for (raw, r) in rows.iter().flatten().zip(receipts) {
            let e = Event::restore(*raw, self)?;
            require(s.latest <= e.at(), Fault::Denied)?;
            if r.0[3] > 0 {
                self.payment(s, e, r.0[3])?
            }
        }
        self.decide(s)
    }
}
