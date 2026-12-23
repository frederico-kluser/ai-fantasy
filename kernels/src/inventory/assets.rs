//! The opening pairs physical stock and book amounts before reservations.
//! Every later debit retains the locked portion and the opening ownership.
use super::*;
impl Book {
    pub(super) fn initial(&mut self) -> Check {
        require(self.goods.n <= STOCK as u32, Fault::Capacity)?;
        unique(self.owners, 0)?;
        unique(self.places, 0)?;
        let t = self.goods;
        for i in 0..t.n {
            let pair = |j| (t.at(j, 0), t.at(j, 1));
            require(!(0..i).any(|j| pair(i) == pair(j)), Fault::Conflict)?;
            require(t.at(i, 2) >= t.at(i, 3), Fault::Conflict)?;
            index(self.owners, t.at(i, 0))?;
            index(self.catalog, t.at(i, 1)).map_err(|_| Fault::Invalid)?;
            self.free[i as usize] = t.at(i, 3)
        }
        unique(self.catalog, 0).map_err(|_| Fault::Invalid)?;
        for i in 0..self.catalog.n {
            require(self.catalog.at(i, 1) < 4, Fault::Invalid)?;
            for j in 0..self.owners.n {
                self.position(self.owners.at(j, 0), self.catalog.at(i, 0))
                    .map_err(|_| Fault::Invalid)?;
            }
        }
        Ok(())
    }
    pub(super) fn asset(&self, t: List, i: u32, start: u32) -> Check<u32> {
        require(t.at(i, start) < self.pop, Fault::Missing)?;
        require(
            t.at(i, start + 2) <= 10000 && t.at(i, start + 3) <= 10000,
            Fault::Invalid,
        )?;
        index(self.places, t.at(i, start + 1))
    }
    pub(super) fn places_valid(&self) -> Check {
        unique(self.buildings, 1)?;
        for i in 0..self.buildings.n {
            let p = self.asset(self.buildings, i, 0)?;
            require(self.places.at(p, 1) == 0, Fault::Missing)?
        }
        Ok(())
    }
    pub(super) fn position(&self, account: u32, resource: u32) -> Check<usize> {
        let t = self.goods;
        (0..t.n)
            .position(|i| t.at(i, 0) == account && t.at(i, 1) == resource)
            .ok_or(Fault::Missing)
    }
    pub(super) fn actual(&self, i: u32) -> Check<u32> {
        let t = self.goods;
        let mut quantity = 0_u32;
        for lot in &self.lots[..self.used] {
            if lot.account == t.at(i, 0) && lot.resource == t.at(i, 1) {
                quantity = quantity.checked_add(lot.amount).ok_or(Fault::Conflict)?
            }
        }
        Ok(quantity)
    }
    pub(super) fn balances(&self, c: &mut Call) -> Check {
        for i in 0..self.goods.n {
            let actual = self.actual(i)?;
            let reserved = self.goods.at(i, 2) - self.goods.at(i, 3);
            let free = self.free[i as usize];
            require(free.checked_add(reserved) == Some(actual), Fault::Conflict)?;
            c.emit([actual, free])?
        }
        Ok(())
    }
    pub(super) fn emit_catalog(&self, c: &mut Call) -> Check {
        let t = self.catalog;
        c.put(t.n)?;
        for i in ordered(t, 0) {
            c.emit([t.at(i, 0), t.at(i, 1)])?
        }
        Ok(())
    }
    pub(super) fn emit_buildings(&self, c: &mut Call) -> Check {
        let t = self.buildings;
        c.put(t.n)?;
        for i in ordered(t, 1) {
            c.emit([t.at(i, 0), t.at(i, 1), t.at(i, 2), t.at(i, 3)])?;
            let r = self.rights;
            let active = |j| {
                r.at(j, 0) == t.at(i, 1)
                    && r.at(j, 5) <= self.cut
                    && (6..=7).all(|k| r.at(j, k) == NONE || self.cut < r.at(j, k))
            };
            c.put((0..r.n).filter(|&j| active(j)).count() as u32)?;
            for j in 0..r.n {
                if active(j) {
                    c.emit([
                        r.at(j, 1),
                        r.at(j, 2),
                        r.at(j, 3),
                        r.at(j, 4),
                        r.at(j, 5),
                        r.at(j, 6),
                    ])?
                }
            }
        }
        Ok(())
    }
}
