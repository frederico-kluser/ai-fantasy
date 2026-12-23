//! Preview transfers in payment order. Accepted midnight entries have
//! provenance in the preceding day and are posted exactly once on opening.
use super::{
    Call, Check, Fault, List, NONE, require,
    routine::{DAY, Day, Offer},
};

#[derive(Clone, Copy, Default)]
struct Transfer {
    from: u32,
    to: u32,
    amount: u32,
    at: u32,
    id: u32,
    event: u32,
}
impl Transfer {
    fn new(o: Offer, account: u32) -> Self {
        let (from, to) = if o.activity == 0 {
            (o.other, account)
        } else {
            (account, o.other)
        };
        Self {
            from,
            to,
            amount: o.amount,
            at: o.pay,
            id: o.op,
            event: o.id,
        }
    }
    fn fields(self) -> [u32; 5] {
        [self.event, self.id, self.from, self.to, self.amount]
    }
    fn key(self) -> (u32, u32) {
        (self.at, self.id)
    }
    fn apply(self, accounts: List, b: &mut [u32; 32]) -> u32 {
        if self.from.max(self.to) >= accounts.n {
            return 10;
        }
        if self.from == self.to {
            return 11;
        }
        let (from, to) = (self.from as usize, self.to as usize);
        if b[from] < self.amount {
            return 8;
        }
        if b[from] - self.amount < accounts.at(self.from, 3) {
            return 9;
        }
        if b[to] > NONE - self.amount {
            return 14;
        }
        b[from] -= self.amount;
        b[to] += self.amount;
        0
    }
}
#[derive(Default)]
pub(super) struct Book {
    start: [u32; 32],
    entries: [Transfer; 32],
    len: usize,
    accrued: u32,
}
impl Book {
    pub fn open(d: &Day, c: &mut Call) -> Check<Self> {
        let mut b = Self::default();
        for i in 0..d.accounts.n {
            b.start[i as usize] = d.accounts.at(i, 2);
            require(d.accounts.at(i, 3) <= d.accounts.at(i, 2), Fault::Funds)?
        }
        let accepted = c.table(5)?;
        let prior = c.table(5)?;
        require(accepted.n == prior.n, Fault::Conflict)?;
        for i in 0..prior.n {
            let f = |k| prior.at(i, k);
            let t = Transfer {
                event: f(0),
                id: f(1),
                from: f(2),
                to: f(3),
                amount: f(4),
                at: d.start,
            };
            require(
                (0..accepted.n).any(|j| (0..5).all(|k| accepted.at(j, k) == f(k))),
                Fault::Conflict,
            )?;
            require(!b.taken(d, t) && t.amount > 0, Fault::Duplicate)?;
            require(d.opened <= d.start && Self::proof(d, t), Fault::Conflict)?;
            b.push(t)?
        }
        require(b.preview(d, None) == 0, Fault::Conflict)?;
        Ok(b)
    }
    fn proof(d: &Day, t: Transfer) -> bool {
        d.spans().any(|r| {
            if r.id != t.event || r.who != d.id || r.from < d.start.saturating_sub(DAY) {
                return false;
            }
            match r.kind {
                0 => t.to == d.account && r.to <= d.start,
                1 | 3 => t.from == d.account && r.to == d.start,
                _ => false,
            }
        })
    }
    fn taken(&self, d: &Day, t: Transfer) -> bool {
        self.entries[..self.len]
            .iter()
            .any(|v| v.id == t.id || v.event == t.event)
            || (0..d.used.n).any(|i| d.used.at(i, 0) == t.id)
    }
    pub fn check(&self, d: &Day, o: Offer) -> Check {
        let bad = self.entries[..self.len]
            .iter()
            .any(|t| t.event == o.id || t.event == o.meeting);
        require(
            !bad && (o.amount == 0 || !self.taken(d, Transfer::new(o, d.account))),
            Fault::Duplicate,
        )
    }
    fn push(&mut self, t: Transfer) -> Check {
        let mut j = self.len;
        require(j < self.entries.len(), Fault::Capacity)?;
        while j > 0 && self.entries[j - 1].key() > t.key() {
            self.entries[j] = self.entries[j - 1];
            j -= 1
        }
        self.entries[j] = t;
        self.len += 1;
        Ok(())
    }
    pub fn post(&mut self, d: &Day, o: Offer) -> Check {
        if o.amount > 0 {
            if o.activity == 0 {
                self.accrued = self.accrued.checked_add(o.amount).ok_or(Fault::Range)?
            }
            self.push(Transfer::new(o, d.account))?
        }
        Ok(())
    }
    pub fn preview(&self, d: &Day, offer: Option<Offer>) -> u32 {
        let mut balances = self.start;
        let mut extra = offer.map(|o| Transfer::new(o, d.account));
        let mut availability = offer.filter(|o| o.activity != 0);
        for &t in &self.entries[..self.len] {
            if let Some(o) = availability
                && t.at > o.from
            {
                let code = funds(d, &balances, o.amount);
                if code != 0 {
                    return code;
                }
                availability = None
            }
            if let Some(q) = extra
                && q.key() < t.key()
            {
                let code = q.apply(d.accounts, &mut balances);
                if code != 0 {
                    return code;
                }
                extra = None
            }
            let code = t.apply(d.accounts, &mut balances);
            if code != 0 {
                return code;
            }
        }
        if let Some(o) = availability {
            let code = funds(d, &balances, o.amount);
            if code != 0 {
                return code;
            }
        }
        extra.map_or(0, |q| q.apply(d.accounts, &mut balances))
    }
    pub fn write(&self, c: &mut Call, d: &Day) -> Check {
        let row = &self.entries[..self.len];
        let mut b = self.start;
        let (mut income, mut expenses) = (0u32, 0u32);
        let mut pending = 0;
        for &t in row {
            if t.at == d.end {
                pending += 1;
                continue;
            }
            require(t.apply(d.accounts, &mut b) == 0, Fault::Funds)?;
            let x = if t.to == d.account {
                &mut income
            } else {
                &mut expenses
            };
            *x = x.checked_add(t.amount).ok_or(Fault::Range)?
        }
        let id = d.account as usize;
        c.emit([
            self.start[id],
            self.accrued,
            income,
            expenses,
            b[id],
            pending,
        ])?;
        for t in row {
            if t.at == d.end {
                c.emit(t.fields())?
            }
        }
        Ok(())
    }
}
fn funds(d: &Day, b: &[u32; 32], amount: u32) -> u32 {
    let cash = b[d.account as usize];
    if amount > cash {
        8
    } else if amount > cash - d.accounts.at(d.account, 3) {
        9
    } else {
        0
    }
}
