use super::{Context, Grade, RECENT};
use crate::{
    people::{MOOD, bp},
    rules::NONE,
};

impl Context {
    pub(super) fn recent(&self) {
        let s = self.s;
        let f = s.book.facts;
        let id = self.a.id;
        let mut n = 0;
        for i in (0..f.n).rev() {
            if f.at(i, 1) == NONE {
                continue;
            }
            let author = f.at(i, 2);
            if author == id && n < 6 {
                s.put(RECENT + 11 + n, i);
                n += 1;
            }
            if f.at(i, 0) < s.turns.start || !s.direct(id, i) {
                continue;
            }
            if s.get(RECENT) == 0 {
                s.put(RECENT, i + 1)
            }
            if f.at(i, 1) > s.turns.tick || !s.directed(id, i) {
                continue;
            }
            let p = RECENT + 1 + author;
            if s.get(p) == 0 {
                s.put(p, i + 1)
            }
        }
        s.put(RECENT + 10, n)
    }
}
impl Grade<'_> {
    fn same(&self, i: u32) -> bool {
        let t = self.ctx.s.book.facts;
        t.at(i, 9) == self.l.topic.kind && t.at(i, 10) == self.l.topic.arg
    }
    pub(super) fn repeat(&self) -> i32 {
        let s = self.ctx.s;
        let mut cost = 0;
        for k in 0..s.get(RECENT + 10) {
            let i = s.get(RECENT + 11 + k);
            if s.book.facts.at(i, 6) == self.l.act && self.same(i) {
                cost -= 1500
            }
        }
        cost
    }
    pub(super) fn physical(&self) -> i32 {
        let pressure = ((self.ctx.body - 5000) / 5).clamp(0, 900);
        if self.answers || self.l.act == 17 {
            return pressure / 2;
        }
        let recent = self.ctx.s.get(RECENT);
        if (1..=3).contains(&self.l.act) && (recent == 0 || !self.same(recent - 1)) {
            -pressure
        } else {
            0
        }
    }
    pub(super) fn cue(&self) -> (u32, i32) {
        let (s, a) = (self.ctx.s, self.ctx.a);
        if self.to == NONE {
            return (NONE, 0);
        }
        let Some(i) = s.get(RECENT + 1 + self.to).checked_sub(1) else {
            return (NONE, 0);
        };
        let f = |k| s.book.facts.at(i, k);
        let (time, delta) = match f(6) {
            10 => (12, -(a.get(MOOD + 5) + a.get(MOOD + 2)) / 50),
            5 => (24, -a.get(MOOD + 6) / 30),
            6 => (48, -a.axis(self.to, 6) / 40),
            8 => (18, a.axis(self.to, 0) / 40),
            _ => return (NONE, 0),
        };
        let age = s.turns.tick - f(1);
        if age >= time {
            return (NONE, 0);
        }
        let weight = (time - age) * 10000 / time;
        (f(0), bp(delta.clamp(-400, 400), weight as i32))
    }
    pub(super) fn association(&self) -> i32 {
        if !(1..=3).contains(&self.l.act) {
            return 0;
        }
        let s = self.ctx.s;
        let id = self.ctx.a.id;
        let k = self.l.topic.arg;
        let kind = match self.l.topic.kind {
            0 if !s.here(k) || id == k => 2,
            1 => 1,
            2 => 0,
            _ => return 0,
        };
        let t = s.book.associations;
        for i in 0..t.n {
            if t.at(i, 0) == id && t.at(i, 1) == kind && t.at(i, 2) == k {
                return bp(t.at(i, 3) as i32, 2000);
            }
        }
        0
    }
    pub(super) fn repair(&self) -> i32 {
        let [origin, target, _, _, mode] = self.ctx.repair;
        if origin == NONE || self.l.lie || self.to != target {
            return 0;
        }
        if !(3..=5).contains(&self.l.topic.kind) || self.l.topic.arg != origin {
            return 0;
        }
        let a = self.ctx.a;
        match (mode, self.l.act) {
            (2, 2) => 250,
            (0, 9) => {
                (500 + a.effective(4) / 40 - (a.get(MOOD + 6) + a.get(MOOD + 2)) / 40).clamp(0, 750)
            }
            (_, 9) => -350,
            _ => 0,
        }
    }
    pub(super) fn mediate(&self) -> i32 {
        let [fact, author, receiver, _, _, _, _, _, adjustment, can, cool] = self.ctx.witness;
        if fact == NONE || self.l.targets == NONE || self.l.targets == 0 {
            return 0;
        }
        let to = self.l.targets.trailing_zeros();
        let score = adjustment as i32;
        if self.l.act == 17 && author == to {
            return (-score).max(0);
        }
        if can & (1 << to) == 0 || cool != 0 {
            return 0;
        }
        if self.l.act == 8 && self.l.object == 0 && to == receiver {
            return if score <= 0 { score } else { 1200 + score };
        }
        let event = self.l.topic.kind == 3 && self.l.topic.arg == fact;
        if event && matches!(self.l.act, 1 | 2) && self.l.tone != 5 {
            return if score <= 0 { score } else { 850 + score / 2 };
        }
        0
    }
}
