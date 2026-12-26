//! Holds release on expiry or close. Post both legs to the private
//! draft before returning the stock, cash or price.
use super::*;
impl Auction {
    fn post(&mut self) -> Check<u32> {
        let id = u32::try_from(self.operation).map_err(|_| Fault::Funds)?;
        self.operation += 1;
        Ok(id)
    }
    fn reserve(&mut self, i: u32) -> Check {
        let buyer = self.get(i, 1) == 0;
        let (resource, n, position) = if buyer {
            (self.terms.currency, self.get(i, 4), 1)
        } else {
            (self.terms.grain, self.terms.kg, 3)
        };
        let a = self.account(i)?;
        if self.money[a][position] < n {
            self.reason[i as usize] = if buyer { 6 } else { 5 };
            return Ok(());
        }
        self.money[a][position] -= n;
        self.held |= 1 << i;
        let id = self.post()?;
        self.receipt[i as usize] = self.reservations;
        self.holds[self.reservations] = [self.get(i, 0), self.next, resource, n, id, 0, 0];
        self.next = self.next.checked_add(1).ok_or(Fault::Funds)?;
        self.reservations += 1;
        Ok(())
    }
    fn release(&mut self, i: u32, at: u32) -> Check {
        let k = self.receipt[i as usize];
        let pos = if self.get(i, 1) == 0 { 1 } else { 3 };
        let a = self.account(i)?;
        self.money[a][pos] += self.holds[k][3];
        self.holds[k][5] = self.post()?;
        self.holds[k][6] = at;
        self.held &= !(1 << i);
        Ok(())
    }
    pub(super) fn admit(&mut self) -> Check {
        let mut pending = (1_u32 << self.orders.n) - 1;
        for _ in 0..2 * self.orders.n {
            let mut next = (NONE, 2, NONE, 0);
            for i in 0..self.orders.n {
                if self.reason[i as usize] != NONE {
                    continue;
                }
                let bit = 1 << i;
                if pending & bit != 0 {
                    next = next.min((self.get(i, 6), 1, self.get(i, 0), i))
                }
                if self.held & bit != 0 && self.get(i, 7) <= self.terms.at {
                    next = next.min((self.get(i, 7), 0, self.get(i, 0), i))
                }
            }
            let (at, kind, _, i) = next;
            if kind == 2 {
                break;
            }
            if kind == 1 {
                self.reserve(i)?;
                pending &= !(1 << i);
            } else {
                self.reason[i as usize] = 8;
                self.release(i, at)?
            }
        }
        Ok(())
    }
    fn transfer(&mut self, from: usize, to: usize, start: usize, amount: u32) -> Check<u32> {
        for j in start..start + 2 {
            self.money[from][j] = self.money[from][j]
                .checked_sub(amount)
                .ok_or(Fault::Funds)?;
            self.money[to][j] = self.money[to][j].checked_add(amount).ok_or(Fault::Funds)?
        }
        self.post()
    }
    pub(super) fn settle(&mut self) -> Check {
        for k in 0..self.orders.n as usize {
            let i = self.order[k];
            if self.held & (1 << i) == 0 {
                continue;
            }
            if !self.matches[..self.count].iter().any(|r| r.contains(&i)) {
                self.reason[i as usize] = 9
            }
            self.release(i, self.terms.at)?
        }
        for k in 0..self.count {
            let [b, s] = self.matches[k];
            let (buyer, seller) = (self.account(b)?, self.account(s)?);
            let lot = self.get(s, 8);
            let index = find(self.lots, lot).ok_or(Fault::Funds)? as usize;
            let grain = self.transfer(seller, buyer, 2, self.terms.kg)?;
            let cash = self.transfer(buyer, seller, 0, self.price)?;
            self.owner[index] = buyer as u32;
            self.trades[k] = [self.get(b, 0), self.get(s, 0), lot, self.price, grain, cash]
        }
        Ok(())
    }
    pub(super) fn publish(&self, c: &mut Call) -> Check {
        c.emit([self.price, self.terms.at, self.next, self.accounts.n])?;
        for &a in &self.money[..self.accounts.n as usize] {
            c.emit(a)?
        }
        c.put(self.lots.n)?;
        for i in 0..self.lots.n {
            let a = self.owner[i as usize];
            let t = self.accounts;
            c.emit([self.lots.at(i, 0), t.at(a, 0), t.at(a, 1), t.at(a, 2)])?
        }
        c.put(self.orders.n - 2 * self.count as u32)?;
        for &i in &self.order[..self.orders.n as usize] {
            let reason = self.reason[i as usize];
            if reason != NONE {
                c.emit([self.get(i, 0), reason])?
            }
        }
        c.put(self.reservations as u32)?;
        for &r in &self.holds[..self.reservations] {
            c.emit(r)?
        }
        c.put(self.count as u32)?;
        for &r in &self.trades[..self.count] {
            c.emit(r)?
        }
        c.put(self.draw_count as u32)?;
        for &r in &self.draws[..self.draw_count] {
            c.emit(r)?
        }
        Ok(())
    }
}
