//! Funding is the sole transition which creates principal. A fee is
//! recognized once, and payments and forgiveness retire fees first.
use super::{Action, Check, DAY, Draft, EVENTS, Events, Fault, Item, NONE, Terms, require, seal};
fn add(a: u32, b: u32) -> Check<u32> {
    a.checked_add(b).ok_or(Fault::Range)
}
fn change(r: Item, p: Action, at: u32) -> Check {
    require(r.left > 0 && p.revision == r.revision, Fault::Conflict)?;
    let ok = if p.kind == 6 {
        p.value > at.max(r.due) && p.value.is_multiple_of(DAY)
    } else {
        p.value > 0 && p.value <= r.left
    };
    require(ok, Fault::Conflict)
}
impl Draft {
    pub fn decide(&mut self, t: &mut Terms, events: &Events, i: usize, e: Action) -> Check<bool> {
        require(
            e.actor == t.lender.person || e.actor == t.borrower.person,
            Fault::Denied,
        )?;
        match e.kind {
            0 => self.assent(t, events, i, e)?,
            1 => self.fund(t, e)?,
            _ if !self.funded => return Err(Fault::Invalid),
            5 => {
                require(e.actor == t.lender.person, Fault::Denied)?;
                require(self.debt > 0 && e.value <= self.debt, Fault::Invalid)?;
                self.estimate = e.value
            }
            7 => self.amend(t, events, i, e)?,
            _ => return self.item(t, e),
        }
        Ok(false)
    }
    fn assent(&mut self, t: &Terms, events: &Events, i: usize, e: Action) -> Check {
        let (j, expected) = if e.target == NONE {
            require(!self.funded, Fault::Invalid)?;
            (EVENTS, t.seal)
        } else {
            let j = events.proposal(i, e.target).ok_or(Fault::Invalid)?;
            let p = events.get(j);
            let r = t.items[t.find(p.target)?];
            (j, seal::amendment(t.seal, p, r))
        };
        require(e.seal == expected, Fault::Conflict)?;
        let mask = if e.actor == t.lender.person { 1 } else { 2 };
        require(self.approvals[j] & mask == 0, Fault::Invalid)?;
        self.approvals[j] |= mask;
        Ok(())
    }
    fn fund(&mut self, t: &Terms, e: Action) -> Check {
        require(
            e.actor == t.lender.person && self.approvals[EVENTS] == 3,
            Fault::Denied,
        )?;
        require(!self.funded, Fault::Invalid)?;
        // The loan proof counts the term from the day of the disbursement.
        let today = e.at / DAY == t.at / DAY;
        require(t.allowed() && t.stock >= t.quantity && today, Fault::Funds)?;
        self.cash -= t.principal;
        self.borrowed = add(self.borrowed, t.principal)?;
        self.debt = t.principal;
        self.funded = true;
        Ok(())
    }
    fn item(&mut self, t: &mut Terms, e: Action) -> Check<bool> {
        let i = t.find(e.target)?;
        match e.kind {
            2 | 3 => {
                require(e.actor == t.lender.person, Fault::Denied)?;
                self.demand(&mut t.items[i], e)?
            }
            4 => {
                require(e.actor == t.borrower.person, Fault::Denied)?;
                let reserved = t.borrower.cash - t.borrower.free;
                return self.pay(&mut t.items[i], e.value, reserved);
            }
            6 | 8 => change(t.items[i], e, e.at)?,
            _ => return Err(Fault::Invalid),
        }
        Ok(false)
    }
    fn demand(&mut self, r: &mut Item, e: Action) -> Check {
        require(r.left > 0, Fault::Invalid)?;
        if e.kind == 3 {
            return require(e.at >= r.due, Fault::Invalid);
        }
        require(r.charge > 0 && r.charged == 0, Fault::Invalid)?;
        self.debt = add(self.debt, r.charge)?;
        r.charged = r.charge;
        r.fees = r.charge;
        r.left = add(r.left, r.charge)?;
        r.revision += 1;
        Ok(())
    }
    fn retire(&mut self, r: &mut Item, amount: u32) -> Check {
        self.debt = self.debt.checked_sub(amount).ok_or(Fault::Conflict)?;
        r.fees = r.fees.saturating_sub(amount);
        r.left -= amount;
        Ok(())
    }
    fn pay(&mut self, r: &mut Item, amount: u32, reserved: u32) -> Check<bool> {
        require(amount > 0, Fault::Invalid)?;
        if amount > r.left || amount > self.borrowed.saturating_sub(reserved) {
            return Ok(true);
        }
        self.borrowed -= amount;
        self.cash = add(self.cash, amount)?;
        self.retire(r, amount)?;
        r.paid = add(r.paid, amount)?;
        r.revision += 1;
        Ok(false)
    }
    fn amend(&mut self, t: &mut Terms, events: &Events, i: usize, e: Action) -> Check {
        let j = events.proposal(i, e.target).ok_or(Fault::Denied)?;
        require(self.approvals[j] == 3, Fault::Denied)?;
        let p = events.get(j);
        let index = t.find(p.target)?;
        let r = &mut t.items[index];
        change(*r, p, e.at)?;
        if p.kind == 6 {
            r.due = p.value;
            r.missed = false
        } else {
            self.retire(r, p.value)?;
            r.forgiven = add(r.forgiven, p.value)?;
        }
        r.revision += 1;
        Ok(())
    }
}
