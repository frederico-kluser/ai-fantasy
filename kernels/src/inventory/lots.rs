//! Root accounting survives repeated splits and merges. Deleted IDs
//! remain allocated until the end of replay to prevent accidental reuse.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Lot {
    pub id: u32,
    pub account: u32,
    pub resource: u32,
    pub amount: u32,
    pub version: u32,
    pub available: u32,
    pub base: u32,
    roots: [u32; ROOTS],
}
impl Lot {
    pub const fn empty() -> Self {
        Self {
            id: 0,
            account: 0,
            resource: 0,
            amount: 0,
            version: 0,
            available: 0,
            base: 0,
            roots: [0; ROOTS],
        }
    }
    fn portions(&self, c: &mut Call, t: List) -> Check {
        c.put(self.roots.iter().filter(|&&a| a > 0).count() as u32)?;
        for i in ordered(t, 0) {
            let amount = self.roots[i as usize];
            if amount > 0 {
                c.emit([t.at(i, 0), amount])?
            }
        }
        Ok(())
    }
    fn take(&mut self, amount: u32, t: List) -> Check<Self> {
        require(amount <= self.amount, Fault::Range)?;
        let mut part = Self {
            amount,
            roots: [0; ROOTS],
            ..*self
        };
        let mut left = amount;
        for i in ordered(t, 0) {
            let k = i as usize;
            let count = self.roots[k].min(left);
            self.roots[k] -= count;
            part.roots[k] = count;
            left -= count;
        }
        require(left == 0, Fault::Conflict)?;
        self.amount -= amount;
        self.version += 1;
        Ok(part)
    }
    fn emit(&self, c: &mut Call, b: &Book) -> Check {
        let t = b.roots;
        let a = index(b.owners, self.account)?;
        let u = index(b.catalog, self.resource)?;
        c.emit([self.id, self.account, self.resource, self.amount])?;
        for k in 4..9 {
            c.put(t.at(self.base, k))?
        }
        c.emit([b.owners.at(a, 1), b.owners.at(a, 2), b.catalog.at(u, 1)])?;
        self.portions(c, t)
    }
}
impl Book {
    pub(super) fn open_lots(&mut self) -> Check {
        let t = self.roots;
        require(t.n <= ROOTS as u32, Fault::Capacity)?;
        unique(t, 0)?;
        for i in 0..t.n {
            self.asset(t, i, 5)?;
            let mut lot = Lot {
                id: t.at(i, 0),
                account: t.at(i, 1),
                resource: t.at(i, 2),
                amount: t.at(i, 3),
                base: i,
                ..Lot::empty()
            };
            require(lot.amount > 0, Fault::Invalid)?;
            self.position(lot.account, lot.resource)?;
            lot.roots[i as usize] = lot.amount;
            self.lots[i as usize] = lot;
            self.used += 1
        }
        for i in 0..self.goods.n {
            require(self.actual(i)? == self.goods.at(i, 2), Fault::Conflict)?
        }
        Ok(())
    }
    pub(super) fn find_lot(&self, id: u32) -> Check<usize> {
        self.lots[..self.used]
            .iter()
            .position(|r| r.id == id && r.amount > 0)
            .ok_or(Fault::Missing)
    }
    pub(super) fn split(&mut self, e: Event) -> Check {
        let k = self.find_lot(e.v(0))?;
        require(
            !self.lots[..self.used].iter().any(|r| r.id == e.v(1)),
            Fault::Duplicate,
        )?;
        require(e.v(2) < self.lots[k].amount, Fault::Range)?;
        require(self.used < LOTS, Fault::Capacity)?;
        let mut part = self.lots[k].take(e.v(2), self.roots)?;
        part.id = e.v(1);
        part.available = e.at();
        part.version = 0;
        self.lots[self.used] = part;
        self.used += 1;
        Ok(())
    }
    pub(super) fn merge(&mut self, e: Event) -> Check {
        let i = self.find_lot(e.v(0))?;
        let j = self.find_lot(e.v(1))?;
        let a = self.lots[i];
        let b = &mut self.lots[j];
        require(
            i != j && a.account == b.account && a.resource == b.resource,
            Fault::Conflict,
        )?;
        require(
            (4..9).all(|k| self.roots.at(a.base, k) == self.roots.at(b.base, k)),
            Fault::Conflict,
        )?;
        b.amount = b.amount.checked_add(a.amount).ok_or(Fault::Range)?;
        b.available = e.at();
        b.version += 1;
        for k in 0..ROOTS {
            b.roots[k] += a.roots[k]
        }
        self.lots[i].amount = 0;
        Ok(())
    }
    pub(super) fn debit(&mut self, e: Event) -> Check {
        let (id, n, operation) = if e.kind() == 2 {
            (e.v(0), e.v(1), e.v(2))
        } else {
            (e.v(4), 1, e.v(5))
        };
        let k = self.find_lot(id)?;
        let mut part = self.lots[k].take(n, self.roots)?;
        let i = self.position(part.account, part.resource)?;
        self.free[i] = self.free[i].checked_sub(n).ok_or(Fault::Funds)?;
        self.post(operation, e.at())?;
        part.base = e.id;
        self.losses[self.lost] = part;
        self.lost += 1;
        Ok(())
    }
    pub(super) fn deliver(&mut self, grant: Event, at: u32) -> Check {
        let k = self.find_lot(grant.v(0)).map_err(|_| Fault::Time)?;
        let lot = &self.lots[k];
        require(lot.version == self.versions[grant.id as usize], Fault::Time)?;
        let i = self.position(lot.account, lot.resource)?;
        let j = self.position(grant.v(2), lot.resource)?;
        self.free[i] = self.free[i].checked_sub(lot.amount).ok_or(Fault::Funds)?;
        self.free[j] = self.free[j].checked_add(lot.amount).ok_or(Fault::Funds)?;
        self.post(grant.v(3), at)?;
        self.lots[k].version += 1;
        self.lots[k].available = at;
        self.lots[k].account = grant.v(2);
        Ok(())
    }
    pub(super) fn emit_lots(&self, c: &mut Call) -> Check {
        let lots = &self.lots[..self.used];
        let n = lots.iter().filter(|r| r.amount > 0).count();
        c.put(n as u32)?;
        let mut seen = 0;
        for _ in 0..n {
            let k = (0..self.used)
                .filter(|&j| seen & (1 << j) == 0 && lots[j].amount > 0)
                .min_by_key(|&j| lots[j].id)
                .ok_or(Fault::Conflict)?;
            seen |= 1 << k;
            lots[k].emit(c, self)?
        }
        c.put(self.lost as u32)?;
        for lot in &self.losses[..self.lost] {
            let e = self.event(lot.base);
            let (kind, op) = if e.kind() == 2 {
                (0, e.v(2))
            } else {
                (1, e.v(5))
            };
            c.emit([lot.id, kind, e.fact(), op])?;
            lot.portions(c, self.roots)?
        }
        Ok(())
    }
}
