//! Debit training at its actual location in ascending lot order, using
//! the same roots that the physical workshop later reports.
use super::*;
use crate::milling::Cost;
impl Workshop {
    fn verify_opening(&self, s: &Study) -> Check {
        require(self.at == s.ledger_at, Fault::Conflict)?;
        let t = s.opening.ok_or(Fault::Conflict)?;
        for i in 0..self.stock.n {
            let a = self.stock.at(i, 0);
            let r = self.stock.at(i, 1);
            let j = (0..t.n)
                .find(|&j| t.at(j, 0) == a && t.at(j, 2) == r)
                .ok_or(Fault::Missing)?;
            require(t.at(j, 3) == self.stock.at(i, 3), Fault::Conflict)?
        }
        let j = self.jobs[0];
        require(
            j.recipe == 1 && j.resume == NONE && j.worker == s.worker,
            Fault::Denied,
        )?;
        require(
            j.work == s.work && j.from == s.from && j.until == s.until,
            Fault::Denied,
        )
    }
    fn debit(&mut self, c: &mut Call, t: Cost) -> Check {
        let fits = |l: &Lot| {
            l.owner == t.account
                && l.place == t.place
                && l.amount > 0
                && l.condition > 0
                && (l.until == NONE || l.until > t.at)
        };
        if t.tool != NONE {
            require(
                self.lots[..self.count]
                    .iter()
                    .any(|l| fits(l) && l.resource == t.tool),
                Fault::Conflict,
            )?
        }
        let pos = self.pair(t.account, t.material)?;
        self.free[pos] = self.free[pos]
            .checked_sub(t.amount)
            .ok_or(Fault::Conflict)?;
        let mut left = t.amount;
        while left > 0 {
            let i = (0..self.count)
                .filter(|&i| fits(&self.lots[i]) && self.lots[i].resource == t.material)
                .min_by_key(|&i| self.lots[i].id)
                .ok_or(Fault::Conflict)?;
            let n = self.lots[i].amount.min(left);
            let portion = self.lots[i].take(n)?;
            c.emit([1, t.event, portion.id])?;
            portion.portions(c)?;
            left -= n
        }
        self.operation = self.operation.max(1 + u64::from(t.event));
        Ok(())
    }
    pub(super) fn materialize(&mut self, c: &mut Call, s: &Study) -> Check {
        require(
            self.n == 1 && self.start == s.cut && self.at <= s.time,
            Fault::Denied,
        )?;
        self.verify_opening(s)?;
        for t in &s.cost[..s.n] {
            require(
                t.at >= self.at && t.at <= s.time && t.amount > 0,
                Fault::Conflict,
            )?;
            self.debit(c, *t)?;
            self.at = t.at
        }
        c.put(0)?;
        self.at = s.time;
        self.reconcile()?;
        if s.method == NONE {
            self.n = 0
        }
        self.jobs[0].fast = s.method == s.alt;
        Ok(())
    }
    pub(super) fn distinct(&self, s: &Study, offers: List, prior: List) -> Check {
        let receipts = s.prior.ok_or(Fault::Conflict)?;
        require(prior.n == receipts.n, Fault::Conflict)?;
        for i in 0..prior.n {
            require(prior.at(i, 0) == receipts.at(i, 0), Fault::Conflict)?
        }
        for t in &s.cost[..s.n] {
            require(
                !(0..offers.n).any(|i| offers.at(i, 1) == t.event),
                Fault::Conflict,
            )?
        }
        Ok(())
    }
}
