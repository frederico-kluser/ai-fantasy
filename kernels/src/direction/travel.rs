//! Movement sets a destination. It preserves the effort already
//! spent, and a blocked departure releases the actor from leaving.
use super::{Action, NONE};
use crate::{
    rules::{Call, Check, Fault, require},
    space,
};

#[derive(Clone, Copy)]
pub(super) struct Trip {
    kind: u32,
    cell: u32,
    private: bool,
    goal: u32,
    arg: u32,
}
const STILL: Trip = Trip {
    kind: 0,
    cell: NONE,
    private: false,
    goal: NONE,
    arg: NONE,
};

impl Action {
    fn personal(&self) -> bool {
        let s = self.s;
        let who = self.id;
        let target = self.l.targets.trailing_zeros();
        if self.l.act != 16 || target >= 8 || s.actor(who).axis(target, 0) < 6500 {
            return false;
        }
        if s.turns.player == who && s.turns.manual {
            return false;
        }
        let t = s.book.facts;
        let mut secret = false;
        for i in 0..t.n {
            let x = |k| t.at(i, k);
            secret |= x(4) == 1 && s.details(s.known(who, i));
            if x(0) < s.turns.start || x(1) == NONE || x(2) != who {
                continue;
            }
            if x(6) == 16 && x(8) != NONE && x(8) & (1 << target) != 0 {
                return false;
            }
        }
        secret
    }
    pub(super) fn trip(&self) -> Check<Trip> {
        let leaving = self.s.turns.leaving & (1 << self.id) != 0;
        if !(matches!(self.l.act, 15..=18) || self.l.act == 13 && leaving) {
            return Ok(STILL);
        }
        let exit = matches!(self.l.act, 13 | 18);
        let (cell, private) = space::destination(self.s, self.id, self.l, self.personal())?;
        if cell == NONE {
            return Ok(Trip {
                kind: 2 * exit as u32,
                ..STILL
            });
        }
        let (goal, arg) = match self.l.act {
            16 if !private => (1, self.l.targets.trailing_zeros()),
            13 | 18 => (2, NONE),
            _ => (0, cell),
        };
        Ok(Trip {
            kind: 1,
            cell,
            private,
            goal,
            arg,
        })
    }
    fn publish_walkers(&self, c: &mut Call, m: Trip) -> Check {
        let t = self.s.book.walkers;
        let mut seen = 0;
        for j in 0..t.n {
            let id = t.at(j, 0);
            require(seen & (1 << id) == 0, Fault::Duplicate)?;
            require(t.at(j, 3) <= 1, Fault::Range)?;
            seen |= 1 << id;
        }
        let pos = c.reserve(1)?;
        let mut count = 0;
        for id in self.s.ids() {
            let prior = (0..t.n).find(|&j| t.at(j, 0) == id);
            if id == self.id && m.kind == 1 {
                c.emit([id, m.goal, m.arg, prior.map_or(0, |j| t.at(j, 3))])?;
            } else if let Some(j) = prior
                && (id != self.id || m.kind != 2)
            {
                c.emit(t.fields::<4>(j))?
            } else {
                continue;
            }
            count += 1
        }
        c.fill(pos, count);
        Ok(())
    }
    pub(super) fn movement(&self, c: &mut Call, m: Trip) -> Check {
        let mut leaving = self.s.turns.leaving;
        if m.kind == 2 {
            leaving &= !(1 << self.id)
        }
        if m.goal == 2 {
            leaving |= 1 << self.id
        }
        c.emit([
            m.kind,
            m.cell,
            m.private as u32,
            leaving,
            self.l.duration(),
            self.interested(),
            (self.l.lie as u32) << self.id,
        ])?;
        self.publish_walkers(c, m)
    }
}
