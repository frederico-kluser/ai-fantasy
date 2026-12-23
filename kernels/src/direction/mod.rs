//! Derive the tick plan and the author's learned tendencies from the
//! situation before the act. Real valences belong to the resolved act.
mod travel;

use crate::{
    conduct::{ABSENT, Conduct},
    motivation::interests,
    people::{MOOD, TEND, THREAT, mix},
    rules::{Call, Check, Fault, List, NONE, Rule, require},
    scene::{Scene, interruption},
    utterance::Label,
};

struct Action {
    s: Scene,
    id: u32,
    l: Label,
    heard: u32,
    values: List,
}
impl Action {
    fn read(c: &mut Call) -> Check<Self> {
        let s = Scene::frozen(c, 255)?;
        let id = c.range(0, 7)?;
        require(s.here(id), Fault::Missing)?;
        let l = Label::read(c)?;
        let heard = c.range(0, 255)?;
        require(heard & !(s.live & !(1 << id)) == 0, Fault::Conflict)?;
        let values = c.table(2)?;
        require(values.n <= 8, Fault::Capacity)?;
        let mut seen = 0;
        for i in 0..values.n {
            let [who, value] = values.fields(i);
            require(s.here(who), Fault::Missing)?;
            require((value as i32).unsigned_abs() <= 10000, Fault::Range)?;
            require(seen & (1 << who) == 0, Fault::Duplicate)?;
            seen |= 1 << who;
        }
        Ok(Self {
            s,
            id,
            l,
            heard,
            values,
        })
    }
    fn interested(&self) -> u32 {
        let s = self.s;
        let mut mask = 1 << self.id;
        for id in s.ids().filter(|id| self.heard & (1 << id) != 0) {
            let t = self.l.topic;
            let addressed = self.l.targets == NONE || self.l.specified(id);
            if addressed || interests(s, s.actor(id), t.kind, t.arg, s.live) {
                mask |= 1 << id
            }
        }
        mask
    }
    fn secret(&self) -> bool {
        let f = self.s.book.facts;
        let i = self.s.book.index(self.l.topic.arg);
        self.l.act == 3
            && (3..=5).contains(&self.l.topic.kind)
            && i != NONE
            && f.at(i, 4) == 1
            && f.at(i, 2) != self.id
    }
    fn response(&self) -> Option<(i32, i32)> {
        let t = self.s.book.debts;
        let owed = self.l.answered(self.s, self.id);
        if owed == NONE {
            return None;
        }
        let val = t.at(owed, 7) as i32;
        if val == i32::MIN {
            return None;
        }
        let i = (0..self.values.n).find(|&k| self.values.at(k, 0) == t.at(owed, 1))?;
        Some((self.values.at(i, 1) as i32, val))
    }
    fn conduct(&self) -> Conduct {
        let a = self.s.actor(self.id);
        let t = self.s.book.debts;
        let owes = (0..t.n).any(|i| t.at(i, 0) == self.id);
        let reply = self.response();
        let (given, received) = reply.unwrap_or_default();
        let flags = self.l.lie as u32
            | ((owes as u32) << 1)
            | ((self.secret() as u32) << 2)
            | ((interruption(self.s, self.id) as u32) << 3)
            | ((reply.is_some() as u32) << 4);
        Conduct {
            act: self.l.act,
            tone: self.l.tone,
            object: self.l.object,
            flags,
            fear: a.get(MOOD + 2) as u32,
            anger: a.get(MOOD + 3) as u32,
            threat: a.get(THREAT) as u32,
            given,
            received,
        }
    }
    fn track(&self, c: &mut Call, k: u32) -> Check {
        let t = self.s.book.traits;
        let mut data = [self.id, k, 0, NONE, NONE];
        let mut seen = false;
        for j in 0..t.n {
            if t.at(j, 0) != self.id || t.at(j, 1) != k {
                continue;
            }
            require(!seen, Fault::Duplicate)?;
            seen = true;
            data = t.fields(j)
        }
        data[2] = data[2].checked_add(1).ok_or(Fault::Capacity)?;
        let slice = self.s.turns.slice;
        if data[3] == NONE {
            data[3] = slice
        } else if data[4] == NONE && data[3] != slice {
            data[4] = slice
        }
        c.emit(data)
    }
    fn learn(&self, c: &mut Call) -> Check {
        let signals = self.conduct().signals();
        let a = self.s.actor(self.id);
        let at = c.reserve(11)?;
        let mut n = 0;
        for (i, signal) in signals.into_iter().enumerate() {
            let k = i as u32;
            let before = a.get(TEND + k);
            let after = if signal == ABSENT {
                before
            } else {
                mix(before, signal, 1000)
            };
            c.fill(at + k, after as u32);
            if after.abs() >= 6000 && after.signum() == before.signum() {
                self.track(c, k)?;
                n += 1
            }
        }
        c.fill(at + 10, n);
        Ok(())
    }
}
pub(crate) fn apply(op: Rule, c: &mut Call) -> Check {
    require(op == Rule::Heading, Fault::Unknown)?;
    let action = Action::read(c)?;
    let movement = action.trip()?;
    if c.team().lane != 0 {
        return Ok(());
    }
    action.movement(c, movement)?;
    action.learn(c)
}
