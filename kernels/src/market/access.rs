//! Keep order priority separate from authority to represent a household.
use super::*;
pub(super) fn order(t: List) -> Check<[u32; CAP]> {
    let mut ids = [0; CAP];
    for i in 0..t.n {
        let id = t.at(i, 0);
        require(t.at(i, 1) < 2 && t.at(i, 6) < t.at(i, 7), Fault::Invalid)?;
        require((1..=14).contains(&t.at(i, 4)), Fault::Invalid)?;
        require(
            t.at(i, 5) == NONE || (1..=14).contains(&t.at(i, 5)),
            Fault::Invalid,
        )?;
        require(find(t, id) == Some(i), Fault::Invalid)?;
        let mut k = i as usize;
        while k > 0 && t.at(ids[k - 1], 0) > id {
            ids[k] = ids[k - 1];
            k -= 1
        }
        ids[k] = i
    }
    Ok(ids)
}
impl Auction {
    fn fresh(&self, i: u32) -> bool {
        let t = self.lots;
        let Some(k) = find(t, self.get(i, 8)) else {
            return false;
        };
        let end = t.at(k, 4);
        if t.at(k, 1) != self.get(i, 3) || t.at(k, 2) != self.terms.place {
            return false;
        }
        if t.at(k, 3) != self.terms.kg || t.at(k, 7) != 1 {
            return false;
        }
        t.at(k, 5) == 10000 && t.at(k, 6) == 10000 && (end == NONE || self.terms.at < end)
    }
    fn inspect(&self, i: u32) -> u32 {
        let person = self.get(i, 2);
        if !(self.terms.open..self.terms.at).contains(&self.get(i, 6)) {
            return 3;
        }
        if !visible(self.terms.visible, person) {
            return 2;
        }
        let a = self.accounts;
        let Some(k) = find(a, self.get(i, 3)) else {
            return 0;
        };
        let right = if a.at(k, 1) == 1 {
            a.at(k, 2) == person
        } else {
            visible(a.at(k, 3), person)
        };
        if !right {
            return 1;
        }
        if self.get(i, 1) == 1 && !self.fresh(i) {
            return 7;
        }
        NONE
    }
    fn collides(&self, i: u32, j: u32) -> Check<bool> {
        if self.get(i, 2) == self.get(j, 2) {
            return Ok(true);
        }
        let owner = |k| (self.accounts.at(k, 1), self.accounts.at(k, 2));
        Ok(owner(self.account(i)? as u32) == owner(self.account(j)? as u32))
    }
    pub(super) fn filter(&mut self) -> Check {
        let mut repeated = 0_u32;
        for i in 0..self.orders.n {
            self.reason[i as usize] = self.inspect(i);
            if self.reason[i as usize] != NONE {
                continue;
            }
            for j in 0..i {
                if self.reason[j as usize] == NONE && self.collides(i, j)? {
                    repeated |= (1 << i) | (1 << j)
                }
            }
        }
        for i in 0..self.orders.n {
            if repeated & (1 << i) != 0 {
                self.reason[i as usize] = 4
            }
        }
        Ok(())
    }
    pub(super) fn reconcile(&mut self, first: bool) -> Check {
        let a = self.accounts;
        let t = self.lots;
        let mut physical = [0_u32; ACCOUNTS];
        for k in 0..t.n {
            require(k == 0 || t.at(k - 1, 0) < t.at(k, 0), Fault::Denied)?;
            require(t.at(k, 3) > 0 && t.at(k, 3) == t.at(k, 10), Fault::Denied)?;
            if first {
                let i = find(a, t.at(k, 1)).ok_or(Fault::Denied)?;
                require(
                    a.at(i, 1) == t.at(k, 8) && a.at(i, 2) == t.at(k, 9),
                    Fault::Denied,
                )?;
                self.owner[k as usize] = i
            }
            let row = &mut physical[self.owner[k as usize] as usize];
            *row = row.checked_add(t.at(k, 3)).ok_or(Fault::Denied)?
        }
        for k in 0..a.n {
            let i = k as usize;
            if first {
                require(
                    find(a, a.at(k, 0)) == Some(k) && a.at(k, 1) < 2,
                    Fault::Denied,
                )?;
                self.money[i] = [a.at(k, 4), a.at(k, 5), a.at(k, 6), a.at(k, 7)]
            }
            let [cash, free, total, available] = self.money[i];
            require(
                free <= cash && available <= total && total == physical[i],
                Fault::Denied,
            )?
        }
        Ok(())
    }
}
