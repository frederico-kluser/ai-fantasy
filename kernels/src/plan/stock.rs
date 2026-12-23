//! Reserve the full price and one of each distinct tool. Every transfer
//! follows release of the corresponding coins and has its own receipt.
use super::*;
pub(super) struct Stock {
    pub time: u32,
    next: u32,
    accounts: [[u32; 3]; 16],
    count: usize,
    own: usize,
    tools: [[u32; 2]; 16],
    goods: usize,
    old: List,
    issued: [u32; 32],
    n: usize,
}
impl Stock {
    pub fn read(c: &mut Call, r: &Run) -> Check<Self> {
        let time = c.next()?;
        require(c.next()? == r.who.id, Fault::Conflict)?;
        let next = c.next()?;
        let (a, g, old) = (c.table(3)?, c.table(2)?, c.table(1)?);
        let (count, goods) = (a.n as usize, g.n as usize);
        require(count <= 16 && goods <= 16, Fault::Capacity)?;
        let mut accounts = [[0; 3]; 16];
        let mut tools = [[0; 2]; 16];
        for i in 0..a.n {
            require(!(0..i).any(|j| a.at(i, 0) == a.at(j, 0)), Fault::Conflict)?;
            require(a.at(i, 1) >= a.at(i, 2), Fault::Conflict)?;
            accounts[i as usize] = [a.at(i, 0), a.at(i, 1), a.at(i, 2)]
        }
        let own = accounts[..count]
            .iter()
            .position(|row| row[0] == r.who.account)
            .ok_or(Fault::Conflict)?;
        for i in 0..g.n {
            require(!(0..i).any(|j| g.at(i, 0) == g.at(j, 0)), Fault::Conflict)?;
            require(g.at(i, 0) != r.who.coin, Fault::Conflict)?;
            tools[i as usize] = [g.at(i, 0), g.at(i, 1)]
        }
        Ok(Self {
            time,
            next,
            accounts,
            count,
            own,
            tools,
            goods,
            old,
            issued: [0; 32],
            n: 0,
        })
    }
    pub fn account(&self, id: u32) -> Option<usize> {
        self.accounts[..self.count]
            .iter()
            .position(|row| row[0] == id)
    }
    fn free(&mut self, r: &Run, resource: u32) -> Check<&mut u32> {
        if resource == r.who.coin {
            return Ok(&mut self.accounts[self.own][2]);
        }
        let row = self.tools[..self.goods]
            .iter_mut()
            .find(|v| v[0] == resource)
            .ok_or(Fault::Conflict)?;
        Ok(&mut row[1])
    }
    fn issue(&mut self, id: u32) -> Check {
        require(!self.issued[..self.n].contains(&id), Fault::Conflict)?;
        require(
            !(0..self.old.n).any(|i| self.old.at(i, 0) == id),
            Fault::Conflict,
        )?;
        require(self.n < self.issued.len(), Fault::Capacity)?;
        // Historical ledgers publish receipts by operation, including
        // external releases that arrived after a higher operation.
        let mut j = self.n;
        while j > 0 && self.issued[j - 1] > id {
            self.issued[j] = self.issued[j - 1];
            j -= 1;
        }
        self.issued[j] = id;
        self.n += 1;
        Ok(())
    }
    pub fn reserve(&mut self, r: &mut Run, base: u32) -> Check {
        let mut price = 0u32;
        let mut items = [0; 4];
        let mut n = 1;
        for i in 0..r.steps.n {
            price = price.checked_add(r.steps.at(i, 7)).ok_or(Fault::Range)?;
            let tool = r.steps.at(i, 9);
            if tool == NONE || items[1..n].contains(&tool) {
                continue;
            }
            let mut j = n;
            while j > 1 && items[j - 1] > tool {
                items[j] = items[j - 1];
                j -= 1
            }
            items[j] = tool;
            n += 1;
        }
        items[0] = r.who.coin;
        let first = usize::from(price == 0);
        for &item in &items[first..n] {
            let due = if item == r.who.coin { price } else { 1 };
            if *self.free(r, item)? < due {
                r.abandon(0, 0, NONE);
                return Ok(());
            }
        }
        for &item in &items[first..n] {
            let due = if item == r.who.coin { price } else { 1 };
            let op = base + r.held as u32;
            self.issue(op)?;
            *self.free(r, item)? -= due;
            r.holds[r.held] = [self.next, r.who.account, item, due, op];
            self.next = self.next.checked_add(1).ok_or(Fault::Range)?;
            r.held += 1
        }
        self.time = r.at;
        Ok(())
    }
    fn release(&mut self, r: &mut Run, i: usize, qty: u32, op: u32) -> Check {
        require(qty > 0 && qty <= r.holds[i][3], Fault::Conflict)?;
        self.issue(op)?;
        let free = self.free(r, r.holds[i][2])?;
        *free = free.checked_add(qty).ok_or(Fault::Range)?;
        r.holds[i][3] -= qty;
        Ok(())
    }
    pub fn removed(&mut self, r: &mut Run, op: u32, hold: u32, quantity: u32) -> Check<bool> {
        if op == NONE && hold == NONE && quantity == 0 {
            return Ok(false);
        }
        let i = r.holds[..r.held]
            .iter()
            .position(|h| h[0] == hold)
            .ok_or(Fault::Conflict)?;
        self.release(r, i, quantity, op)?;
        Ok(true)
    }
    fn transfer(&mut self, payee: u32, amount: u32, id: u32) -> Check {
        let other = self.account(payee).ok_or(Fault::Conflict)?;
        require(other != self.own, Fault::Conflict)?;
        self.issue(id)?;
        for k in [1, 2] {
            let src = &mut self.accounts[self.own][k];
            *src = src.checked_sub(amount).ok_or(Fault::Conflict)?;
            let dest = &mut self.accounts[other][k];
            *dest = dest.checked_add(amount).ok_or(Fault::Range)?
        }
        Ok(())
    }
    pub fn settle(&mut self, r: &mut Run, base: u32, due: u32) -> Check<u32> {
        let mut count = 0;
        let mut kept = 0;
        for i in 0..r.held {
            let price = if r.holds[i][2] == r.who.coin { due } else { 0 };
            let qty = if r.status == 0 { price } else { r.holds[i][3] };
            if qty > 0 {
                self.release(r, i, qty, base + count)?;
                count += 1
            }
            if r.holds[i][3] != 0 {
                r.holds[kept] = r.holds[i];
                kept += 1
            }
        }
        r.held = kept;
        self.time = r.at;
        if due == 0 {
            return Ok(NONE);
        }
        let op = base + count;
        self.transfer(r.steps.at(r.n, 8), due, op)?;
        Ok(op)
    }
    pub fn write(&self, c: &mut Call) -> Check {
        c.emit([self.time, self.next, self.count as u32])?;
        for &row in &self.accounts[..self.count] {
            c.emit(row)?
        }
        c.put(self.goods as u32)?;
        for &row in &self.tools[..self.goods] {
            c.emit(row)?
        }
        c.put(self.n as u32)?;
        for &op in &self.issued[..self.n] {
            c.put(op)?
        }
        Ok(())
    }
}
