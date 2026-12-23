//! Stays are disjoint. Meetings consume attention, not another place.
//! Search all common windows in order of their left endpoint.
use super::{Call, Check, Fault, List, NONE, ids, mask, require};
#[derive(Clone, Copy, Default)]
struct Span {
    id: u32,
    p: u32,
    start: u32,
    end: u32,
}
impl Span {
    fn contains(self, t: u32) -> bool {
        self.start <= t && t < self.end
    }
    fn overlaps(self, from: u32, to: u32) -> bool {
        self.start < to && from < self.end
    }
    fn key(self) -> (u32, u32, u32) {
        (self.start, self.p, self.id)
    }
}
struct Agenda {
    n: u32,
    places: List,
    spans: [Span; 64],
    len: usize,
    travel: List,
    meet: List,
}
fn distinct(l: List, a: List, b: List) -> Check {
    for i in 0..l.n {
        let id = l.at(i, 0);
        require(
            id != NONE && (0..i).all(|j| l.at(j, 0) != id),
            Fault::Duplicate,
        )?;
        for other in [a, b] {
            require((0..other.n).all(|j| other.at(j, 0) != id), Fault::Duplicate)?
        }
    }
    Ok(())
}
fn read_span(l: List, i: u32, shift: u32) -> Span {
    let v = |k| l.at(i, k + shift);
    Span {
        id: v(0),
        p: v(1),
        start: v(2),
        end: v(3),
    }
}
impl Agenda {
    fn open(c: &mut Call) -> Check<Self> {
        let n = c.range(1, 32)?;
        let places = c.table(2)?;
        for i in 0..places.n {
            require(
                places.at(i, 0) > 0 && places.at(i, 1) & !mask(n) == 0,
                Fault::Invalid,
            )?
        }
        let initial = c.table(4)?;
        let stays = c.table(6)?;
        let travel = c.table(6)?;
        let meet = c.table(5)?;
        let mut empty = stays;
        empty.n = 0;
        distinct(stays, travel, meet)?;
        distinct(travel, meet, empty)?;
        distinct(meet, empty, empty)?;
        let mut a = Self {
            n,
            places,
            spans: [Span::default(); 64],
            len: 0,
            travel,
            meet,
        };
        for i in 0..initial.n {
            let mut r = read_span(initial, i, 0);
            require(r.start as i32 <= 0, Fault::Time)?;
            r.start = 0;
            a.push(r, false)?
        }
        for i in 0..stays.n {
            require(stays.at(i, 5) < 4, Fault::Invalid)?;
            a.push(read_span(stays, i, 1), true)?
        }
        a.validate()?;
        Ok(a)
    }
    fn push(&mut self, r: Span, permission: bool) -> Check {
        require(r.id < self.n && r.p < self.places.n, Fault::Missing)?;
        require(r.start < r.end, Fault::Time)?;
        if permission {
            require(self.permitted(r.p, 1 << r.id), Fault::Denied)?
        }
        let mut j = self.len;
        require(j < self.spans.len(), Fault::Capacity)?;
        while j > 0 && self.spans[j - 1].key() > r.key() {
            self.spans[j] = self.spans[j - 1];
            j -= 1
        }
        self.spans[j] = r;
        self.len += 1;
        Ok(())
    }
    fn permitted(&self, p: u32, members: u32) -> bool {
        members & !self.places.at(p, 1) == 0
    }
    fn rows(&self) -> &[Span] {
        &self.spans[..self.len]
    }
    fn validate(&self) -> Check {
        let mut last = [0; 32];
        for r in self.rows() {
            let t = &mut last[r.id as usize];
            require(*t <= r.start, Fault::Conflict)?;
            *t = r.end;
            let count = self
                .rows()
                .iter()
                .filter(|s| s.p == r.p && s.contains(r.start))
                .count();
            require(count <= self.places.at(r.p, 0) as usize, Fault::Capacity)?
        }
        for i in 0..self.travel.n {
            self.trip(i)?
        }
        for i in 0..self.meet.n {
            self.gather(i)?
        }
        Ok(())
    }
    fn trip(&self, i: u32) -> Check {
        let get = |k| self.travel.at(i, k);
        let (id, p, q, start, end) = (get(1), get(2), get(3), get(4), get(5));
        require(start <= end && p != q, Fault::Invalid)?;
        require(id < self.n && p.max(q) < self.places.n, Fault::Missing)?;
        require(self.permitted(q, 1 << id), Fault::Denied)?;
        for j in 0..i {
            let f = |k| self.travel.at(j, k);
            require(f(1) != id || end <= f(4) || f(5) <= start, Fault::Conflict)?
        }
        let (mut from, mut arrived) = (false, false);
        for r in self.rows().iter().filter(|r| r.id == id) {
            require(!r.overlaps(start, end), Fault::Conflict)?;
            from |= r.p == p && r.end == start;
            arrived |= r.p == q && r.start == end
        }
        require(from && arrived, Fault::Missing)
    }
    fn covers(&self, id: u32, p: u32, start: u32, end: u32) -> bool {
        let mut cursor = start;
        for r in self.rows().iter().filter(|r| r.id == id && r.p == p) {
            if r.start > cursor {
                break;
            }
            cursor = cursor.max(r.end);
            if cursor >= end {
                return true;
            }
        }
        false
    }
    fn gather(&self, i: u32) -> Check {
        let get = |k| self.meet.at(i, k);
        let (p, start, end, members) = (get(1), get(2), get(3), get(4));
        require(members != 0 && start < end, Fault::Invalid)?;
        require(
            p < self.places.n && members & !mask(self.n) == 0,
            Fault::Missing,
        )?;
        require(self.permitted(p, members), Fault::Denied)?;
        for id in ids(members) {
            require(self.covers(id, p, start, end), Fault::Missing)?
        }
        for j in 0..i {
            let f = |k| self.meet.at(j, k);
            require(
                f(4) & members == 0 || f(3) <= start || end <= f(2),
                Fault::Conflict,
            )?
        }
        Ok(())
    }
    fn status(&self, c: &mut Call, t: u32) -> Check {
        c.put(self.n)?;
        for id in 0..self.n {
            let p = self
                .rows()
                .iter()
                .find(|r| r.id == id && r.contains(t))
                .map_or(NONE, |r| r.p);
            let trip = (0..self.travel.n).find(|&i| {
                let f = |k| self.travel.at(i, k);
                f(1) == id && f(4) <= t && f(5) > t
            });
            let meeting = (0..self.meet.n).find(|&i| {
                let f = |k| self.meet.at(i, k);
                f(4) & (1 << id) != 0 && f(2) <= t && f(3) > t
            });
            c.emit([
                p,
                trip.map_or(NONE, |i| self.travel.at(i, 0)),
                meeting.map_or(NONE, |i| self.meet.at(i, 0)),
            ])?
        }
        Ok(())
    }
    fn common_end(&self, p: u32, who: u32, t: u32) -> u32 {
        let (mut present, mut end) = (0, NONE);
        for r in self.rows() {
            let bit = 1 << r.id;
            if r.p == p && bit & who != 0 && r.contains(t) {
                present |= bit;
                end = end.min(r.end)
            }
        }
        if present == who { end } else { 0 }
    }
    fn windows(&self, c: &mut Call) -> Check {
        let (who, lo, hi) = (c.next()?, c.next()?, c.next()?);
        let mut found = [[0; 3]; 64];
        let mut n = 0;
        for r in self.rows() {
            if who & (1 << r.id) == 0 || !self.permitted(r.p, who) {
                continue;
            }
            let t = r.start.max(lo);
            if !r.contains(t) || t >= hi {
                continue;
            }
            let end = self.common_end(r.p, who, t).min(hi);
            let row = [r.p, t, end];
            if end > t && (n == 0 || found[n - 1] != row) {
                found[n] = row;
                n += 1
            }
        }
        c.put(n as u32)?;
        for &r in &found[..n] {
            c.emit(r)?
        }
        Ok(())
    }
    fn memories(&self, c: &mut Call) -> Check {
        c.put(self.meet.n)?;
        for i in 0..self.meet.n {
            let get = |k| self.meet.at(i, k);
            c.emit([get(0), get(2), get(3), get(4).count_ones(), get(4)])?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let a = Agenda::open(c)?;
    let t = c.next()?;
    a.status(c, t)?;
    a.windows(c)?;
    a.memories(c)
}

/// Derive residents in ID order once. Attention, physical presence and
/// access have different meanings. A ninth attendee remains in the agenda.
pub(super) fn project(c: &mut Call) -> Check {
    let a = Agenda::open(c)?;
    let id = c.next()?;
    let time = c.next()?;
    let i = (0..a.meet.n)
        .find(|&j| a.meet.at(j, 0) == id)
        .ok_or(Fault::Missing)?;
    let entry = |k| a.meet.at(i, k);
    require((entry(2)..entry(3)).contains(&time), Fault::Time)?;
    let place = entry(1);
    let attention = entry(4);
    let allowed = a.places.at(place, 1);
    let present = a
        .rows()
        .iter()
        .filter(|r| r.p == place && r.contains(time))
        .fold(0, |m, r| m | (1 << r.id));
    let cast = ids(attention).take(8).fold(0, |m, k| m | (1 << k));
    c.emit([
        1,
        id,
        place,
        time,
        attention,
        present,
        cast,
        attention & !cast,
        present & !attention,
        allowed,
    ])
}
