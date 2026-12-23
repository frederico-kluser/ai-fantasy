//! Admission uses the original work commitment. A medical cutoff only
//! releases the remaining place when the interruption becomes visible.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Shift {
    pub work: u32,
    pub contract: u32,
    pub worker: u32,
    unit: u32,
    pub from: u32,
    until: u32,
    present: u32,
    pub end: u32,
    reason: u32,
    place: u32,
    account: u32,
    stop: u32,
    loss: u32,
    reserved: u32,
}
impl Shift {
    pub fn empty() -> Self {
        Self {
            work: 0,
            contract: 0,
            worker: 0,
            unit: 0,
            from: 0,
            until: 0,
            present: 0,
            end: 0,
            reason: 0,
            place: 0,
            account: 0,
            stop: NONE,
            loss: 0,
            reserved: 0,
        }
    }
    pub fn effective(self) -> bool {
        self.end > self.from
    }
    pub fn minutes(self) -> u32 {
        (self.end - self.from) / 60
    }
    pub fn material(&mut self) {
        self.end = self.from;
        self.reason = 7
    }
    pub fn emit(self, c: &mut Call) -> Check {
        c.emit([
            self.work,
            self.contract,
            self.worker,
            self.unit,
            self.from,
            self.until,
            self.present,
            self.end,
            self.end - self.from,
            self.minutes(),
            self.reason,
        ])
    }
    pub fn service(self, c: &mut Call) -> Check {
        let cancelled = self.stop != NONE && self.stop > self.end;
        let (at, loss) = if cancelled {
            (self.end, 0)
        } else {
            (self.stop, self.loss)
        };
        c.emit([
            self.work,
            self.from,
            self.end,
            self.worker,
            self.place,
            self.account,
            at,
            loss,
        ])
    }
    fn terms(&mut self, exit: u32) {
        let stop = self.stop.min(self.until);
        (self.end, self.reason) = if exit <= self.from {
            (self.from, 5)
        } else if self.present == 0 {
            (self.from, 1)
        } else if exit <= stop && exit < self.until {
            (exit, 5)
        } else {
            (stop, if stop < self.until { 6 } else { 0 })
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Space {
    who: u32,
    place: u32,
    from: u32,
    end: u32,
}
impl Space {
    fn overlaps(self, b: Self) -> bool {
        self.from < b.end && b.from < self.end
    }
    fn conflict(self, b: Self) -> bool {
        self.who & b.who != 0 && self.overlaps(b)
    }
}
impl Day {
    fn prior(&self) -> impl Iterator<Item = Space> + '_ {
        let b = self.busy;
        (0..b.n).map(move |k| Space {
            who: 1_u32.checked_shl(b.at(k, 0)).unwrap_or(0),
            place: b.at(k, 1),
            from: b.at(k, 2),
            end: b.at(k, 3),
        })
    }
    fn bookings(&self, now: u32) -> impl Iterator<Item = Space> + '_ {
        self.activity[..self.n]
            .iter()
            .filter(move |s| now == NONE || s.effective())
            .map(move |s| {
                let end = if now == NONE {
                    s.until
                } else if s.end <= now {
                    s.end
                } else {
                    s.reserved
                };
                Space {
                    who: 1 << s.worker,
                    place: s.place,
                    from: s.from,
                    end,
                }
            })
    }
    #[inline(never)]
    fn room(&self, r: Space, now: u32, extra: &[Space]) -> Check<bool> {
        let p = find(self.places, r.place)?;
        if self.places.at(p, 3) & r.who != r.who {
            return Ok(false);
        }
        let slots = || {
            self.prior()
                .chain(self.bookings(now))
                .chain(extra.iter().copied())
        };
        if slots().any(|b| r.conflict(b)) {
            return Ok(false);
        }
        let local = || slots().filter(|b| r.place == b.place && r.overlaps(*b));
        for at in core::iter::once(r.from).chain(local().map(|b| b.from.max(r.from))) {
            let n = local()
                .filter(|b| b.from <= at && at < b.end)
                .map(|b| b.who.count_ones())
                .sum::<u32>();
            if n + r.who.count_ones() > self.places.at(p, 2) {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn eligible(&self, k: u32, now: u32) -> bool {
        let t = self.care;
        if t.at(k, 6) > now || t.at(k, 7) != 1 || t.at(k, 10) != 1 {
            return false;
        }
        let from = t.at(k, 8);
        if from / 86400 != now / 86400 {
            return false;
        }
        let h = self.health;
        !(0..h.n)
            .any(|i| h.at(i, 1) == t.at(k, 3) && h.at(i, 2) <= from.min(now) && from < h.at(i, 3))
    }
    fn appointment(&self, s: Shift) -> Check<u32> {
        let t = self.care;
        let mut reserved = [Space::default(); 20];
        let mut n = 0;
        let mut alarm = NONE;
        for i in ordered(t, 6) {
            if !self.eligible(i, s.from) {
                continue;
            }
            let who = (1 << t.at(i, 3)) | (1 << t.at(i, 4));
            let r = Space {
                who,
                place: t.at(i, 5),
                from: t.at(i, 8),
                end: t.at(i, 9),
            };
            if !self.room(r, s.from, &reserved[..n])? {
                continue;
            }
            reserved[n] = r;
            n += 1;
            if who & (1 << s.worker) != 0 && r.end > s.from {
                alarm = alarm.min(r.from.max(s.from))
            }
        }
        Ok(alarm)
    }
    fn restrict(&self, s: &mut Shift) -> Check {
        let care = self.appointment(*s)?;
        let w = find(self.workers, s.worker)?;
        let h = self.health;
        let mut blocked = NONE;
        for i in 0..h.n {
            if h.at(i, 1) == s.worker && h.at(i, 3) > s.from {
                blocked = blocked.min(h.at(i, 2).max(s.from))
            }
        }
        let mut urgent = NONE;
        let mut unavailable = self.workers.at(w, 3) == 0;
        for (j, rate) in [300_u32, 250, 360, 125].into_iter().enumerate() {
            let deficit = 7500_u32.saturating_sub(self.workers.at(w, 4 + j as u32));
            let at = self.start.saturating_add((deficit * 3600).div_ceil(rate));
            unavailable |= j == 0 && at <= s.from;
            urgent = urgent.min(at.max(s.from))
        }
        if unavailable {
            blocked = s.from
        }
        let hit = blocked.min(care).min(urgent);
        if hit >= s.end {
            return Ok(());
        }
        s.reserved = s.until.min(care);
        s.end = hit;
        s.reason = if care == s.from {
            4
        } else if blocked == hit {
            2
        } else if care == hit {
            4
        } else {
            3
        };
        Ok(())
    }
    fn shift(&self, i: u32) -> Check<Shift> {
        let t = self.shifts;
        let (work, contract, from, until) = (t.at(i, 0), t.at(i, 1), t.at(i, 2), t.at(i, 3));
        let k = find(self.orders, work).map_err(|_| Fault::Time)?;
        let c = self.contract(contract)?.0;
        require(
            from >= self.start && from >= c[1] && until <= self.end && from < until,
            Fault::Time,
        )?;
        let p = self.units.at(find(self.units, c[4])?, 2);
        let r = Space {
            who: 1 << c[3],
            place: p,
            from,
            end: until,
        };
        require(self.room(r, NONE, &[])?, Fault::Time)?;
        let (stop, loss) = (self.orders.at(k, 2), self.orders.at(k, 3));
        require(stop == NONE || stop > from && stop <= until, Fault::Time)?;
        require(loss <= self.orders.at(k, 1) && t.at(i, 4) <= 1, Fault::Time)?;
        let mut s = Shift {
            work,
            contract,
            from,
            until,
            worker: c[3],
            unit: c[4],
            place: p,
            account: c[7],
            present: t.at(i, 4),
            stop,
            loss,
            reserved: until,
            ..Shift::empty()
        };
        s.terms(c[11]);
        if s.effective() {
            self.restrict(&mut s)?
        }
        Ok(s)
    }
    pub(super) fn hours(&mut self) -> Check {
        require(self.shifts.n == self.orders.n, Fault::Time)?;
        for i in ordered(self.shifts, 2) {
            self.activity[self.n] = self.shift(i)?;
            self.n += 1
        }
        Ok(())
    }
}
