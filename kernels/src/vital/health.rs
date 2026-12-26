//! Separate the private diagnosis from the single reduced-activity
//! signal. Bookings count attended whole minutes, including helper exits.
use super::{
    Body, Call, Check, DAY, Fault, LEISURE, List, MEAL, NONE, REST, URGENT, WAIT, WORK,
    places::Space, require,
};

type Row = [u32; 4];
pub(super) struct Clinic {
    episodes: List,
    visits: List,
    order: [u32; 20],
}
impl Clinic {
    pub fn read(c: &mut Call) -> Check<Self> {
        let episodes = c.table(5)?;
        let visits = c.table(12)?;
        require(episodes.n <= 40 && visits.n <= 20, Fault::Capacity)?;
        let mut order = [0; 20];
        let key = |i| (visits.at(i, 6), visits.at(i, 0));
        for i in 0..visits.n {
            let mut j = i as usize;
            while j > 0 && key(i) < key(order[j - 1]) {
                order[j] = order[j - 1];
                j -= 1
            }
            order[j] = i
        }
        Ok(Self {
            episodes,
            visits,
            order,
        })
    }
    fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.episodes.n)
            .map(|i| self.episodes.at(i, 0))
            .chain((0..self.visits.n * 3).map(|i| self.visits.at(i / 3, i % 3)))
    }
    pub fn contains(&self, id: u32) -> bool {
        self.ids().any(|fact| fact == id)
    }
    fn care(&self, i: usize) -> Space {
        let v = |k| self.visits.at(self.order[i], k);
        Space {
            occupants: (1 << v(3)) | (1 << v(4)),
            place: v(5),
            start: v(8),
            end: v(9),
        }
    }
    fn check(&self, j: u32, body: &Body) -> Check {
        let f = |k| self.visits.at(j, k);
        require(f(3) != f(4) && f(7) <= 1, Fault::Invalid)?;
        require(
            f(3).max(f(4)) < body.n && f(5) < body.places.count(),
            Fault::Missing,
        )?;
        require(f(6) <= f(8) && f(8) < f(9), Fault::Invalid)?;
        require(
            (f(9) - f(8)).is_multiple_of(60) && f(8) / DAY == (f(9) - 1) / DAY,
            Fault::Invalid,
        )?;
        if f(10) == NONE {
            return require(f(11) == NONE, Fault::Invalid);
        }
        require(
            f(10) >= f(8) && f(11) <= f(9) && f(10) < f(11),
            Fault::Invalid,
        )
    }
    fn blocked(&self, id: u32, from: u32, at: u32) -> bool {
        (0..self.episodes.n).any(|j| {
            let v = |k| self.episodes.at(j, k);
            v(1) == id && v(3) <= from.min(at) && v(4) > from
        })
    }
    fn next(&self, id: u32, after: u32) -> u32 {
        let mut next = NONE;
        for i in 0..self.episodes.n {
            let f = |k| self.episodes.at(i, k);
            if f(1) == id && f(3) > after {
                next = next.min(f(3))
            }
        }
        next
    }
    fn minutes(&self, j: u32, now: u32) -> u32 {
        let f = |k| self.visits.at(j, k);
        if f(10) == NONE {
            return 0;
        }
        let end = now.min(f(11)).min(self.next(f(3), f(8)));
        end.saturating_sub(f(10)) / 60
    }
}
pub(super) struct Profile {
    pub injury: u32,
    pub next: u32,
    required: u32,
    reserved: u32,
    received: u32,
    occupied: bool,
    episodes: [(u32, u32); 40],
    count: usize,
    bookings: [Row; 20],
    n: usize,
}
impl Profile {
    pub fn empty(dependency: u32) -> Self {
        Self {
            injury: NONE,
            next: NONE,
            required: dependency * 40,
            reserved: 0,
            received: 0,
            occupied: false,
            episodes: [(0, 0); 40],
            count: 0,
            bookings: [[0; 4]; 20],
            n: 0,
        }
    }
    fn inspect(&mut self, b: &Body) {
        self.injury = b.clinic.next(b.id, b.now);
        let l = b.clinic.episodes;
        for i in 0..l.n {
            let f = |k| l.at(i, k);
            if f(1) != b.id || f(3) > b.now || f(4) <= b.now {
                continue;
            }
            self.required = self.required.max(if f(2) == 2 { 120 } else { 80 });
            let key = (f(3), f(0));
            let mut j = self.count;
            while j > 0 && key < self.episodes[j - 1] {
                self.episodes[j] = self.episodes[j - 1];
                j -= 1
            }
            self.episodes[j] = key;
            self.count += 1
        }
    }
    fn admission(b: &Body, j: u32, s: Space, extra: &[Space]) -> u32 {
        let v = |k| b.clinic.visits.at(j, k);
        if v(7) == 0 {
            return 1;
        }
        if b.helpers & (1 << v(3)) == 0 || b.clinic.blocked(v(3), s.start, b.now) {
            return 2;
        }
        b.room(s, extra)
    }
    fn appoint(&mut self, b: &Body) {
        let mut reservations = [Space::default(); 20];
        let mut n = 0;
        for i in 0..b.clinic.visits.n as usize {
            let j = b.clinic.order[i];
            let f = |k| b.clinic.visits.at(j, k);
            let s = b.clinic.care(i);
            if f(6) > b.now || s.start / DAY != b.now / DAY {
                continue;
            }
            let reason = Self::admission(b, j, s, &reservations[..n]);
            if reason == 0 {
                reservations[n] = s;
                n += 1
            }
            if s.occupants & (1 << b.id) == 0 {
                continue;
            }
            let mut row = [f(0), 0, 0, reason];
            if reason == 0 {
                row[1] = (s.end - s.start) / 60;
                row[2] = b.clinic.minutes(j, b.now);
                self.occupied |= s.start <= b.now && s.end > b.now;
                if f(4) == b.id {
                    self.reserved += row[1];
                    self.received += row[2]
                }
                if s.start > b.now {
                    self.next = self.next.min(s.start)
                }
            }
            self.bookings[self.n] = row;
            self.n += 1
        }
    }
    pub fn assisted(&self) -> bool {
        self.required > 0 && self.received >= self.required
    }
    fn limits(&self, b: &Body) -> [bool; 4] {
        let clear = self.count == 0;
        [
            clear && b.work != 0 && b.counters.level(0) < URGENT,
            clear && b.counters.level(1) < URGENT,
            clear && b.dependency != 2,
            self.assisted(),
        ]
    }
    pub fn allow(&self, b: &Body, kind: u32) -> Check {
        if kind == WAIT {
            return Ok(());
        }
        require(!self.occupied, Fault::Conflict)?;
        let [work, social, alone, assisted] = self.limits(b);
        let ok = match kind {
            WORK => work,
            LEISURE => social,
            MEAL..=6 => alone || assisted,
            _ => true,
        };
        require(ok, Fault::Denied)
    }
    pub fn write(&self, c: &mut Call, b: &Body) -> Check {
        c.emit([
            self.required,
            self.reserved,
            self.received,
            self.required.saturating_sub(self.received),
        ])?;
        c.emit(self.limits(b).map(u32::from))?;
        c.emit(b.habits())?;
        let signal = if self.count > 0 {
            b.places.observers(b.id, b.now)
        } else {
            0
        };
        c.emit([signal, self.count as u32])?;
        for &(_, id) in &self.episodes[..self.count] {
            c.put(id)?
        }
        c.put(self.n as u32)?;
        for &r in &self.bookings[..self.n] {
            c.emit(r)?
        }
        Ok(())
    }
}
impl Body {
    pub(super) fn validate(&self) -> Check {
        let l = self.clinic.episodes;
        for i in 0..l.n {
            require(l.at(i, 1) < self.n, Fault::Missing)?;
            require(l.at(i, 2) <= 2 && l.at(i, 3) < l.at(i, 4), Fault::Invalid)?
        }
        for i in 0..self.clinic.visits.n {
            self.clinic.check(i, self)?
        }
        for (j, id) in self.clinic.ids().enumerate() {
            require(
                id >= self.past && id != NONE && !self.places.has(id),
                Fault::Duplicate,
            )?;
            require(
                !self.clinic.ids().take(j).any(|k| k == id),
                Fault::Duplicate,
            )?
        }
        Ok(())
    }
    pub(super) fn profile(&self) -> Check<Profile> {
        let mut profile = Profile::empty(self.dependency);
        profile.inspect(self);
        profile.appoint(self);
        Ok(profile)
    }
    fn habits(&self) -> [u32; 5] {
        let mut result = [0; 5];
        let start = self.now / DAY * DAY;
        for r in self.past().iter().chain(self.active.iter()) {
            let until = if r.stop.at == 0 { self.now } else { r.stop.at };
            let dt = until.saturating_sub(r.begin.max(start));
            match r.action.kind {
                REST => result[0] += dt,
                WORK => result[1] += dt,
                MEAL if r.begin >= start => result[2] += r.action.amount,
                super::DRINK if r.begin >= start => result[3] += 1,
                super::WASH if r.begin >= start => result[4] += 1,
                _ => (),
            }
        }
        result
    }
}
