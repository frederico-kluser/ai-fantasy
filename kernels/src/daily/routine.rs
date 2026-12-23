//! LAR-06. Only known offers enter a window. Every alternative previews
//! the same opening journal. Commit just the winning stay and its terms.
use super::{Call, Check, Fault, List, NONE, require, schedule::Schedule, wages::Book};
pub(super) const DAY: u32 = 86400;
pub(super) const MAX: usize = 18;

pub(super) struct Day {
    pub id: u32,
    pub account: u32,
    pub start: u32,
    pub end: u32,
    pub opened: u32,
    pub accounts: List,
    pub places: List,
    pub spans: List,
    pub used: List,
    fatigue: u32,
    hunger: u32,
    pub cooldown: u32,
}
impl Day {
    pub fn read(c: &mut Call) -> Check<Self> {
        let start = c.range(0, NONE / DAY - 1)? * DAY;
        let end = start + DAY;
        let id = c.range(0, 31)?;
        let account = c.next()?;
        let home = c.next()?;
        let fatigue = c.range(0, 10000)?;
        let hunger = c.range(0, 10000)?;
        let cooldown = c.next()?;
        let opened = c.next()?;
        require(opened < end, Fault::Invalid)?;
        let accounts = c.table(4)?;
        require(accounts.n <= 32 && account < accounts.n, Fault::Denied)?;
        let owner = accounts.at(account, 1);
        let allowed = match accounts.at(account, 0) {
            0 => owner == id,
            1 => home != NONE && owner == home,
            _ => false,
        };
        require(allowed, Fault::Denied)?;
        Ok(Self {
            id,
            account,
            start,
            end,
            opened,
            accounts,
            fatigue,
            hunger,
            cooldown,
            places: c.table(3)?,
            spans: c.table(6)?,
            used: c.table(1)?,
        })
    }
    fn need(&self, kind: u32) -> i32 {
        match kind {
            0 => -(self.fatigue as i32),
            1 => self.fatigue as i32,
            2 => self.hunger as i32,
            _ => 0,
        }
    }
}
#[derive(Default, Clone, Copy)]
pub(super) struct Offer {
    pub id: u32,
    pub activity: u32,
    pub p: u32,
    pub from: u32,
    pub to: u32,
    pub preference: u32,
    pub op: u32,
    pub other: u32,
    pub amount: u32,
    pub pay: u32,
    pub friend: u32,
    pub accepted: u32,
    pub meeting: u32,
}
impl Offer {
    fn read(l: List, i: u32) -> Self {
        let v = |k| l.at(i, k);
        Self {
            id: v(0),
            activity: v(1),
            p: v(2),
            from: v(3),
            to: v(4),
            preference: v(5),
            op: v(6),
            other: v(7),
            amount: v(8),
            pay: v(9),
            friend: v(10),
            accepted: v(11),
            meeting: v(12),
        }
    }
    pub fn known(self, d: &Day) -> Check<bool> {
        require(
            self.id < NONE - 1 && self.activity <= 3 && self.preference <= 10000,
            Fault::Invalid,
        )?;
        require(
            self.from >= d.start && self.from < self.to && self.to <= self.pay && self.pay <= d.end,
            Fault::Invalid,
        )?;
        require((self.op == NONE) == (self.amount == 0), Fault::Invalid)?;
        let valid = match self.activity {
            0 => self.amount > 0,
            1 => self.amount == 0 && self.pay == self.to,
            _ => self.pay == self.to,
        };
        require(valid && self.amount <= i32::MAX as u32, Fault::Invalid)?;
        if self.friend != NONE {
            require(
                self.activity == 3 && self.friend < 32 && self.accepted <= 1,
                Fault::Invalid,
            )?;
            require(
                self.meeting != NONE && self.meeting != self.id,
                Fault::Duplicate,
            )?
        }
        Ok(self.p < d.places.n && d.places.at(self.p, 2) & (1 << self.activity) != 0)
    }
    pub fn overlaps(self, b: Offer) -> bool {
        self.id == b.id
            || self.id == b.meeting
            || self.meeting == b.id
            || (self.meeting != NONE && self.meeting == b.meeting)
            || (self.op != NONE && self.op == b.op)
    }
    fn value(self, d: &Day, s: &Schedule) -> [u32; 5] {
        let cash = if self.activity == 0 {
            self.amount as i32
        } else {
            -(self.amount as i32)
        };
        let score =
            s.preference(d, self) as i32 + d.need(self.activity) + cash.clamp(-10000, 10000);
        let pay = if self.amount == 0 { NONE } else { self.pay };
        [self.id, score as u32, cash as u32, self.to - self.from, pay]
    }
}

