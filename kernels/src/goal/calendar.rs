//! Calendar projections come from the same resident and time. An
//! interval may start at the end of another interval without a conflict.
use super::*;
pub(super) struct Frame {
    pub now: u32,
    pub until: u32,
    wake: u32,
    budget_at: u32,
    cash: u32,
    credit: u32,
    free: u32,
    pub needs: [u32; 4],
    slots: List,
    pub options: List,
    pub orders: List,
}
impl Frame {
    pub fn read(c: &mut Call) -> Check<Self> {
        let now = c.next()?;
        let until = c.next()?;
        let wake = c.next()?;
        let budget_at = c.next()?;
        require(
            now < until && budget_at <= now && wake >= now,
            Fault::Denied,
        )?;
        let (cash, credit, free) = (c.next()?, c.next()?, c.next()?);
        let mut needs = [0; 4];
        for n in &mut needs {
            *n = c.range(0, 10000)?
        }
        let slots = c.table(4)?;
        for i in 0..slots.n {
            let (kind, a, b) = (slots.at(i, 0), slots.at(i, 1), slots.at(i, 2));
            require(kind <= 3 && a < b, Fault::Denied)?;
            require(kind != 3 || b <= now, Fault::Denied)?;
            require(kind != 2 || a <= now && b > now, Fault::Denied)?
        }
        Ok(Self {
            now,
            until,
            wake,
            budget_at,
            cash,
            credit,
            free,
            needs,
            slots,
            options: c.table(7)?,
            orders: c.table(2)?,
        })
    }
    fn conflict(&self, a: u32, b: u32) -> u32 {
        let l = self.slots;
        let mut reason = 0;
        for i in 0..l.n {
            if a < l.at(i, 2) && l.at(i, 1) < b {
                if l.at(i, 0) < 2 {
                    return 6;
                }
                reason = 7;
            }
        }
        reason
    }
    pub fn recent(&self, topic: u32, at: u32) -> bool {
        let l = self.slots;
        topic != 0 && (0..l.n).any(|i| l.at(i, 0) == 3 && l.at(i, 2) >= at && l.at(i, 3) == topic)
    }
    pub fn reconcile(&self, d: &Diary) -> Check {
        for b in &d.books[..d.n] {
            require(self.conflict(b[2], b[3]) == 0, Fault::Conflict)?
        }
        Ok(())
    }
    pub fn review(&self, d: &Diary) -> u32 {
        let mut next = self.wake.min(self.until);
        let l = self.slots;
        for i in 0..l.n {
            let end = l.at(i, 2);
            if matches!(l.at(i, 0), 1 | 2) && end > self.now {
                next = next.min(end)
            }
        }
        for b in &d.books[..d.n] {
            if b[3] > self.now {
                next = next.min(b[3])
            }
        }
        for i in 0..d.opened {
            if d.state[i as usize].reason == 0 {
                next = next.min(d.plans.at(i, 5))
            }
        }
        next
    }
    fn resources(&self, books: &[[u32; 6]], row: &[u32; 10], end: u32) -> u32 {
        let credit = if row[0] == 1 && self.budget_at == self.now {
            self.credit
        } else {
            0
        };
        let spent = books
            .iter()
            .filter(|r| r[2] >= self.budget_at)
            .fold(0u32, |n, b| n.saturating_add(b[4]));
        let cash = self.cash.saturating_sub(spent).min(self.free);
        if row[4] > cash.saturating_add(credit) {
            return 8;
        }
        if end > self.until.min(self.wake) {
            return 9;
        }
        0
    }
    pub fn refusal(&self, d: &Diary, row: &[u32; 10]) -> u32 {
        if row[6] != 0 {
            return row[6];
        }
        let books = &d.books[..d.n];
        if books.iter().any(|b| b[0] == row[0] && b[1] == row[1]) {
            return 4;
        }
        if self.needs.iter().any(|&x| x >= 7500) {
            return 5;
        }
        let Some(end) = self.now.checked_add(row[3]) else {
            return 9;
        };
        if books.iter().any(|r| r[2] < end && self.now < r[3]) {
            return 6;
        }
        let reason = self.conflict(self.now, end);
        if reason != 0 {
            return reason;
        }
        self.resources(books, row, end)
    }
}
