//! PSI-08. Each decision consumes a full free minute, never more than
//! two starts on one day. A cut within it charges elapsed time only.
use super::{
    reviews::Reviews,
    topic::{Address, Track},
    *,
};
use crate::draws::Key;
struct Opening {
    who: Address,
    changes: List,
    reviews: Reviews,
    busy: List,
    spans: List,
    level: u32,
    goal: u32,
}
struct Clock {
    now: u32,
    age: u32,
    pressure: u32,
    spent: u32,
    unread: u64,
    tracks: [Track; 8],
    n: usize,
    events: [[u32; 13]; 15],
    count: usize,
    active: Option<[u32; 13]>,
}
fn change(l: List, i: u32) -> (u32, u32, u32) {
    (l.at(i, 0), l.at(i, 1), l.at(i, 2))
}
impl Clock {
    fn load(&mut self, o: &Opening, l: List, style: u32) -> Check {
        require((1..=8).contains(&l.n), Fault::Capacity)?;
        for i in 0..l.n {
            let mut r = Track::open(l, i, &o.reviews, self.now, style)?;
            r.draw(&o.who, self.now)?;
            let mut j = i as usize;
            while j > 0 && self.tracks[j - 1].id > r.id {
                self.tracks[j] = self.tracks[j - 1];
                j -= 1
            }
            require(j == 0 || r.id != self.tracks[j - 1].id, Fault::Invalid)?;
            self.tracks[j] = r
        }
        for i in 0..o.changes.n {
            let (t, k, id) = change(o.changes, i);
            require(
                t >= self.now && k <= 2 && self.tracks[..self.n].iter().any(|x| x.id == id),
                Fault::Invalid,
            )?
        }
        Ok(())
    }
    fn change(&mut self, o: &Opening, activity: u32) {
        let l = o.changes;
        for kind in 0..3 {
            for track in &mut self.tracks[..self.n] {
                let mut seen = false;
                for i in 0..l.n {
                    if self.unread & (1 << i) != 0 && change(l, i) == (self.now, kind, track.id) {
                        self.unread &= !(1 << i);
                        seen = true
                    }
                }
                if !seen {
                    continue;
                }
                if kind == 1 {
                    track.pending = false;
                    track.sustained = false;
                    continue;
                }
                if track.consult(&o.reviews, self.now).is_none() {
                    continue;
                }
                let inactive = self.active.is_none_or(|a| a[0] != track.id);
                if kind == 2 {
                    track.due = Some([1, self.now, activity])
                } else if track.remaining == 0 && track.due.is_none() && inactive {
                    track.due = Some([0, self.now, activity])
                }
            }
        }
    }
    fn opportunity(&self, o: &Opening, activity: u32, wake: u32) -> u32 {
        if self.tracks[..self.n].iter().all(|x| x.due.is_none()) {
            return NONE;
        }
        let start = self.now - self.now % DAY;
        let midnight = start.saturating_add(DAY);
        let last = if self.count == 0 {
            0
        } else {
            self.events[self.count - 1][5].saturating_add(600)
        };
        let gap = self.now.max(last);
        let full = self.count >= 2 && self.events[self.count - 2][4] >= start;
        if full || gap.saturating_add(60) > midnight {
            return gap.max(midnight);
        }
        if gap > self.now {
            return gap;
        }
        if self.now > NONE - 60 || activity == 7 {
            return NONE;
        }
        if activity != 0 || wake < self.now + 60 {
            return wake;
        }
        let mut free = self.now;
        for i in 0..o.busy.n {
            if o.busy.at(i, 0) < self.now + 60 {
                free = free.max(o.busy.at(i, 1))
            }
        }
        free
    }
    fn admit(&mut self, o: &Opening, kind: u32, wake: u32) -> Check {
        if self.active.is_some() || self.opportunity(o, kind, wake) != self.now || self.now == NONE
        {
            return Ok(());
        }
        let topics = &mut self.tracks[..self.n];
        for _ in 0..self.n {
            let due = topics
                .iter_mut()
                .filter(|x| x.due.is_some())
                .min_by_key(|x| {
                    let d = x.due.unwrap_or_default();
                    (1 - d[0], d[1], 10000 - x.salience, x.id)
                });
            let Some(r) = due else { break };
            let request = r.due.take().ok_or(Fault::Missing)?;
            if let Some(e) = r.consult(&o.reviews, self.now) {
                self.active = Some(r.event(e, self.now, request));
                break;
            }
        }
        Ok(())
    }
    fn complete(&mut self, o: &Opening) -> Check {
        let Some(e) = self.active else { return Ok(()) };
        if self.now != e[5] {
            return Ok(());
        }
        require(self.count < self.events.len(), Fault::Capacity)?;
        let r = self.tracks[..self.n]
            .iter_mut()
            .find(|v| v.id == e[0])
            .ok_or(Fault::Missing)?;
        r.draw(&o.who, self.now)?;
        let basis = u64::from(e[11]) | (u64::from(e[12]) << 32);
        r.repeats = if basis == r.basis { r.repeats + 1 } else { 0 };
        r.belief = e[7];
        self.active = None;
        self.events[self.count] = e;
        self.count += 1;
        Ok(())
    }
    fn next(&self, o: &Opening, kind: u32, wake: u32) -> u32 {
        let mut t = NONE;
        if self.pressure > 0 {
            t = self.now.saturating_add(3600 - self.now % 3600)
        }
        let free = self
            .active
            .map_or_else(|| self.opportunity(o, kind, wake), |a| a[5]);
        if free > self.now {
            t = t.min(free)
        }
        for i in 0..o.changes.n {
            if self.unread & (1 << i) != 0 {
                t = t.min(o.changes.at(i, 0))
            }
        }
        if kind == 2 || kind == 7 || self.active.is_some() {
            return t;
        }
        for r in &self.tracks[..self.n] {
            if r.due.is_none() && r.rate != 0 && r.remaining > 0 {
                t = t.min(self.now.saturating_add(r.remaining.div_ceil(r.rate)))
            }
        }
        t
    }
    fn settle(&mut self, o: &Opening, kind: u32, wake: u32, boundary: bool) -> Check<u32> {
        self.complete(o)?;
        self.change(o, kind);
        self.admit(o, kind, wake)?;
        if boundary || self.now % 3600 == 0 {
            self.pressure = affect::pressure(o.level, self.age)
        }
        for r in &mut self.tracks[..self.n] {
            r.rate(self.pressure)
        }
        Ok(self.next(o, kind, wake))
    }
    fn step(&mut self, at: u32, kind: u32) -> Check {
        require(at > self.now, Fault::Time)?;
        let dt = at - self.now;
        let rate = [2, 1, 4, 3, 2, 2, 2][kind as usize];
        self.age = self
            .age
            .saturating_add(dt.saturating_mul(rate))
            .min(28 * DAY);
        for r in &mut self.tracks[..self.n] {
            r.integrate(at, dt, kind, self.active.is_some())
        }
        if self.active.is_some() {
            self.spent += dt
        }
        self.now = at;
        Ok(())
    }
    fn simulate(&mut self, o: &Opening) -> Check<u32> {
        let mut steps = 0;
        let mut next = NONE;
        require(o.spans.n > 0, Fault::Missing)?;
        for i in 0..o.spans.n {
            let (wake, kind) = (o.spans.at(i, 0), o.spans.at(i, 1));
            require(wake > self.now && kind < 7, Fault::Invalid)?;
            next = self.settle(o, kind, wake, true)?;
            while self.now < o.goal.min(wake) {
                require(steps < 256, Fault::Budget)?;
                self.step(o.goal.min(wake).min(next), kind)?;
                let current = if self.now == wake { 7 } else { kind };
                next = self.settle(o, current, wake, false)?;
                steps += 1
            }
            if self.now == o.goal {
                break;
            }
        }
        Ok(next)
    }
    fn write(&self, c: &mut Call, next: u32) -> Check {
        c.emit([
            self.now,
            self.spent,
            next,
            self.pressure,
            self.unread.count_ones(),
            self.n as u32,
        ])?;
        for &r in &self.tracks[..self.n] {
            r.write(c)?
        }
        c.put(self.count as u32)?;
        for &event in &self.events[..self.count] {
            c.emit(event)?
        }
        c.put(u32::from(self.active.is_some()))?;
        if let Some(active) = self.active {
            c.emit(active)?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let now = c.range(0, NONE - 1)?;
    let goal = c.range(now, NONE - 1)?;
    let who = Address {
        resident: c.next()?,
        key: Key(c.next()?, c.next()?),
    };
    let style = c.range(0, 1)?;
    let (level, age) = (c.range(0, 10000)?, c.range(0, 28 * DAY)?);
    let topics = c.table(4)?;
    let changes = c.table(3)?;
    require(changes.n <= 63, Fault::Capacity)?;
    let o = Opening {
        who,
        changes,
        reviews: Reviews::read(c)?,
        busy: c.table(2)?,
        spans: c.table(2)?,
        level,
        goal,
    };
    for i in 0..o.busy.n {
        require(o.busy.at(i, 0) <= o.busy.at(i, 1), Fault::Time)?
    }
    let mut clock = Clock {
        now,
        age,
        pressure: 0,
        unread: (1u64 << changes.n) - 1,
        spent: 0,
        tracks: [Track::default(); 8],
        n: topics.n as usize,
        events: [[0; 13]; 15],
        count: 0,
        active: None,
    };
    clock.load(&o, topics, style)?;
    let next = clock.simulate(&o)?;
    clock.write(c, next)
}
