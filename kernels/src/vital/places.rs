//! Capacity and access use both the previous agenda and reservations
//! committed by earlier care offers, including the resident's active stay.
use super::{
    Body, Call, Check, Command, DAY, Fault, Interval, List, MEAL, NONE, REST, WAIT, WORK, require,
};

#[derive(Clone, Copy, Default)]
pub(super) struct Space {
    pub occupants: u32,
    pub place: u32,
    pub start: u32,
    pub end: u32,
}
impl Space {
    fn of(id: u32, r: &Interval, active: bool) -> Self {
        let end = if active { r.booked } else { r.stop.at };
        Self {
            occupants: 1 << id,
            place: r.action.place,
            start: r.begin,
            end,
        }
    }
    fn overlap(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}
pub(super) struct Places {
    list: List,
    agenda: List,
}
impl Places {
    pub fn read(c: &mut Call, n: u32) -> Check<Self> {
        let list = c.table(3)?;
        let agenda = c.table(6)?;
        for i in 0..list.n {
            require(list.at(i, 0) > 0, Fault::Invalid)?
        }
        let legal = if n == 32 { NONE } else { (1 << n) - 1 };
        for j in 0..agenda.n {
            let v = |k| agenda.at(j, k);
            require(v(1) != 0 && v(1) & !legal == 0 && v(5) <= 3, Fault::Invalid)?;
            require(v(5) == 2 || v(2) < list.n, Fault::Missing)?;
            require(v(3) <= v(4), Fault::Time)?
        }
        Ok(Self { list, agenda })
    }
    pub fn count(&self) -> u32 {
        self.list.n
    }
    pub fn has(&self, event: u32) -> bool {
        (0..self.agenda.n).any(|j| self.agenda.at(j, 0) == event)
    }
    fn slot(&self, i: u32) -> Space {
        let f = |k| self.agenda.at(i, k);
        Space {
            occupants: f(1),
            place: f(2),
            start: f(3),
            end: f(4),
        }
    }
    pub fn observers(&self, id: u32, at: u32) -> u32 {
        let mut observers = 0;
        for i in 0..self.agenda.n {
            let r = self.slot(i);
            if self.agenda.at(i, 5) == 3
                && r.start <= at
                && at < r.end
                && r.occupants & (1 << id) != 0
            {
                observers |= r.occupants
            }
        }
        observers & !(1 << id)
    }
    fn alarm(&self, id: u32, now: u32, a: Command) -> Check<u32> {
        if a.kind != REST {
            return Ok(NONE);
        }
        let mut at = NONE;
        for i in 0..self.agenda.n {
            let r = self.slot(i);
            if self.agenda.at(i, 5) == 1 && r.occupants & (1 << id) != 0 && r.start >= now {
                at = at.min(r.start)
            }
        }
        if at == NONE {
            return Ok(NONE);
        }
        at = at.saturating_sub(a.lead);
        require(at > now, Fault::Conflict)?;
        Ok(if at <= a.end { at } else { NONE })
    }
}
impl Body {
    fn blocks(&self) -> impl Iterator<Item = Space> + '_ {
        let agenda = self.places.agenda;
        let before = (0..agenda.n)
            .filter(move |&i| agenda.at(i, 5) != 3)
            .map(|i| self.places.slot(i));
        let prior = self
            .past()
            .iter()
            .filter(|r| r.action.kind != WAIT)
            .map(|r| Space::of(self.id, r, false));
        let live = self
            .active
            .iter()
            .filter(|r| r.action.kind != WAIT)
            .map(|r| Space::of(self.id, r, true));
        before.chain(prior).chain(live)
    }
    #[inline(never)]
    pub(super) fn room(&self, s: Space, extra: &[Space]) -> u32 {
        let list = self.places.list;
        if list.at(s.place, 1) & s.occupants != s.occupants {
            return 3;
        }
        let in_use = || self.blocks().chain(extra.iter().copied());
        let available = list.at(s.place, 0);
        if in_use().any(|r| s.overlap(r) && s.occupants & r.occupants != 0) {
            return 4;
        }
        let local = || in_use().filter(|r| s.overlap(*r) && r.place == s.place);
        for start in core::iter::once(s.start).chain(local().map(|r| r.start.max(s.start))) {
            let used: u32 = local()
                .filter(|r| r.start <= start && start < r.end)
                .map(|r| r.occupants.count_ones())
                .sum();
            if used + s.occupants.count_ones() > available {
                return 5;
            }
        }
        0
    }
    fn feasible(&self, a: Command, until: u32) -> Check {
        let offer = match a.kind {
            WORK => 1,
            super::LEISURE => 2,
            MEAL => 3,
            _ => 0,
        };
        require(
            self.places.list.at(a.place, 2) & (1 << offer) != 0,
            Fault::Denied,
        )?;
        if a.kind > MEAL {
            return Ok(());
        }
        let midnight = (u64::from(self.now / DAY) + 1) * u64::from(DAY);
        require(
            a.kind == REST || u64::from(until) <= midnight,
            Fault::Invalid,
        )?;
        let fatigue = self.counters.level(0) as i32;
        let bonus = match a.kind {
            REST => fatigue,
            WORK => a.amount.min(10000) as i32 - fatigue,
            MEAL => self.counters.level(1) as i32,
            _ => 0,
        };
        require((a.preference as i32) + bonus > 0, Fault::Denied)
    }
    pub(super) fn plan(&self, a: Command) -> Check<u32> {
        if a.kind == WAIT {
            return Ok(NONE);
        }
        require(a.place < self.places.count(), Fault::Missing)?;
        let alarm = self.places.alarm(self.id, self.now, a)?;
        let s = Space {
            occupants: 1 << self.id,
            place: a.place,
            start: self.now,
            end: a.end.min(alarm),
        };
        self.feasible(a, s.end)?;
        match self.room(s, &[]) {
            0 => Ok(alarm),
            3 => Err(Fault::Denied),
            4 => Err(Fault::Conflict),
            _ => Err(Fault::Capacity),
        }
    }
}
