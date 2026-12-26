//! Each positive service interval needs exactly one matching journal
//! record or one refusal. Whole minutes are paid in production close order.
use super::*;
#[derive(Clone, Copy, Default)]
struct Balance {
    total: u32,
    free: u32,
    due: u32,
    owed: u32,
}
struct Cash {
    keys: List,
    balances: [Balance; CASH],
    next: u64,
    at: u32,
    wages: [[u32; 13]; LIMIT],
    n: usize,
}
impl Cash {
    fn read(c: &mut Call, end: u32) -> Check<Self> {
        let at = c.range(0, end)?;
        let next = u64::from(c.next()?);
        let keys = c.table(4)?;
        require(keys.n <= CASH as u32, Fault::Capacity)?;
        let mut b = Self {
            keys,
            balances: [Balance::default(); CASH],
            next,
            at,
            wages: [[0; 13]; LIMIT],
            n: 0,
        };
        let key = |i| (keys.at(i, 0), keys.at(i, 1));
        for i in 0..keys.n {
            require(i == 0 || key(i - 1) < key(i), Fault::Conflict)?;
            let (total, free) = (keys.at(i, 2), keys.at(i, 3));
            require(total >= free, Fault::Funds)?;
            b.balances[i as usize] = Balance {
                total,
                free,
                ..Balance::default()
            }
        }
        Ok(b)
    }
    fn find(&self, account: u32, currency: u32) -> Check<usize> {
        let t = self.keys;
        (0..t.n)
            .position(|i| t.at(i, 0) == account && t.at(i, 1) == currency)
            .ok_or(Fault::Missing)
    }
    fn transfer(&mut self, from: usize, to: usize, paid: u32, at: u32) -> Check<u32> {
        if paid == 0 {
            return Ok(NONE);
        }
        let receipt = u32::try_from(self.next).map_err(|_| Fault::Funds)?;
        self.next += 1;
        self.at = at;
        self.balances[from].free -= paid;
        self.balances[from].total -= paid;
        let b = &mut self.balances[to];
        b.total = b.total.checked_add(paid).ok_or(Fault::Funds)?;
        b.free = b.free.checked_add(paid).ok_or(Fault::Funds)?;
        Ok(receipt)
    }
    fn pay(&mut self, d: &Day, s: Shift) -> Check {
        let t = d.contract(s.contract)?.0;
        let rate = t[6];
        let minutes = s.minutes();
        if rate == 0 || minutes == 0 {
            return Ok(());
        }
        let earned = rate.checked_mul(minutes).ok_or(Fault::Range)?;
        let from = self.find(t[7], t[9])?;
        let to = self.find(t[8], t[9])?;
        require(from != to, Fault::Conflict)?;
        let paid_minutes = minutes.min(self.balances[from].free / rate);
        let paid = paid_minutes * rate;
        let id = self.transfer(from, to, paid, d.end)?;
        let due = earned - paid;
        self.balances[from].due = self.balances[from]
            .due
            .checked_add(due)
            .ok_or(Fault::Range)?;
        self.balances[to].owed = self.balances[to]
            .owed
            .checked_add(due)
            .ok_or(Fault::Range)?;
        self.wages[self.n] = [
            s.contract,
            s.work,
            s.worker,
            t[7],
            t[8],
            t[9],
            d.end,
            minutes,
            paid_minutes,
            earned,
            paid,
            due,
            id,
        ];
        self.n += 1;
        Ok(())
    }
    fn emit(&self, c: &mut Call, d: &Day) -> Check {
        c.emit([d.end, self.at, self.keys.n])?;
        let mut debts = 0;
        for b in &self.balances[..self.keys.n as usize] {
            c.emit([b.total, b.free])?;
            debts += u32::from(b.due != 0 || b.owed != 0)
        }
        d.emit_activity(c)?;
        c.put(self.n as u32)?;
        for &w in &self.wages[..self.n] {
            c.emit(w)?
        }
        c.put(debts)?;
        for i in 0..self.keys.n {
            let b = self.balances[i as usize];
            if b.due != 0 || b.owed != 0 {
                c.emit([self.keys.at(i, 0), self.keys.at(i, 1), b.due, b.owed])?
            }
        }
        Ok(())
    }
}
impl Day {
    fn lookup(&self, id: u32) -> Check<usize> {
        self.activity[..self.n]
            .iter()
            .position(|s| s.work == id && s.effective())
            .ok_or(Fault::Time)
    }
    pub(super) fn pay(&mut self, c: &mut Call) -> Check {
        let mut cash = Cash::read(c, self.end)?;
        let completed = c.table(2)?;
        let refused = c.table(1)?;
        for i in 0..refused.n {
            let k = self.lookup(refused.at(i, 0))?;
            self.activity[k].material()
        }
        let mut last = None;
        for i in 0..completed.n {
            let k = self.lookup(completed.at(i, 0))?;
            let s = self.activity[k];
            let key = (s.end, s.work);
            require(last.is_none_or(|before| before < key), Fault::Time)?;
            require(s.minutes() == completed.at(i, 1), Fault::Time)?;
            cash.pay(self, s)?;
            last = Some(key)
        }
        let count = self.activity[..self.n]
            .iter()
            .filter(|s| s.effective())
            .count();
        require(count == completed.n as usize, Fault::Time)?;
        cash.emit(c, self)
    }
}