const WAIT: [u32; 5] = [NONE, 0, 0, 0, NONE];
const EMPTY: [u32; 5] = [NONE - 1, 0, 0, 0, NONE];
#[derive(Clone, Copy, Default)]
struct Decision {
    chosen: [u32; 5],
    next: [u32; 5],
    from: u32,
    stop: usize,
}
impl Decision {
    fn better(a: [u32; 5], b: [u32; 5]) -> bool {
        let key = |r: [u32; 5]| (r[1] as i32, core::cmp::Reverse(r[0].wrapping_add(1)));
        b[0] == NONE - 1 || key(a) > key(b)
    }
    fn consider(&mut self, v: [u32; 5]) -> bool {
        if Self::better(v, self.chosen) {
            self.next = self.chosen;
            self.chosen = v;
            true
        } else {
            if Self::better(v, self.next) {
                self.next = v
            }
            false
        }
    }
}
#[derive(Default)]
struct Diary {
    offers: [Offer; MAX],
    n: usize,
    decisions: [Decision; MAX],
    windows: usize,
    refused: [[u32; 2]; MAX],
    errors: usize,
}
impl Diary {
    fn load(&mut self, rows: List, d: &Day, b: &Book) -> Check {
        for i in 0..rows.n {
            let o = Offer::read(rows, i);
            if !o.known(d)? {
                continue;
            }
            b.check(d, o)?;
            require(
                !self.offers[..self.n].iter().any(|p| o.overlaps(*p)),
                Fault::Duplicate,
            )?;
            let mut j = self.n;
            require(j < MAX, Fault::Capacity)?;
            while j > 0 {
                let prev = self.offers[j - 1];
                if (prev.from, prev.id) < (o.from, o.id) {
                    break;
                }
                self.offers[j] = prev;
                j -= 1
            }
            self.offers[j] = o;
            self.n += 1
        }
        Ok(())
    }
    fn choose(&mut self, d: &Day, s: &mut Schedule, b: &mut Book, start: usize) -> Check<usize> {
        let from = self.offers[start].from;
        let mut decision = Decision {
            from,
            chosen: WAIT,
            next: EMPTY,
            stop: self.errors,
        };
        let mut selected = None;
        let mut i = start;
        while i < self.n && self.offers[i].from == from {
            let o = self.offers[i];
            let mut reason = s.refuse(d, o);
            if reason == 0 && o.amount != 0 {
                reason = b.preview(d, Some(o))
            }
            if reason != 0 {
                self.refused[self.errors] = [o.id, reason];
                self.errors += 1
            } else if decision.consider(o.value(d, s)) {
                selected = Some(o)
            }
            i += 1
        }
        if let Some(winner) = selected {
            s.accept(winner)?;
            b.post(d, winner)?
        }
        decision.stop = self.errors;
        self.decisions[self.windows] = decision;
        self.windows += 1;
        Ok(i)
    }
    fn write(&self, c: &mut Call) -> Check {
        c.put(self.windows as u32)?;
        let mut begin = 0;
        for v in &self.decisions[..self.windows] {
            c.put(v.from)?;
            c.emit(v.chosen)?;
            c.emit(v.next)?;
            c.put((v.stop - begin) as u32)?;
            for &x in &self.refused[begin..v.stop] {
                c.emit(x)?
            }
            begin = v.stop
        }
        Ok(())
    }
}
#[inline(never)]
pub(super) fn day(c: &mut Call) -> Check {
    let d = Day::read(c)?;
    let mut s = Schedule::default();
    s.open(&d)?;
    let mut b = Book::default();
    b.open(&d, c)?;
    let mut journal = Diary::default();
    journal.load(c.table(13)?, &d, &b)?;
    let mut start = 0;
    while start < journal.n {
        start = journal.choose(&d, &mut s, &mut b, start)?
    }
    s.close()?;
    c.emit(s.seconds)?;
    b.write(c, &d)?;
    journal.write(c)
}
