//! Apply only after checking both balances and all references.
use super::{
    Check, Fault, List,
    ledger::{EXACT, Journal, Receipt, wide},
    require,
};
struct Order {
    id: u32,
    kind: u32,
    a: u32,
    b: u32,
    r: u32,
    n: u64,
    fact: u32,
    year: i64,
    month: u32,
    day: u32,
}
impl Order {
    fn read(l: List, i: u32) -> Self {
        let v = |k| l.at(i, k);
        Self {
            id: v(0),
            kind: v(1),
            a: v(2),
            b: v(3),
            r: v(4),
            n: wide(v(5), v(6)),
            fact: v(7),
            year: v(8) as i32 as i64,
            month: v(9),
            day: v(10),
        }
    }
}
impl Journal {
    fn deadline(&self, o: &Order) -> Option<u32> {
        if o.month == 0
            || o.month > self.months.n
            || o.day == 0
            || o.day > self.months.at(o.month - 1, 0)
        {
            return None;
        }
        let mut days = i64::from(o.day - 1) - self.origin;
        for j in 0..self.months.n {
            days += (o.year - i64::from(j >= o.month - 1)) * i64::from(self.months.at(j, 0))
        }
        let due = u32::try_from(days.checked_mul(86400)?).ok()?;
        (due >= self.now).then_some(due)
    }
    fn valid(&self, o: &Order) -> u32 {
        if o.a >= self.accounts || (matches!(o.kind, 2 | 5) && o.b >= self.accounts) {
            return 2;
        }
        if o.kind == 5 && o.a == o.b {
            return 6;
        }
        if o.r >= self.resources.n {
            return 3;
        }
        if o.kind == 2 && o.a == o.b {
            return 6;
        }
        0
    }
    fn funds(&self, i: usize, n: u64) -> u32 {
        if self.cash[i] < n {
            8
        } else if self.cash[i] - self.reserved[i] < n {
            9
        } else {
            0
        }
    }
    fn transfer(&mut self, a: u32, b: u32, r: u32, n: u64) -> u32 {
        let (from, to) = (self.index(a, r), self.index(b, r));
        let failure = self.funds(from, n);
        if failure != 0 {
            return failure;
        }
        if self.cash[to] > EXACT - n {
            return 10;
        }
        self.cash[from] -= n;
        self.cash[to] += n;
        0
    }
    fn stock(&mut self, o: &Order, t: &mut Receipt) -> Check<u32> {
        let i = self.index(o.a, o.r);
        if o.kind == 0 {
            if self.cash[i] > EXACT - o.n {
                return Ok(10);
            }
            self.cash[i] += o.n;
            self.total[o.r as usize] += o.n as i64;
            return Ok(0);
        }
        let failure = self.funds(i, o.n);
        if failure != 0 {
            return Ok(failure);
        }
        if o.kind == 1 {
            self.cash[i] -= o.n;
            self.total[o.r as usize] -= o.n as i64;
        } else {
            require(self.held < self.holds.len(), Fault::Capacity)?;
            self.reserved[i] += o.n;
            self.holds[self.held] = [self.next, o.a, o.r, o.n as u32, (o.n >> 32) as u32, o.id, 0];
            self.held += 1;
            t.reservation = self.next;
            self.next += 1;
        }
        Ok(0)
    }
    fn release(&mut self, o: &Order, t: &mut Receipt) -> Check<u32> {
        let Some(j) = (0..self.held).find(|&j| self.holds[j][0] == o.a) else {
            return Ok(5);
        };
        let [id, a, r, lo, hi, _, protected] = self.holds[j];
        require(protected == 0, Fault::Denied)?;
        let n = wide(lo, hi);
        if n == 0 {
            return Ok(5);
        }
        if n < o.n {
            return Ok(15);
        }
        let i = self.index(a, r);
        self.reserved[i] -= o.n;
        self.holds[j][3] = (n - o.n) as u32;
        self.holds[j][4] = ((n - o.n) >> 32) as u32;
        t.reservation = id;
        Ok(0)
    }
    fn lend(&mut self, o: &Order, t: &mut Receipt) -> Check<u32> {
        if self.resources.at(o.r, 0) != 0 {
            return Ok(7);
        }
        let Some(due) = self.deadline(o) else {
            return Ok(14);
        };
        if self.loans[..self.debts].iter().any(|l| l[8] == o.fact) {
            return Ok(13);
        }
        require(self.debts < self.loans.len(), Fault::Capacity)?;
        let failure = self.transfer(o.a, o.b, o.r, o.n);
        if failure != 0 {
            return Ok(failure);
        }
        let (lo, hi) = (o.n as u32, (o.n >> 32) as u32);
        t.obligation = self.debts as u32;
        self.loans[self.debts] = [o.b, o.a, o.r, lo, hi, lo, hi, self.now, o.fact, due, 0];
        self.debts += 1;
        Ok(0)
    }
    fn repay(&mut self, o: &Order, t: &mut Receipt) -> Check<u32> {
        let i = o.a as usize;
        if i >= self.debts {
            return Ok(4);
        }
        let [a, b, r, _, _, lo, hi, _, _, _, protected] = self.loans[i];
        require(protected == 0, Fault::Denied)?;
        let left = wide(lo, hi);
        if left == 0 {
            return Ok(11);
        }
        if o.n > left {
            return Ok(12);
        }
        let failure = self.transfer(a, b, r, o.n);
        if failure != 0 {
            return Ok(failure);
        }
        self.loans[i][5] = (left - o.n) as u32;
        self.loans[i][6] = ((left - o.n) >> 32) as u32;
        t.obligation = o.a;
        Ok(0)
    }
    pub fn apply(&mut self, l: List, i: u32, t: &mut Receipt) -> Check {
        let o = Order::read(l, i);
        if !matches!(o.kind, 4 | 6) {
            t.conflict = self.valid(&o);
            if t.conflict != 0 {
                return Ok(());
            }
        }
        t.conflict = match o.kind {
            0 | 1 | 3 => self.stock(&o, t)?,
            2 => self.transfer(o.a, o.b, o.r, o.n),
            4 => self.release(&o, t)?,
            5 => self.lend(&o, t)?,
            _ => self.repay(&o, t)?,
        };
        if !matches!(o.kind, 3 | 4) && t.conflict == 0 {
            t.entry = self.entry;
            self.entry += 1
        }
        Ok(())
    }
}
