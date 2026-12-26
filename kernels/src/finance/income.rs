//! A movement is evidence for at most one wage or one leg of a trade.
use super::*;
struct Proof {
    account: u32,
    currency: u32,
    from: u32,
    at: u32,
    rows: List,
    used: u32,
    totals: [u32; 8],
}
impl Proof {
    fn add(&mut self, i: usize, v: u32) -> Check {
        self.totals[i] = self.totals[i].checked_add(v).ok_or(Fault::Range)?;
        Ok(())
    }
    fn confirm(&mut self, id: u32, terms: [u32; 5], fault: Fault) -> Check {
        let t = self.rows;
        let i = (0..t.n)
            .find(|&i| t.at(i, 0) == 0 && t.at(i, 1) == id)
            .ok_or(fault)?;
        require(self.used & (1 << i) == 0, fault)?;
        for (k, &v) in terms.iter().enumerate() {
            require(t.at(i, k as u32 + 2) == v, fault)?
        }
        self.used |= 1 << i;
        Ok(())
    }
    fn wage(&mut self, w: List, i: u32) -> Check {
        let v = |k| w.at(i, k);
        require((1..=1440).contains(&v(5)) && v(6) <= v(5), Fault::Denied)?;
        require(v(8).checked_add(v(9)) == Some(v(7)), Fault::Denied)?;
        require(
            u64::from(v(7)) * u64::from(v(6)) == u64::from(v(8)) * u64::from(v(5)),
            Fault::Denied,
        )?;
        if v(10) == NONE {
            require(v(8) == 0, Fault::Denied)?
        } else {
            self.confirm(v(10), [v(4), v(1), v(2), v(3), v(8)], Fault::Denied)?
        }
        self.add(0, v(7))?;
        self.add(1, v(8))?;
        self.add(2, v(9))
    }
    fn wages(&mut self, w: List) -> Check {
        for i in 0..w.n {
            let applicable = |k| {
                w.at(k, 2) == self.account
                    && w.at(k, 3) == self.currency
                    && (self.from..=self.at).contains(&w.at(k, 4))
            };
            if !applicable(i) {
                continue;
            }
            require(
                !(0..i).any(|k| applicable(k) && w.at(k, 0) == w.at(i, 0)),
                Fault::Denied,
            )?;
            self.wage(w, i)?
        }
        Ok(())
    }
    fn market(&mut self, c: &mut Call) -> Check {
        if c.range(0, 1)? == 0 {
            return Ok(());
        }
        let (at, currency) = (c.next()?, c.next()?);
        require(
            (self.from..=self.at).contains(&at) && currency == self.currency,
            Fault::Conflict,
        )?;
        let (grain, kg, price) = (c.next()?, c.next()?, c.next()?);
        let (orders, trades) = (c.table(4)?, c.table(6)?);
        for i in 0..trades.n {
            let bid = find(orders, trades.at(i, 0)).ok_or(Fault::Conflict)?;
            let ask = find(orders, trades.at(i, 1)).ok_or(Fault::Conflict)?;
            require(
                orders.at(bid, 1) == 0 && orders.at(ask, 1) == 1,
                Fault::Conflict,
            )?;
            require(
                orders.at(ask, 3) == trades.at(i, 2) && trades.at(i, 3) == price,
                Fault::Conflict,
            )?;
            let buyer = orders.at(bid, 2);
            let seller = orders.at(ask, 2);
            self.confirm(
                trades.at(i, 5),
                [at, buyer, seller, currency, price],
                Fault::Conflict,
            )?;
            self.confirm(
                trades.at(i, 4),
                [at, seller, buyer, grain, kg],
                Fault::Conflict,
            )?;
            self.record_trade(buyer, seller, price)?;
        }
        Ok(())
    }

    fn record_trade(&mut self, buyer: u32, seller: u32, price: u32) -> Check {
        if buyer == self.account {
            self.add(6, price)?
        }
        if seller == self.account {
            self.add(7, price)?
        }
        Ok(())
    }
    fn credit(&mut self) -> Check {
        let t = self.rows;
        for i in 0..t.n {
            if t.at(i, 2) < self.from || t.at(i, 5) != self.currency {
                continue;
            }
            let amount = t.at(i, 6);
            if t.at(i, 0) == 1 && t.at(i, 4) == self.account {
                self.add(3, amount)?
            }
            if t.at(i, 0) == 2 && t.at(i, 3) == self.account {
                let fees = t.at(i, 7);
                self.add(4, amount.checked_sub(fees).ok_or(Fault::Invalid)?)?;
                self.add(5, fees)?
            }
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut s = Proof {
        account: c.next()?,
        currency: c.next()?,
        from: c.next()?,
        at: c.next()?,
        rows: c.table(8)?,
        used: 0,
        totals: [0; 8],
    };
    require(s.from <= s.at, Fault::Invalid)?;
    s.wages(c.table(11)?)?;
    s.market(c)?;
    s.credit()?;
    c.emit(s.totals)
}
