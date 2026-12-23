//! Costs retain fractional hours. Time serving multiple goals is
//! deducted once from each goal, and booked only once on the calendar.
use super::*;
#[derive(Default, Clone, Copy)]
struct Account {
    priority: u32,
    past: i64,
    horizon: i64,
    rate: i64,
}
impl Diary {
    fn priority(&self, f: &Frame, i: u32) -> u32 {
        if self.state[i as usize].reason != 0 {
            return 0;
        }
        let l = self.plans;
        let recent = f.recent(l.at(i, 7), l.at(i, 1));
        let soon = l.at(i, 5).saturating_sub(f.now) <= 3600;
        l.at(i, 4)
            + 1500 * u32::from(l.at(i, 3) >= 2)
            + 500 * u32::from(recent)
            + 1000 * u32::from(soon)
    }
    fn account(&self, f: &Frame, i: u32) -> Account {
        let s = self.state[i as usize];
        let rate = i64::from(self.plans.at(i, 6));
        let cutoff = if s.reason == 0 {
            self.plans.at(i, 5)
        } else {
            s.end
        };
        let charge = |t: u32| {
            let end = t.min(cutoff);
            let mut seconds = i64::from(end) - i64::from(self.plans.at(i, 1));
            for b in &self.books[..self.n] {
                if b[5] & (1 << i) != 0 {
                    seconds -= i64::from(end.min(b[3]).saturating_sub(b[2]))
                }
            }
            seconds * rate
        };
        Account {
            priority: self.priority(f, i),
            past: charge(f.now),
            horizon: charge(f.until),
            rate,
        }
    }
    fn agree(&mut self, r: &[u32; 10]) -> Check {
        let key = [r[1], r[2], r[3]];
        require(
            r[1] > 0 && r[2] > 0 && r[2] >> self.opened == 0 && r[3] > 0,
            Fault::Invalid,
        )?;
        require(r[5] == 0 && r[6] == 0, Fault::Invalid)?;
        if let Some(prior) = self.terms[..self.terms_n].iter().find(|t| t[0] == r[1]) {
            return require(*prior == key, Fault::Invalid);
        }
        require(self.terms_n < self.terms.len(), Fault::Capacity)?;
        self.terms[self.terms_n] = key;
        self.terms_n += 1;
        Ok(())
    }
    fn blocked(&self, i: u32, now: u32, duration: u32) -> u32 {
        let s = self.state[i as usize];
        if s.reason != 0 {
            return 1;
        }
        if s.blocker != 0 {
            return 2;
        }
        if self.plans.at(i, 5).saturating_sub(now) < duration {
            return 3;
        }
        0
    }
    fn status(&self, i: u32, active: u32) -> u32 {
        let s = self.state[i as usize];
        match s.reason {
            7 => 3,
            3 => 4,
            5 => 5,
            4 | 6 => 6,
            _ if s.blocker != 0 => 2,
            _ => u32::from(active & (1 << i) != 0),
        }
    }
    fn sorted(&self) -> [u32; GOALS] {
        let mut order = [0; GOALS];
        for i in 0..self.opened {
            let mut j = i as usize;
            while j > 0 && self.plans.at(order[j - 1], 0) > self.plans.at(i, 0) {
                order[j] = order[j - 1];
                j -= 1
            }
            order[j] = i
        }
        order
    }
}
#[derive(Default)]
pub(super) struct Choices {
    accounts: [Account; GOALS],
    rows: [[u32; 10]; 21],
    len: usize,
    floor: i32,
    total: u32,
    active: u32,
}
impl Choices {
    fn add(&mut self, mut r: [u32; 10]) -> Check {
        let mut delay = 0i64;
        for (i, a) in self.accounts.iter().enumerate() {
            let served = r[6] == 0 && r[2] & (1 << i) != 0;
            let credit = if served { i64::from(r[3]) * a.rate } else { 0 };
            delay += (a.horizon - credit) / 3600 - a.past / 3600;
        }
        r[7] = i32::try_from(delay).map_err(|_| Fault::Range)? as u32;
        r[8] = EMPTY;
        if r[6] == 0 {
            let score = i32::try_from(i64::from(r[5]) - delay).map_err(|_| Fault::Range)?;
            require(score != i32::MIN, Fault::Range)?;
            r[8] = score as u32;
            self.floor = self.floor.min(score);
            self.active |= r[2]
        }
        require(self.len < self.rows.len(), Fault::Capacity)?;
        self.rows[self.len] = r;
        self.len += 1;
        Ok(())
    }
    fn task(&self, d: &mut Diary, f: &Frame, r: &mut [u32; 10]) -> Check {
        d.agree(r)?;
        for i in d.sorted().into_iter().take(d.opened as usize) {
            if r[2] & (1 << i) == 0 {
                continue;
            }
            r[5] += self.accounts[i as usize].priority;
            if r[6] == 0 {
                r[6] = d.blocked(i, f.now, r[3])
            }
        }
        Ok(())
    }
    fn offers(&mut self, d: &mut Diary, f: &Frame) -> Check {
        let l = f.options;
        for i in 0..l.n {
            let mut row = [0; 10];
            for (j, x) in row[..7].iter_mut().enumerate() {
                *x = l.at(i, j as u32)
            }
            let key = |k| (l.at(k, 0), l.at(k, 1));
            require(i == 0 || key(i - 1) < key(i), Fault::Invalid)?;
            if row[0] == 0 {
                self.task(d, f, &mut row)?
            } else {
                require(row[0] <= 2 && row[2] == 0, Fault::Invalid)?
            }
            row[6] = f.refusal(d, &row);
            self.add(row)?
        }
        Ok(())
    }
    pub fn price(d: &mut Diary, f: &Frame) -> Check<Self> {
        let mut s = Self::default();
        for i in 0..d.opened {
            s.accounts[i as usize] = d.account(f, i)
        }
        s.offers(d, f)?;
        for (i, level) in f.needs.into_iter().enumerate() {
            if level >= 7500 {
                s.add([4, i as u32 + 1, 0, 0, 0, 10000 + level, 0, 0, 0, 0])?
            }
        }
        s.add([3, 0, 0, 0, 0, 0, 0, 0, 0, 0])?;
        for r in &mut s.rows[..s.len] {
            if r[6] != 0 {
                continue;
            }
            let weight = i64::from(r[8] as i32) - i64::from(s.floor) + 1;
            r[9] = u32::try_from(weight).map_err(|_| Fault::Range)?;
            s.total = s.total.checked_add(r[9]).ok_or(Fault::Range)?
        }
        Ok(s)
    }
    pub fn reserve(&self, d: &mut Diary, f: &Frame) -> Check {
        let o = f.orders;
        if o.n == 0 {
            return Ok(());
        }
        require(o.n == 1, Fault::Conflict)?;
        let chosen = self.rows[..self.len]
            .iter()
            .find(|r| r[0] == o.at(0, 0) && r[1] == o.at(0, 1))
            .ok_or(Fault::Conflict)?;
        let [source, id, mask, duration, money, _, why, ..] = *chosen;
        require(why == 0 && duration > 0, Fault::Conflict)?;
        require(d.n < BOOKS, Fault::Capacity)?;
        d.books[d.n] = [
            source,
            id,
            f.now,
            f.now.checked_add(duration).ok_or(Fault::Range)?,
            money,
            mask,
        ];
        d.n += 1;
        Ok(())
    }
    pub fn write(&self, c: &mut Call, d: &Diary, f: &Frame) -> Check {
        let next = f.review(d);
        let (active, reserved) = self.reservations(d, f);
        let sum = self.accounts.iter().map(|a| a.past / 3600).sum::<i64>();
        let postponed = u32::try_from(sum).map_err(|_| Fault::Range)?;
        c.emit([
            next,
            postponed,
            u32::try_from(reserved).map_err(|_| Fault::Range)?,
            self.total,
            d.opened,
        ])?;
        for i in d.sorted().into_iter().take(d.opened as usize) {
            let a = self.accounts[i as usize];
            let review = if d.state[i as usize].reason == 0 {
                next.min(d.plans.at(i, 5))
            } else {
                NONE
            };
            let cost = u32::try_from(a.past / 3600).map_err(|_| Fault::Range)?;
            c.emit([
                d.plans.at(i, 0),
                a.priority,
                cost,
                (a.past % 3600) as u32,
                d.status(i, active),
                review,
            ])?
        }
        d.display(c)?;
        c.put(self.len as u32)?;
        for &row in &self.rows[..self.len] {
            c.emit(row)?
        }
        Ok(())
    }

    fn reservations(&self, d: &Diary, f: &Frame) -> (u32, u64) {
        let mut active = self.active;
        let mut reserved = 0u64;
        for b in &d.books[..d.n] {
            reserved += u64::from(b[3] - b[2]);
            if b[3] > f.now {
                active |= b[5]
            }
        }
        (active, reserved)
    }
}
