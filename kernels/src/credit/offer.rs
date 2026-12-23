//! Validate local access, evidence and exposure before evaluating the
//! lender's ceiling. Private reserves of the other party are never inputs
//! to the limit.
use super::{Call, Check, DAY, Fault, Item, List, NONE, SLOTS, require, seal};

#[derive(Clone, Copy, Default)]
pub(super) struct Party {
    pub person: u32,
    pub account: u32,
    holder: (u32, u32),
    pub cash: u32,
    pub free: u32,
}
impl Party {
    fn read(c: &mut Call) -> Check<Self> {
        let person = c.next()?;
        let account = c.next()?;
        let holder = (c.range(0, 1)?, c.next()?);
        let member = c.range(0, 1)?;
        let mandate = c.range(0, 1)?;
        let present = c.range(0, 1)?;
        let cash = c.next()?;
        let reserved = c.range(0, cash)?;
        let authority = if holder.0 == 0 {
            person == holder.1
        } else {
            member == 1 && mandate == 1
        };
        require(present == 1 && authority, Fault::Denied)?;
        Ok(Self {
            person,
            account,
            holder,
            cash,
            free: cash - reserved,
        })
    }
}
#[derive(Default)]
pub(super) struct Knowledge {
    entries: [[u32; 3]; 30],
    n: usize,
}
impl Knowledge {
    fn classify(q: List, i: u32) -> Option<u32> {
        let (code, kind, direct) = (q.at(i, 4), q.at(i, 5), q.at(i, 6) == 1);
        match code {
            5 => Some(5),
            1 if !direct || kind == 2 => Some(5),
            1 if kind == 0 => Some(1),
            2..=4 if direct && kind == 1 => Some(code),
            _ => None,
        }
    }
    fn gather(&mut self, q: List, at: u32, creditor: u32, debtor: u32) -> Check<i64> {
        let mut sum = 0;
        for i in 0..q.n {
            let (cause, seen) = (q.at(i, 0), q.at(i, 1));
            if seen > at || q.at(i, 2) != creditor || q.at(i, 3) != debtor {
                continue;
            }
            if cause == 0 || q.at(i, 7) != 806 {
                continue;
            }
            let Some(code) = Self::classify(q, i) else {
                continue;
            };
            if let Some(entry) = self.entries[..self.n].iter_mut().find(|r| r[0] == cause) {
                require(entry[2] == code, Fault::Conflict)?;
                entry[1] = entry[1].min(seen);
            } else {
                require(self.n < self.entries.len(), Fault::Capacity)?;
                self.entries[self.n] = [cause, seen, code];
                self.n += 1;
                sum += [0, 5, -5, -5, -3, 2][code as usize];
            }
        }
        for i in 1..self.n {
            let key = |r: [u32; 3]| (r[1], r[0]);
            let mut j = i;
            while j > 0 && key(self.entries[j - 1]) > key(self.entries[j]) {
                self.entries.swap(j - 1, j);
                j -= 1
            }
        }
        Ok(sum)
    }
    pub fn write(&self, c: &mut Call) -> Check {
        c.put(self.n as u32)?;
        for &r in &self.entries[..self.n] {
            c.emit(r)?
        }
        Ok(())
    }
}
#[derive(Default)]
pub(super) struct Terms {
    pub at: u32,
    pub until: u32,
    pub fact: u32,
    pub meeting: u32,
    pub currency: u32,
    pub principal: u32,
    pub due: u32,
    pub lender: Party,
    pub borrower: Party,
    pub resource: u32,
    pub quantity: u32,
    pub reserve: u32,
    pub release: u32,
    pub stock: u32,
    pub items: [Item; SLOTS],
    pub n: usize,
    pub known: Knowledge,
    pub seal: u64,
    pub available: u32,
}
impl Terms {
    pub fn read(c: &mut Call) -> Check<Self> {
        let mut t = Self {
            at: c.next()?,
            until: c.next()?,
            fact: c.next()?,
            meeting: c.next()?,
            currency: c.next()?,
            principal: c.range(1, NONE)?,
            ..Self::default()
        };
        require(t.until >= t.at, Fault::Invalid)?;
        let days = c.range(1, NONE)?;
        t.due = (t.at / DAY)
            .checked_add(days)
            .and_then(|n| n.checked_mul(DAY))
            .ok_or(Fault::Range)?;
        t.parties(c)?;
        let policy = c.range(0, 2)?;
        let limit = i64::from(c.next()?);
        let exposure = i64::from(c.next()?);
        let cost = i64::from(c.next()?) + i64::from(c.next()?);
        t.guarantee(c)?;
        t.schedule(c.table(4)?)?;
        let impact = t
            .known
            .gather(c.table(8)?, t.at, t.lender.person, t.borrower.person)?;
        let free = i64::from(t.lender.free);
        let adjusted = match policy {
            0 => free,
            1 => limit - exposure,
            _ => limit + impact - cost - exposure,
        };
        t.available = adjusted.clamp(0, free) as u32;
        t.seal = seal::contract(&t);
        Ok(t)
    }
    fn parties(&mut self, c: &mut Call) -> Check {
        let (speaker, hearer, act, direct) = (c.next()?, c.next()?, c.next()?, c.range(0, 1)?);
        self.lender = Party::read(c)?;
        self.borrower = Party::read(c)?;
        let (a, b) = (self.lender, self.borrower);
        require(
            a.person != b.person && a.holder != b.holder && a.account != b.account,
            Fault::Denied,
        )?;
        let expected = match act {
            0 => (b.person, a.person),
            1 => (a.person, b.person),
            _ => return Err(Fault::Denied),
        };
        require(direct == 1 && (speaker, hearer) == expected, Fault::Denied)
    }
    fn guarantee(&mut self, c: &mut Call) -> Check {
        self.resource = c.next()?;
        self.quantity = c.next()?;
        self.reserve = c.next()?;
        self.release = c.next()?;
        self.stock = c.next()?;
        if self.resource == NONE {
            return require(self.quantity == 0, Fault::Invalid);
        }
        require(
            self.resource != self.currency && self.quantity > 0,
            Fault::Denied,
        )
    }
    pub fn allowed(&self) -> bool {
        self.principal <= self.available
    }
    pub fn pledge_id(&self, id: u32) -> bool {
        self.quantity > 0 && (id == self.reserve || id == self.release)
    }
    pub fn rows(&self) -> &[Item] {
        &self.items[..self.n]
    }
    pub fn find(&self, id: u32) -> Check<usize> {
        self.rows()
            .iter()
            .position(|r| r.id == id)
            .ok_or(Fault::Invalid)
    }
    fn schedule(&mut self, items: List) -> Check {
        require(items.n > 0, Fault::Invalid)?;
        require(items.n <= SLOTS as u32, Fault::Capacity)?;
        self.n = items.n as usize;
        for i in 0..items.n {
            let (id, due, amount, charge) = (
                items.at(i, 0),
                items.at(i, 1),
                items.at(i, 2),
                items.at(i, 3),
            );
            require(id > 0 && amount > 0, Fault::Invalid)?;
            let mut j = i as usize;
            while j > 0 && self.items[j - 1].id > id {
                self.items[j] = self.items[j - 1];
                j -= 1
            }
            require(j == 0 || self.items[j - 1].id != id, Fault::Denied)?;
            self.items[j] = Item {
                id,
                due,
                amount,
                charge,
                revision: 1,
                left: amount,
                ..Item::default()
            };
        }
        let mut last = self.at;
        let mut sum = 0u64;
        for r in self.rows() {
            require(r.due > last && r.due % DAY == 0, Fault::Denied)?;
            last = r.due;
            sum += u64::from(r.amount)
        }
        require(
            last == self.due && sum == u64::from(self.principal),
            Fault::Denied,
        )
    }
}
