//! Food and water leave distinct stock at admission. A wake due only to
//! collection moves money, leaves consumption alone and resumes the interval.
use super::{Call, Check, Command, Counters, DRINK, Fault, List, MEAL, WASH, WORK, require};

pub(super) struct Stock {
    cash: [u32; 4],
    reserved: [u32; 4],
    loans: [u32; 32],
    count: usize,
    prior: List,
    charges: List,
    order: [u32; 32],
    paid: u32,
}
impl Stock {
    pub fn read(c: &mut Call, now: u32) -> Check<Self> {
        let mut cash = [0; 4];
        let mut reserved = [0; 4];
        for j in 0..4 {
            cash[j] = c.next()?;
            reserved[j] = c.range(0, cash[j])?
        }
        let debt = c.table(1)?;
        let charges = c.table(4)?;
        let prior = c.table(1)?;
        require(debt.n <= 32 && charges.n <= 32, Fault::Capacity)?;
        let mut s = Self {
            cash,
            reserved,
            loans: [0; 32],
            count: debt.n as usize,
            prior,
            charges,
            paid: 0,
            order: [0; 32],
        };
        for i in 0..debt.n {
            s.loans[i as usize] = debt.at(i, 0)
        }
        s.order(now)?;
        Ok(s)
    }
    fn order(&mut self, now: u32) -> Check {
        let l = self.charges;
        let key = |i| (l.at(i, 0), l.at(i, 1));
        for i in 0..l.n {
            let (at, op) = key(i);
            require(at > now && l.at(i, 3) > 0, Fault::Time)?;
            require((l.at(i, 2) as usize) < self.count, Fault::Missing)?;
            require((0..i).all(|j| key(j).1 != op), Fault::Duplicate)?;
            require(
                (0..self.prior.n).all(|j| self.prior.at(j, 0) != op),
                Fault::Duplicate,
            )?;
            let mut j = i as usize;
            while j > 0 && key(self.order[j - 1]) > key(i) {
                self.order[j] = self.order[j - 1];
                j -= 1
            }
            self.order[j] = i;
        }
        Ok(())
    }
    pub fn contains(&self, op: u32) -> bool {
        (0..self.prior.n).any(|j| self.prior.at(j, 0) == op)
            || (0..self.charges.n).any(|i| self.charges.at(i, 1) == op)
    }
    pub fn due(&self) -> Option<u32> {
        (self.paid < self.charges.n).then(|| self.charges.at(self.order[self.paid as usize], 0))
    }
    fn free(&self, i: usize) -> u32 {
        self.cash[i] - self.reserved[i]
    }
    pub fn collect(&mut self, at: u32) -> Check {
        while self.due() == Some(at) {
            let j = self.order[self.paid as usize];
            let loan = self.charges.at(j, 2) as usize;
            let n = self.charges.at(j, 3);
            if n <= self.loans[loan] && n <= self.free(0) {
                self.cash[0] -= n;
                self.cash[3] = self.cash[3].checked_add(n).ok_or(Fault::Range)?;
                self.loans[loan] -= n;
            }
            self.paid += 1
        }
        Ok(())
    }
    pub fn consume(&mut self, v: &mut Counters, a: Command) -> Check {
        let (index, qty, target, relief) = match a.kind {
            MEAL => {
                require((1..=2).contains(&a.amount), Fault::Invalid)?;
                (1, a.amount, 1, 1200 * a.amount)
            }
            DRINK => (2, 1, 2, 1800),
            WASH => (2, 1, 3, 2000),
            WORK => {
                require(a.amount > 0, Fault::Invalid)?;
                return require(a.amount <= self.free(3), Fault::Funds);
            }
            _ => return Ok(()),
        };
        require(self.free(index) >= qty, Fault::Funds)?;
        self.cash[index] -= qty;
        v.reduce(target, relief);
        Ok(())
    }
    pub fn wage(&mut self, n: u32) -> Check {
        require(self.free(3) >= n, Fault::Funds)?;
        self.cash[3] -= n;
        self.cash[0] = self.cash[0].checked_add(n).ok_or(Fault::Range)?;
        Ok(())
    }
    pub fn write(&self, c: &mut Call) -> Check {
        c.emit(self.cash)?;
        c.put(self.count as u32)?;
        for &v in &self.loans[..self.count] {
            c.put(v)?
        }
        c.put(self.charges.n - self.paid)
    }
}
