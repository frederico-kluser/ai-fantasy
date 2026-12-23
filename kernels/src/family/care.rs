//! Assignment and availability are separate. The named helper might
//! require care or have died before the next observation.
use super::*;
pub(super) struct People<'a> {
    calendar: &'a Calendar,
    pub homes: List,
    pub n: u32,
    pub dead: u32,
    pub home: [u32; 32],
    dates: [i64; 32],
    fallback: [u32; 32],
    children: [u32; 32],
    carers: [u32; 32],
    last: [u32; 32],
    pub next: u32,
}
impl<'a> People<'a> {
    pub fn open(c: &mut Call, calendar: &'a Calendar, dead: u32, since: u32) -> Check<Self> {
        let dates = c.table(5)?;
        let homes = c.table(4)?;
        let n = dates.n;
        require((1..=32).contains(&n) && homes.n <= 32, Fault::Capacity)?;
        require(dead & !mask(n) == 0, Fault::Missing)?;
        let mut p = Self {
            calendar,
            homes,
            n,
            dead,
            home: [NONE; 32],
            dates: [0; 32],
            fallback: [0; 32],
            children: [0; 32],
            carers: [0; 32],
            last: [0; 32],
            next: 0,
        };
        for i in 0..n {
            p.open_person(dates, i, since)?
        }
        for i in 0..homes.n {
            p.last[i as usize] = homes.at(i, 1);
            require(p.occupied(i) <= homes.at(i, 0), Fault::Capacity)?;
            require(
                (homes.at(i, 2) | homes.at(i, 3)) & !mask(n) == 0,
                Fault::Missing,
            )?
        }
        let roles = c.table(2)?;
        for i in 0..roles.n {
            let (a, b) = (roles.at(i, 0), roles.at(i, 1));
            require(a != b && a < n && b < n, Fault::Missing)?;
            require(dead & ((1 << a) | (1 << b)) == 0, Fault::Denied)?;
            require(p.carers[b as usize] & (1 << a) == 0, Fault::Duplicate)?;
            p.carers[b as usize] |= 1 << a
        }
        Ok(p)
    }
    fn open_person(&mut self, l: List, i: u32, since: u32) -> Check {
        let k = i as usize;
        self.dates[k] = birth(l, i, since)?;
        self.fallback[k] = l.at(i, 2);
        require(
            self.pos(i, since)? as u32 == self.fallback[k],
            Fault::Conflict,
        )?;
        let h = l.at(i, 3);
        require(h == NONE || h < self.homes.n, Fault::Missing)?;
        self.home[k] = h;
        let set = l.at(i, 4);
        require(set & (!mask(self.n) | (1 << i)) == 0, Fault::Invalid)?;
        self.children[k] = set;
        Ok(())
    }
    fn occupied(&self, h: u32) -> u32 {
        self.home[..self.n as usize]
            .iter()
            .filter(|&&x| x == h)
            .count() as u32
    }
    pub fn pos(&self, id: u32, t: u32) -> Check<usize> {
        let k = id as usize;
        position(self.calendar, self.dates[k], i64::from(t), self.fallback[k])
    }
    pub fn relocate(&mut self, l: List, i: u32) -> Check {
        let (a, h, deps) = (l.at(i, 2), l.at(i, 3), l.at(i, 4));
        let set = deps | (1 << a);
        require(
            set & self.dead == 0 && deps & !self.children[a as usize] == 0,
            Fault::Denied,
        )?;
        let from = self.home[a as usize];
        require(from != NONE && from != h, Fault::Invalid)?;
        let authorized = self.homes.at(h, 2) & set != 0 || self.homes.at(h, 3) & (1 << a) != 0;
        require(authorized, Fault::Denied)?;
        for id in members(set) {
            require(self.home[id as usize] == from, Fault::Denied)?;
            self.home[id as usize] = h
        }
        require(self.occupied(h) <= self.homes.at(h, 0), Fault::Capacity)
    }
    fn issue(&mut self, count: u32) -> Check<u32> {
        let start = self.next;
        self.next = start.checked_add(count).ok_or(Fault::Range)?;
        Ok(start)
    }
    pub fn loss(&mut self, id: u32) -> Check {
        self.dead |= 1 << id;
        let mut closed = self.carers[id as usize].count_ones();
        self.carers[id as usize] = 0;
        for set in &mut self.carers[..self.n as usize] {
            closed += u32::from(*set & (1 << id) != 0);
            *set &= !(1 << id)
        }
        self.issue(closed)?;
        Ok(())
    }
    fn available(&self, set: u32, t: u32) -> Check<u32> {
        let mut out = 0;
        for i in members(set & !self.dead) {
            let s = self.pos(i, t)?;
            if s >= 7 && care_need(s) == 0 {
                out |= 1 << i
            }
        }
        Ok(out)
    }
    fn settle(&mut self, h: u32) -> Check<(u32, u32)> {
        if h == NONE {
            return Ok((NONE, 0));
        }
        let ordinal = self.last[h as usize].checked_add(1).ok_or(Fault::Range)?;
        self.last[h as usize] = ordinal;
        if self.occupied(h) >= self.homes.at(h, 0) {
            return Ok((ordinal, 1));
        }
        self.home[self.n as usize] = h;
        Ok((ordinal, 2))
    }
    pub fn enroll(&mut self, l: List, i: u32, t: u32) -> Check<[u32; 9]> {
        require(self.n < 32, Fault::Capacity)?;
        let (carrier, parents) = (l.at(i, 2), l.at(i, 3));
        let h = self.home[carrier as usize];
        let id = self.n;
        for j in members(parents) {
            require(
                self.dates[j as usize] != UNKNOWN && self.pos(j, t)? >= 7,
                Fault::Denied,
            )?;
            self.children[j as usize] |= 1 << id
        }
        let fact = self.issue(1)?;
        let (ordinal, housed) = self.settle(h)?;
        let care = self.available(l.at(i, 4), t)?;
        self.issue(care.count_ones())?;
        self.carers[id as usize] = care;
        self.dates[id as usize] = t as i64;
        self.n += 1;
        Ok([
            fact,
            t,
            id,
            l.at(i, 1),
            carrier,
            h,
            ordinal,
            housed,
            parents,
        ])
    }
    pub fn write(&self, c: &mut Call, active: &[birth::Case], t: u32) -> Check {
        let mut rows = [[0; 4]; 32];
        let mut n = 0;
        for i in members(mask(self.n) & !self.dead) {
            let mut demand = care_need(self.pos(i, t)?);
            let mut set = self.carers[i as usize];
            for case in active.iter().filter(|v| v.carrier == i && v.active()) {
                demand = demand.max(case.phase - 1);
                set |= case.helpers
            }
            if demand == 0 {
                continue;
            }
            let available = self.available(set & !(1 << i), t)?;
            let required = demand * 40;
            rows[n] = [
                i,
                required,
                available,
                if available == 0 { required } else { 0 },
            ];
            n += 1
        }
        c.put(n as u32)?;
        for &r in &rows[..n] {
            c.emit(r)?
        }
        c.put(self.n)?;
        for &h in &self.home[..self.n as usize] {
            c.put(h)?
        }
        Ok(())
    }
}
