//! Post commitments only after choosing a complete basket. Goods share
//! the same deadline and are already in event order. Visits close later.
use super::*;
struct Ledger {
    cash: [[u32; 2]; KEYS],
    goods: [[u32; 3]; KEYS],
    delivery: [u32; N],
    loss: [u32; N],
    next: u64,
    time: u32,
}
impl Ledger {
    fn from(s: &Budget) -> Self {
        let mut b = Self {
            cash: [[0; 2]; KEYS],
            goods: [[0; 3]; KEYS],
            delivery: [NONE; N],
            loss: [NONE; N],
            next: s.next,
            time: s.time,
        };
        for i in 0..s.cash.n {
            b.cash[i as usize] = [s.cash.at(i, 2), s.cash.at(i, 3)]
        }
        for i in 0..s.stock.n {
            b.goods[i as usize] = [s.stock.at(i, 2), s.stock.at(i, 3), s.stock.at(i, 4)]
        }
        b
    }
    fn fresh(&mut self) -> Check<u32> {
        let value = u32::try_from(self.next).map_err(|_| Fault::Range)?;
        self.next += 1;
        Ok(value)
    }
    fn buy(&mut self, s: &Budget, i: usize) -> Check {
        let o = &s.offers[i];
        self.time = self.time.max(o.at);
        if o.price > 0 {
            for k in 0..2 {
                self.cash[s.owner][k] -= o.price;
                let a = &mut self.cash[o.account][k];
                *a = a.checked_add(o.price).ok_or(Fault::Funds)?;
            }
        }
        if o.kind == 2 {
            return Ok(());
        }
        self.delivery[i] = self.fresh()?;
        self.goods[o.stock][0] -= o.qty;
        self.goods[o.stock][1] -= o.qty;
        let received = self.goods[o.stock][2]
            .checked_add(o.qty)
            .ok_or(Fault::Funds)?;
        if o.kind == 0 {
            self.loss[i] = self.fresh()?;
        } else {
            for j in 0..s.stock.n {
                if s.stock.at(j, 1) == o.resource {
                    self.goods[j as usize][2] = received
                }
            }
        }
        Ok(())
    }
    fn publish(&self, s: &Budget, c: &mut Call, w: Score) -> Check {
        let spent = w.cost + s.rent;
        let net = s.income.wrapping_sub(spent);
        c.emit([
            w.points,
            self.time,
            u32::try_from(self.next).unwrap_or(NONE),
            s.available,
            s.principal,
            spent,
            net,
            self.cash[s.owner][0],
            s.cash.n,
        ])?;
        for item in &self.cash[..s.cash.n as usize] {
            c.emit(*item)?
        }
        c.put(s.stock.n)?;
        for item in &self.goods[..s.stock.n as usize] {
            c.emit(*item)?
        }
        Ok(())
    }
}
impl Budget {
    fn refusal(&self, r: Row, i: usize) -> u32 {
        let t = &self.offers[i];
        if t.cap == PEOPLE || t.price > self.auth.at(t.cap as u32, 1) {
            0
        } else if t.price > self.available {
            1
        } else if !Score::feasible(r, i as u32 + 1) {
            2
        } else {
            3
        }
    }
    #[inline(never)]
    pub(super) fn settle(&self, c: &mut Call, r: Row, w: Score) -> Check {
        let mut book = Ledger::from(self);
        for i in 0..self.n {
            if w.mask & (1 << i) != 0 {
                book.buy(self, i)?
            }
        }
        book.publish(self, c, w)?;
        c.emit([w.mask, w.mask.count_ones()])?;
        for i in 0..self.n {
            if w.mask & (1 << i) == 0 {
                continue;
            }
            let a = Score::best(r, i as u32 + 1);
            c.emit([
                self.offers[i].id,
                book.delivery[i],
                book.loss[i],
                a.cost,
                a.food,
                a.points,
                a.mask,
            ])?
        }
        c.put(self.n as u32 - w.mask.count_ones())?;
        for i in 0..self.n {
            if w.mask & (1 << i) == 0 {
                c.emit([self.offers[i].id, self.refusal(r, i)])?
            }
        }
        Ok(())
    }
}
