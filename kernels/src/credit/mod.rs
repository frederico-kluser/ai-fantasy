//! ECO-06. A quote is sealed before either party can assent. Each
//! installment has its own revision, missed due dates and charge balance.
mod offer;
mod seal;
mod service;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use offer::Terms;
const DAY: u32 = 86400;
const SLOTS: usize = 16;
const EVENTS: usize = 22;

#[derive(Clone, Copy, Default)]
struct Item {
    id: u32,
    due: u32,
    amount: u32,
    charge: u32,
    revision: u32,
    charged: u32,
    fees: u32,
    paid: u32,
    forgiven: u32,
    left: u32,
    missed: bool,
}
impl Item {
    fn emit(self, c: &mut Call) -> Check {
        c.emit([
            self.id,
            self.due,
            self.amount,
            self.charge,
            self.revision,
            self.charged,
            self.fees,
            self.paid,
            self.forgiven,
            self.left,
        ])
    }
}
#[derive(Clone, Copy, Default)]
struct Action {
    id: u32,
    at: u32,
    actor: u32,
    kind: u32,
    target: u32,
    value: u32,
    revision: u32,
    seal: u64,
}
impl Action {
    fn read(v: List, i: u32) -> Self {
        let a = |k| v.at(i, k);
        Self {
            id: a(0),
            at: a(1),
            actor: a(2),
            kind: a(3),
            target: a(4),
            value: a(5),
            revision: a(6),
            seal: a(7) as u64 | ((a(8) as u64) << 32),
        }
    }
}
struct Events {
    rows: List,
    order: [u32; EVENTS],
    len: usize,
}
impl Events {
    fn read(c: &mut Call, t: &Terms) -> Check<Self> {
        let used = c.table(1)?;
        let rows = c.table(9)?;
        let mut events = Self {
            rows,
            order: [0; EVENTS],
            len: 0,
        };
        require(rows.n <= EVENTS as u32, Fault::Capacity)?;
        if t.quantity > 0 {
            require(t.reserve != t.release, Fault::Conflict)?;
            require(
                (0..used.n).all(|i| !t.pledge_id(used.at(i, 0))),
                Fault::Conflict,
            )?
        }
        for i in 0..rows.n {
            let id = rows.at(i, 0);
            require(
                !t.pledge_id(id) && (0..used.n).all(|k| used.at(k, 0) != id),
                Fault::Conflict,
            )?;
            if let Some(j) = (0..i).find(|&k| rows.at(k, 0) == id) {
                require(
                    (0..9).all(|k| rows.at(i, k) == rows.at(j, k)),
                    Fault::Conflict,
                )?;
                continue;
            }
            events.insert(i)
        }
        Ok(events)
    }
    fn insert(&mut self, i: u32) {
        let key = |j| (self.rows.at(j, 1), self.rows.at(j, 0));
        let mut p = self.len;
        while p > 0 && key(self.order[p - 1]) > key(i) {
            self.order[p] = self.order[p - 1];
            p -= 1
        }
        self.order[p] = i;
        self.len += 1
    }
    fn get(&self, index: usize) -> Action {
        Action::read(self.rows, self.order[index])
    }
    fn proposal(&self, index: usize, id: u32) -> Option<usize> {
        (0..index).find(|&k| {
            let j = self.order[k];
            self.rows.at(j, 0) == id && matches!(self.rows.at(j, 3), 6 | 8)
        })
    }
}

#[derive(Default)]
struct Draft {
    funded: bool,
    approvals: [u32; EVENTS + 1],
    cash: u32,
    borrowed: u32,
    debt: u32,
    estimate: u32,
    misses: [[u32; 4]; 32],
    missed: usize,
    journal: [[u32; 8]; EVENTS],
}
impl Draft {
    fn recognize(&mut self, items: &mut [Item], instant: u32) -> Check {
        if self.funded {
            for r in items {
                if r.left > 0 && r.due < instant && !r.missed {
                    require(self.missed < self.misses.len(), Fault::Capacity)?;
                    self.misses[self.missed] = [r.id, r.revision, r.due, r.left];
                    self.missed += 1;
                    r.missed = true
                }
            }
        }
        Ok(())
    }
    fn position(&self, items: &[Item]) -> Check<[u32; 6]> {
        let right = if self.funded {
            items.iter().map(|x| u64::from(x.left)).sum()
        } else {
            0
        };
        require(right == self.debt as u64, Fault::Conflict)?;
        let net = self.cash.checked_add(self.debt).ok_or(Fault::Range)?;
        let borrower =
            i32::try_from(self.borrowed as i64 - self.debt as i64).map_err(|_| Fault::Range)?;
        Ok([
            self.cash,
            self.borrowed,
            self.debt,
            self.debt,
            net,
            borrower as u32,
        ])
    }
    fn status(&self, items: &[Item], at: u32) -> u32 {
        if !self.funded {
            return u32::from(self.approvals[EVENTS] == 3);
        }
        if self.debt == 0 {
            return 4;
        }
        if items.iter().any(|r| r.left > 0 && r.due < at) {
            3
        } else {
            2
        }
    }
    fn write(&self, c: &mut Call, t: &Terms, n: usize) -> Check {
        let items = t.rows();
        let guarantee = if self.debt > 0 && t.quantity > 0 {
            0
        } else {
            NONE
        };
        c.emit([
            t.seal as u32,
            (t.seal >> 32) as u32,
            t.available,
            u32::from(t.allowed()),
            self.status(items, t.until),
            guarantee,
            self.estimate,
        ])?;
        c.emit(self.position(items)?)?;
        t.known.write(c)?;
        if self.funded {
            c.put(items.len() as u32)?;
            for r in items {
                r.emit(c)?
            }
        } else {
            c.put(0)?
        }
        c.put(self.missed as u32)?;
        for &m in &self.misses[..self.missed] {
            c.emit(m)?
        }
        c.put(n as u32)?;
        for &j in &self.journal[..n] {
            c.emit(j)?
        }
        Ok(())
    }
    fn record(&mut self, t: &mut Terms, events: &Events, i: usize) -> Check {
        let e = events.get(i);
        require(e.at >= t.at && e.at <= t.until, Fault::Invalid)?;
        self.recognize(&mut t.items[..t.n], e.at)?;
        let refused = self.decide(t, events, i, e)?;
        if self.estimate != NONE {
            self.estimate = self.estimate.min(self.debt)
        }
        let [a, b, r, d, x, y] = self.position(t.rows())?;
        self.journal[i] = [e.id, u32::from(refused), a, b, r, d, x, y];
        Ok(())
    }
}

pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    require(rule == Rule::Credit, Fault::Unknown)?;
    let mut t = Terms::read(c)?;
    let events = Events::read(c, &t)?;
    let mut d = Draft {
        cash: t.lender.cash,
        borrowed: t.borrower.cash,
        estimate: NONE,
        ..Draft::default()
    };
    for i in 0..events.len {
        d.record(&mut t, &events, i)?
    }
    d.recognize(&mut t.items[..t.n], t.until)?;
    d.write(c, &t, events.len)
}
