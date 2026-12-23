//! Half-open occupancy, per-line balance changes, and all-or-nothing
//! application of a resident's entire claim.
use super::{Call, Check, Decision, Fault, List, NONE, require};

const HOLD: usize = 26;
type Slot = [u32; 7];
#[derive(Clone, Copy, Default)]
pub(super) struct Book {
    pub cash: [u32; 32],
    pub accounts: u32,
    slots: [Slot; HOLD],
    n: usize,
    pub effect: u32,
    reservation: u32,
}
impl Book {
    pub fn read(c: &mut Call, now: u32) -> Check<(Self, List)> {
        let mut b = Self {
            effect: c.next()?,
            reservation: c.next()?,
            ..Self::default()
        };
        let cash = c.table(1)?;
        let capacities = c.table(1)?;
        require(cash.n <= 32 && capacities.n <= 32, Fault::Capacity)?;
        require(
            (0..capacities.n).all(|i| capacities.at(i, 0) > 0),
            Fault::Range,
        )?;
        b.accounts = cash.n;
        for i in 0..cash.n {
            b.cash[i as usize] = cash.at(i, 0)
        }
        let hold = c.table(7)?;
        require(hold.n <= HOLD as u32, Fault::Capacity)?;
        for i in 0..hold.n {
            b.restore(hold, i, capacities, now)?
        }
        Ok((b, capacities))
    }
    fn restore(&mut self, q: List, i: u32, caps: List, now: u32) -> Check {
        let row = core::array::from_fn(|k| q.at(i, k as u32));
        let [id, resource, _, qty, start, end, _] = row;
        require(resource < caps.n && id < self.reservation, Fault::Missing)?;
        require(qty > 0 && start < end, Fault::Invalid)?;
        require(i == 0 || id > q.at(i - 1, 0), Fault::Conflict)?;
        if end <= now {
            return self.count(1);
        }
        require(
            self.blocker(row, caps.at(resource, 0)).is_none(),
            Fault::Capacity,
        )?;
        self.slots[self.n] = row;
        self.n += 1;
        Ok(())
    }
    pub fn count(&mut self, n: u32) -> Check {
        self.effect = self.effect.checked_add(n).ok_or(Fault::Range)?;
        Ok(())
    }
    pub fn preflight(&self, effects: u32, reservations: u32) -> Check {
        require(self.effect.checked_add(effects).is_some(), Fault::Range)?;
        require(
            self.reservation.checked_add(reservations).is_some(),
            Fault::Range,
        )
    }
    pub fn transfer(&mut self, from: u32, to: u32, amount: u32) -> Check {
        let debit = self.cash[from as usize]
            .checked_sub(amount)
            .ok_or(Fault::Funds)?;
        let credit = self.cash[to as usize]
            .checked_add(amount)
            .ok_or(Fault::Range)?;
        self.cash[from as usize] = debit;
        self.cash[to as usize] = credit;
        self.count(2)
    }
    fn usage(&self, resource: u32, at: u32) -> (u64, u32) {
        let mut used = 0u64;
        let mut last = NONE;
        for &s in &self.slots[..self.n] {
            if s[1] == resource && s[4] <= at && at < s[5] {
                used += s[3] as u64;
                last = s[6];
            }
        }
        (used, last)
    }
    fn blocker(&self, row: Slot, capacity: u32) -> Option<u32> {
        let [_, resource, _, qty, start, end, _] = row;
        let mut first = None;
        let mut blocked = end;
        for i in 0..=self.n {
            let time = if i == self.n { start } else { self.slots[i][4] };
            if time >= start && time < blocked {
                let (used, op) = self.usage(resource, time);
                if used + qty as u64 > capacity as u64 {
                    blocked = time;
                    first = Some(op);
                }
            }
        }
        first
    }
    fn reserve(&mut self, row: Slot, capacity: u32) -> Check<Option<u32>> {
        if let Some(other) = self.blocker(row, capacity) {
            return Ok(Some(other));
        }
        require(self.n < HOLD, Fault::Capacity)?;
        self.slots[self.n] = row;
        self.n += 1;
        self.reservation = self.reservation.checked_add(1).ok_or(Fault::Range)?;
        self.count(1)?;
        Ok(None)
    }
    #[inline(never)]
    pub fn attempt(&mut self, index: u32, lines: List, caps: List, ticket: &mut Decision) -> Check {
        let mut next = *self;
        for j in 0..lines.n {
            let v = |k| lines.at(j, k);
            if v(0) != index {
                continue;
            }
            if v(1) == 0 {
                if let Err(e) = next.transfer(v(2), v(3), v(4)) {
                    ticket.status = if e == Fault::Funds { 7 } else { 11 };
                    return Ok(());
                }
            } else {
                let row = [next.reservation, v(2), v(3), v(4), v(5), v(6), ticket.id];
                if let Some(other) = next.reserve(row, caps.at(v(2), 0))? {
                    ticket.status = 6;
                    ticket.blocker = other;
                    return Ok(());
                }
            }
        }
        ticket.record(0, self.effect, next.effect - self.effect);
        *self = next;
        Ok(())
    }
    pub fn emit(&self, c: &mut Call) -> Check {
        c.emit([self.effect, self.reservation, self.accounts])?;
        for &v in &self.cash[..self.accounts as usize] {
            c.put(v)?
        }
        c.put(self.n as u32)?;
        for &s in &self.slots[..self.n] {
            c.emit(s)?
        }
        Ok(())
    }
}
