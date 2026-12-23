//! Subset of the original books frozen at the terminal second. The
//! handoff never allocates an heir or settles an unearned wage.
use super::{Call, Check, Fault, List, Plan, require};
pub(super) struct Books {
    pub jobs: List,
    pay: List,
    used: List,
    accounts: List,
    resources: List,
    stock: List,
    rights: List,
    loans: List,
    dependents: List,
}
fn order(l: List, field: u32) -> Check<[u32; 63]> {
    let mut order = [0; 63];
    require(l.n <= 63, Fault::Capacity)?;
    let key = |i| (l.at(i, field), l.at(i, 0));
    for i in 0..l.n {
        let mut j = i as usize;
        while j > 0 && key(order[j - 1]) > key(i) {
            order[j] = order[j - 1];
            j -= 1
        }
        order[j] = i
    }
    Ok(order)
}
fn ids(c: &mut Call, l: List, include: impl Fn(u32) -> bool) -> Check {
    c.put((0..l.n).filter(|&i| include(i)).count() as u32)?;
    for i in 0..l.n {
        if include(i) {
            c.put(i)?
        }
    }
    Ok(())
}
impl Books {
    pub fn read(c: &mut Call) -> Check<Self> {
        Ok(Self {
            jobs: c.table(4)?,
            pay: c.table(7)?,
            used: c.table(1)?,
            accounts: c.table(1)?,
            resources: c.table(1)?,
            stock: c.table(4)?,
            rights: c.table(3)?,
            loans: c.table(3)?,
            dependents: c.table(1)?,
        })
    }
    fn own(&self, id: u32, account: u32) -> bool {
        account < self.accounts.n && self.accounts.at(account, 0) == id
    }
    fn paid_job(&self, id: u32) -> Option<u32> {
        (0..self.jobs.n)
            .find(|&j| self.jobs.at(j, 0) == id && self.jobs.at(j, 3) == 0)
            .map(|i| self.jobs.at(i, 2))
    }
    pub fn validate(&self, id: u32) -> Check {
        for i in 0..self.jobs.n {
            let v = |k| self.jobs.at(i, k);
            require(v(1) < v(2) && v(3) <= 3, Fault::Invalid)?
        }
        for i in 0..self.pay.n {
            let v = |k| self.pay.at(i, k);
            require(
                self.paid_job(v(0)).is_some_and(|end| end <= v(1)),
                Fault::Conflict,
            )?;
            require(
                v(3) != v(4) && v(3) < self.accounts.n && self.own(id, v(4)),
                Fault::Conflict,
            )?;
            require(
                v(5) < self.resources.n && self.resources.at(v(5), 0) == 1 && v(6) > 0,
                Fault::Conflict,
            )?;
            require(
                (0..self.used.n).all(|j| self.used.at(j, 0) != v(2)),
                Fault::Conflict,
            )?;
            require(
                (0..i).all(|j| self.pay.at(j, 0) != v(0) && self.pay.at(j, 2) != v(2)),
                Fault::Conflict,
            )?
        }
        for i in 0..self.stock.n {
            let f = |k| self.stock.at(i, k);
            require(
                f(0) < self.accounts.n && f(1) < self.resources.n && f(3) <= f(2),
                Fault::Invalid,
            )?
        }
        Ok(())
    }
    fn status(&self, c: &mut Call, t: u32, dead: bool) -> Check {
        let q = order(self.jobs, 1)?;
        c.put(self.jobs.n)?;
        for &i in &q[..self.jobs.n as usize] {
            let f = |k| self.jobs.at(i, k);
            let state = if f(2) <= t {
                0
            } else if dead {
                1 + u32::from(f(1) >= t)
            } else {
                3 + u32::from(f(1) <= t)
            };
            c.emit([f(0), state, f(2).min(t).saturating_sub(f(1))])?
        }
        Ok(())
    }
    fn balances(&self, c: &mut Call, id: u32) -> Check {
        let l = self.accounts;
        ids(c, l, |i| self.own(id, i))?;
        if (0..l.n).all(|i| !self.own(id, i)) {
            return c.put(0);
        }
        c.put(self.resources.n)?;
        for r in 0..self.resources.n {
            let (mut sum, mut reserved) = (0u32, 0u32);
            for i in 0..self.stock.n {
                let f = |k| self.stock.at(i, k);
                if f(1) == r && self.own(id, f(0)) {
                    sum = sum.checked_add(f(2)).ok_or(Fault::Range)?;
                    reserved = reserved.checked_add(f(3)).ok_or(Fault::Range)?
                }
            }
            c.emit([r, sum, reserved, sum - reserved])?
        }
        Ok(())
    }
    fn payments(&self, c: &mut Call, end: u32) -> Check {
        let q = order(self.pay, 1)?;
        let complete = |i| self.paid_job(self.pay.at(i, 0)).is_some_and(|t| t <= end);
        c.put((0..self.pay.n).filter(|&i| complete(i)).count() as u32)?;
        for &i in &q[..self.pay.n as usize] {
            if complete(i) {
                c.put(self.pay.at(i, 2))?
            }
        }
        Ok(())
    }
    pub fn close(&self, c: &mut Call, p: &Plan, terminal: Option<u32>) -> Check {
        self.status(c, terminal.unwrap_or(p.cut), terminal.is_some())?;
        let Some(end) = terminal else { return Ok(()) };
        self.balances(c, p.id)?;
        ids(c, self.rights, |i| {
            let f = |k| self.rights.at(i, k);
            f(0) == p.id && f(1) <= end && end < f(2)
        })?;
        ids(c, self.loans, |i| {
            let f = |k| self.loans.at(i, k);
            f(2) > 0 && (self.own(p.id, f(0)) || self.own(p.id, f(1)))
        })?;
        self.payments(c, end)?;
        c.put(self.dependents.n)?;
        for i in 0..self.dependents.n {
            let id = self.dependents.at(i, 0);
            require(id < p.n && id != p.id, Fault::Invalid)?;
            c.put(id)?
        }
        Ok(())
    }
}
