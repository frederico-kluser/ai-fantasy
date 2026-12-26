//! Keep a physical balance with origin portions and pre-existing holds.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Lot {
    pub id: u32,
    pub owner: u32,
    pub resource: u32,
    pub place: u32,
    pub author: u32,
    pub quality: u32,
    pub condition: u32,
    pub until: u32,
    pub amount: u32,
    pub roots: [[u32; 2]; ROOTS],
}
impl Lot {
    pub const fn empty() -> Self {
        Self {
            id: NONE,
            owner: 0,
            resource: 0,
            place: 0,
            author: 0,
            quality: 10000,
            condition: 10000,
            until: NONE,
            amount: 0,
            roots: [[0; 2]; ROOTS],
        }
    }
    fn read(c: &mut Call) -> Check<Self> {
        let mut a = Self {
            id: c.next()?,
            owner: c.next()?,
            resource: c.next()?,
            place: c.next()?,
            author: c.next()?,
            quality: c.range(0, 10000)?,
            condition: c.range(0, 10000)?,
            until: c.next()?,
            amount: c.range(1, NONE)?,
            ..Self::empty()
        };
        let n = c.range(1, ROOTS as u32)?;
        let mut left = a.amount;
        for i in 0..n as usize {
            let row = [c.next()?, c.range(1, left)?];
            require(i == 0 || a.roots[i - 1][0] < row[0], Fault::Conflict)?;
            a.roots[i] = row;
            left -= row[1];
        }
        require(left == 0, Fault::Conflict)?;
        Ok(a)
    }
    pub fn take(&mut self, amount: u32) -> Check<Self> {
        let mut taken = Self {
            amount,
            roots: [[0; 2]; ROOTS],
            ..*self
        };
        let mut left = amount;
        for i in 0..ROOTS {
            let n = left.min(self.roots[i][1]);
            taken.roots[i] = [self.roots[i][0], n];
            self.roots[i][1] -= n;
            left -= n
        }
        require(left == 0, Fault::Funds)?;
        self.amount -= amount;
        Ok(taken)
    }
    pub fn portions(&self, c: &mut Call) -> Check {
        c.put(self.roots.iter().filter(|a| a[1] > 0).count() as u32)?;
        for &row in &self.roots {
            if row[1] > 0 {
                c.emit(row)?
            }
        }
        Ok(())
    }
    fn emit(&self, c: &mut Call) -> Check {
        c.emit([
            self.id,
            self.owner,
            self.resource,
            self.place,
            self.author,
            self.quality,
            self.condition,
            self.until,
            self.amount,
        ])?;
        self.portions(c)
    }
}
impl Workshop {
    pub(super) fn pair(&self, account: u32, resource: u32) -> Check<usize> {
        let t = self.stock;
        (0..t.n)
            .position(|i| t.at(i, 0) == account && t.at(i, 1) == resource)
            .ok_or(Fault::Conflict)
    }
    pub(super) fn tools(&self) -> Check<List> {
        self.tools.ok_or(Fault::Missing)
    }
    fn read_tools(&mut self, t: List) -> Check {
        require(t.n <= TOOLS as u32, Fault::Capacity)?;
        for i in 0..t.n {
            require(t.at(i, 3) <= 10000, Fault::Conflict)?;
            require(i == 0 || t.at(i - 1, 0) < t.at(i, 0), Fault::Conflict)?;
            self.condition[i as usize] = t.at(i, 3)
        }
        self.tools = Some(t);
        Ok(())
    }
    pub(super) fn open(&mut self, c: &mut Call, taken: List) -> Check {
        let t = self.stock;
        require(t.n <= KEYS as u32, Fault::Capacity)?;
        for i in 0..4 {
            let id = self.material[i];
            require(!self.material[..i].contains(&id), Fault::Conflict)?;
            self.pair(self.source.account, id)?;
        }
        self.count = c.range(0, LOTS as u32)? as usize;
        for i in 0..self.count {
            let lot = Lot::read(c)?;
            require(
                !self.lots[..i].iter().any(|p| p.id == lot.id),
                Fault::Conflict,
            )?;
            require(find(taken, lot.id).is_ok(), Fault::Conflict)?;
            self.pair(lot.owner, lot.resource)?;
            self.lots[i] = lot;
        }
        for i in 0..t.n {
            require(
                self.pair(t.at(i, 0), t.at(i, 1))? == i as usize,
                Fault::Conflict,
            )?;
            require(
                self.amount(i)? == t.at(i, 2) && t.at(i, 3) <= t.at(i, 2),
                Fault::Conflict,
            )?;
            self.free[i as usize] = t.at(i, 3)
        }
        self.read_tools(c.table(7)?)
    }
    fn amount(&self, i: u32) -> Check<u32> {
        let t = self.stock;
        self.lots[..self.count]
            .iter()
            .filter(|a| a.owner == t.at(i, 0) && a.resource == t.at(i, 1))
            .try_fold(0_u32, |sum, a| {
                sum.checked_add(a.amount).ok_or(Fault::Conflict)
            })
    }
    pub(super) fn reconcile(&self) -> Check {
        let t = self.stock;
        for i in 0..t.n {
            let reserved = t.at(i, 2) - t.at(i, 3);
            require(
                self.free[i as usize].checked_add(reserved) == Some(self.amount(i)?),
                Fault::Conflict,
            )?
        }
        Ok(())
    }
    pub(super) fn emit_stock(&self, c: &mut Call) -> Check {
        let t = self.stock;
        c.put(t.n)?;
        for i in 0..t.n {
            c.emit([self.amount(i)?, self.free[i as usize]])?
        }
        let n = self.lots[..self.count]
            .iter()
            .filter(|a| a.amount > 0)
            .count();
        c.put(n as u32)?;
        let mut seen = 0;
        for _ in 0..n {
            let i = (0..self.count)
                .filter(|&k| self.lots[k].amount > 0 && seen & (1 << k) == 0)
                .min_by_key(|&k| self.lots[k].id)
                .ok_or(Fault::Conflict)?;
            seen |= 1 << i;
            self.lots[i].emit(c)?
        }
        let tools = self.tools()?;
        c.put(tools.n)?;
        for i in 0..tools.n {
            c.emit([tools.at(i, 0), self.condition[i as usize]])?
        }
        Ok(())
    }
}
