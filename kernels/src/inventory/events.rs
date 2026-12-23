//! Settlement consumes a single authorization. A split or a debit
//! after issue changes the lot version even if the amount is restored.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Event {
    rows: List,
    pub id: u32,
}
impl Event {
    pub fn at(self) -> u32 {
        self.rows.at(self.id, 0)
    }
    pub fn fact(self) -> u32 {
        self.rows.at(self.id, 1)
    }
    pub fn kind(self) -> u32 {
        self.rows.at(self.id, 2)
    }
    pub fn v(self, k: u32) -> u32 {
        self.rows.at(self.id, 3 + k)
    }
    fn valid(self) -> Check {
        let n = match self.kind() {
            0 | 2 => {
                require(
                    self.v(if self.kind() == 0 { 2 } else { 1 }) > 0,
                    Fault::Invalid,
                )?;
                3
            }
            1 => 2,
            3 | 6 => 4,
            4 => {
                require(
                    (1..=10000).contains(&self.v(3)) && self.v(4) <= 1,
                    Fault::Invalid,
                )?;
                5
            }
            5 => 1,
            7 => {
                require(self.v(3) <= 10000, Fault::Invalid)?;
                6
            }
            _ => return Err(Fault::Invalid),
        };
        require((n..6).all(|i| self.v(i) == 0), Fault::Invalid)
    }
}
impl Book {
    pub(super) fn event(&self, id: u32) -> Event {
        Event {
            rows: self.events,
            id,
        }
    }
    pub(super) fn sort(&mut self) -> Check {
        require(self.events.n <= EVENTS as u32, Fault::Capacity)?;
        for id in 0..self.events.n {
            let e = self.event(id);
            e.valid()?;
            if e.at() > self.cut {
                continue;
            }
            let mut i = self.count;
            while i > 0 {
                let prev = self.event(self.order[i - 1]);
                if (prev.at(), prev.fact()) <= (e.at(), e.fact()) {
                    break;
                }
                self.order[i] = prev.id;
                i -= 1
            }
            self.order[i] = id;
            self.count += 1;
        }
        Ok(())
    }
    fn permit(&mut self, e: Event) -> Check {
        if e.kind() == 3 {
            let lot = &self.lots[self.find_lot(e.v(0))?];
            index(self.owners, e.v(2))?;
            require(lot.account == e.v(1) && e.v(1) != e.v(2), Fault::Denied)?;
            self.versions[e.id as usize] = lot.version;
        } else {
            self.authorize(e)?
        }
        self.grants |= 1 << e.id;
        Ok(())
    }
    fn settle(&mut self, e: Event) -> Check {
        let id = (0..self.events.n)
            .find(|&j| self.grants & (1 << j) != 0 && self.event(j).fact() == e.v(0))
            .ok_or(Fault::Denied)?;
        self.grants &= !(1 << id);
        let grant = self.event(id);
        if grant.kind() == 4 {
            return self.assign(grant);
        }
        self.deliver(grant, e.at())
    }
    pub(super) fn apply(&mut self, e: Event) -> Check {
        match e.kind() {
            0 => self.split(e),
            1 => self.merge(e),
            2 => self.debit(e),
            3 | 4 => self.permit(e),
            5 => self.settle(e),
            6 => self.lend(e),
            7 => self.repair(e),
            _ => Err(Fault::Invalid),
        }
    }
    pub(super) fn post(&mut self, id: u32, at: u32) -> Check {
        require(
            !(0..self.prior.n).any(|i| self.prior.at(i, 0) == id),
            Fault::Funds,
        )?;
        let mut pos = self.posted;
        while pos > 0 && self.receipts[pos - 1] > id {
            self.receipts[pos] = self.receipts[pos - 1];
            pos -= 1
        }
        require(pos == 0 || self.receipts[pos - 1] != id, Fault::Funds)?;
        self.receipts[pos] = id;
        self.posted += 1;
        self.clock = at;
        Ok(())
    }
}
