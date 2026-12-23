//! Shelter outranks collections. A receipt already used for a purchase
//! or a future market payment cannot be assigned again.
use super::*;
const MAX: usize = 32;
struct Wallet {
    household: u32,
    account: u32,
    currency: u32,
    at: u32,
    time: u32,
    members: u32,
    keys: List,
    balances: [[u32; 2]; MAX],
    owner: usize,
    next: u64,
    home: [u32; 7],
    principal: u32,
    payments: [[u32; 5]; MAX],
    count: usize,
}
impl Wallet {
    fn read(c: &mut Call) -> Check<Self> {
        let (household, account, currency) = (c.next()?, c.next()?, c.next()?);
        let (from, at, time, members) = (c.next()?, c.next()?, c.next()?, c.next()?);
        require(from <= at, Fault::Invalid)?;
        require(time <= at, Fault::Denied)?;
        let keys = c.table(4)?;
        require(keys.n <= MAX as u32, Fault::Capacity)?;
        let owner = find(keys, account).ok_or(Fault::Missing)?;
        require(
            members != 0 && keys.at(owner, 1) == household && household != NONE,
            Fault::Missing,
        )?;
        let mut balances = [[0; 2]; MAX];
        for k in 0..keys.n {
            require(
                find(keys, keys.at(k, 0)) == Some(k) && keys.at(k, 2) >= keys.at(k, 3),
                Fault::Denied,
            )?;
            balances[k as usize] = [keys.at(k, 2), keys.at(k, 3)]
        }
        Self::check_members(c.table(2)?, members)?;
        Ok(Self {
            household,
            account,
            currency,
            at,
            time,
            members,
            keys,
            balances,
            owner: owner as usize,
            next: 1,
            home: [NONE, 0, NONE, 0, 0, 0, 0],
            principal: 0,
            payments: [[0; 5]; MAX],
            count: 0,
        })
    }

    fn check_members(auth: List, members: u32) -> Check {
        for k in 0..auth.n {
            let id = auth.at(k, 0);
            require(
                id < 32 && members & (1 << id) != 0 && find(auth, id) == Some(k),
                Fault::Missing,
            )?
        }
        Ok(())
    }
    fn available(&self) -> u32 {
        self.balances[self.owner][1]
    }
    fn move_to(&mut self, id: u32, amount: u32) -> Check {
        let target = find(self.keys, id).ok_or(Fault::Funds)? as usize;
        require(
            target != self.owner && amount <= self.available(),
            Fault::Funds,
        )?;
        for k in 0..2 {
            self.balances[self.owner][k] -= amount;
            self.balances[target][k] = self.balances[target][k]
                .checked_add(amount)
                .ok_or(Fault::Funds)?
        }
        self.time = self.at;
        Ok(())
    }
    fn housing(&mut self, t: List, place: u32, vendor: u32, op: u32) -> Check {
        for i in 0..t.n {
            let other = t.at(i, 0) != place && t.at(i, 1) > 0;
            require(!other || t.at(i, 2) & self.members == 0, Fault::Conflict)?
        }
        if place == NONE {
            return Ok(());
        }
        let k = find(t, place).ok_or(Fault::Conflict)?;
        let v = find(self.keys, vendor).ok_or(Fault::Conflict)?;
        require(self.keys.at(v, 1) != self.household, Fault::Conflict)?;
        let occupants = t.at(k, 2) & self.members;
        self.home = [place, 1, NONE, 0, 0, 0, occupants];
        if occupants == 0 {
            return Ok(());
        }
        let cost = t.at(k, 1);
        let paid = cost.min(self.available());
        if paid > 0 {
            self.move_to(vendor, paid)?
        }
        self.home = [
            place,
            if paid == cost { 2 } else { 3 },
            if paid == 0 { NONE } else { op },
            cost,
            paid,
            cost - paid,
            occupants,
        ];
        Ok(())
    }
    fn pay(&mut self, t: List, debts: List) -> Check {
        require(t.n <= MAX as u32, Fault::Capacity)?;
        let mut used = 0_u32;
        for _ in 0..t.n {
            let j = (0..t.n)
                .filter(|&k| used & (1 << k) == 0)
                .min_by_key(|&k| t.at(k, 0))
                .ok_or(Fault::Funds)?;
            let id = t.at(j, 0);
            require(find(t, id) == Some(j), Fault::Funds)?;
            used |= 1 << j;
            let d = find(debts, id).ok_or(Fault::Funds)?;
            require(
                debts.at(d, 1) == self.account && debts.at(d, 3) == self.currency,
                Fault::Funds,
            )?;
            let amount = debts.at(d, 4);
            let request = t.at(j, 2);
            require(amount > 0 && request > 0, Fault::Funds)?;
            let paid = request.min(self.available()).min(amount);
            if paid > 0 {
                self.move_to(debts.at(d, 2), paid)?
            }
            self.principal += paid;
            self.payments[self.count] = [
                id,
                if paid > 0 { t.at(j, 1) } else { NONE },
                request,
                paid,
                amount - paid,
            ];
            self.count += 1;
        }
        Ok(())
    }
    fn write(&self, c: &mut Call) -> Check {
        c.emit([
            self.time,
            self.next as u32,
            (self.next >> 32) as u32,
            self.available(),
            self.principal,
            self.keys.n,
        ])?;
        for &v in &self.balances[..self.keys.n as usize] {
            c.emit(v)?
        }
        c.emit(self.home)?;
        c.put(self.count as u32)?;
        for &v in &self.payments[..self.count] {
            c.emit(v)?
        }
        let mut bits = self.home[6];
        let n = bits.count_ones();
        c.put(n)?;
        for i in 0..n {
            let cost = self.home[4] / n + u32::from(i < self.home[4] % n);
            c.emit([NONE, self.home[2], 3, bits.trailing_zeros(), 1, 0, cost])?;
            bits &= bits - 1;
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut w = Wallet::read(c)?;
    let prior = c.table(1)?;
    let pending = c.table(2)?;
    let through = c.next()?;
    require(
        through >= w.at && (0..pending.n).all(|i| pending.at(i, 0) > through),
        Fault::Denied,
    )?;
    let extra = c.table(1)?;
    let homes = c.table(3)?;
    let (place, vendor, op) = (c.next()?, c.next()?, c.next()?);
    let (debts, pay) = (c.table(5)?, c.table(3)?);
    let ids = (0..prior.n)
        .map(|i| prior.at(i, 0))
        .chain((0..pending.n).map(|i| pending.at(i, 1)))
        .chain((0..extra.n).map(|i| extra.at(i, 0)))
        .chain((0..pay.n).map(|i| pay.at(i, 1)))
        .chain((place != NONE).then_some(op));
    let mut seen = [0_u32; 96];
    for (i, id) in ids.enumerate() {
        require(i < seen.len(), Fault::Capacity)?;
        require(!seen[..i].contains(&id), Fault::Duplicate)?;
        seen[i] = id;
        w.next = w.next.max(1 + u64::from(id))
    }
    w.housing(homes, place, vendor, op)?;
    w.pay(pay, debts)?;
    w.write(c)
}
