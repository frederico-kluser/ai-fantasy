//! The author may judge the same person differently from a witness.
//! Only the last eighteen detailed copies contribute to this history.
use super::{Context, Grade};
use crate::{
    people::bp,
    rules::{Call, NONE},
};
pub(super) fn slot(id: u32) -> u32 {
    11264 + 24 * id
}

impl Context {
    fn reputation(&self, t: u32, i: u32, j: u32) -> i32 {
        let b = self.s.book;
        let direct = b.copies.at(j, 2) == 0;
        let fidelity = b.copies.at(j, 3) as i32;
        if self.s.offenders(j, i) & (1 << t) != 0 {
            return -bp(fidelity, if direct { 500 } else { 250 });
        }
        let f = |k| b.facts.at(i, k);
        if f(1) != NONE && f(2) == t && f(6) == 8 && f(14) == 0 {
            return bp(fidelity, if direct { 400 } else { 200 });
        }
        0
    }
    fn cooperation(&self, t: u32, i: u32, j: u32) -> i32 {
        let f = |k| self.s.book.facts.at(i, k);
        if f(1) == NONE || f(2) != t || f(3) == NONE || self.s.book.copies.at(j, 2) != 0 {
            return 0;
        }
        if f(8) == NONE || f(8) & (1 << self.a.id) == 0 {
            return 0;
        }
        match f(6) {
            12 => -300,
            11 if f(3) == 2 => 100,
            11 => 350,
            _ => 0,
        }
    }
    pub(super) fn history(&self, id: u32) {
        let s = self.s;
        let p = slot(id);
        let mut seen = 0;
        let (mut rep, mut coop, mut n) = (0, 0, 0);
        for i in (0..s.book.facts.n).rev() {
            let j = s.known(self.a.id, i);
            if !s.details(j) {
                continue;
            }
            let a = self.reputation(id, i, j);
            let b = self.cooperation(id, i, j);
            rep += a;
            coop += b;
            if a != 0 || b != 0 {
                s.put(p + 5 + n, s.book.facts.at(i, 0));
                n += 1
            }
            seen += 1;
            if seen == 18 {
                break;
            }
        }
        s.put(p, id);
        s.put(p + 1, rep.clamp(-1500, 1500) as u32);
        s.put(p + 2, coop.clamp(-900, 900) as u32);
        s.put(p + 3, self.a.directed(id, 0) as u32);
        s.put(p + 4, n)
    }
    pub(super) fn describe(&self, c: &Call, mut at: u32) {
        let s = self.s;
        c.fill(at, s.live.count_ones() - 1);
        at += 1;
        for id in s.ids().filter(|&v| v != self.a.id) {
            let p = slot(id);
            for j in 0..5 {
                c.fill(at, s.get(p + j));
                at += 1
            }
            for j in (0..s.get(p + 4)).rev() {
                c.fill(at, s.get(p + 5 + j));
                at += 1
            }
        }
    }
}
impl Grade<'_> {
    pub(super) fn directed(&self) -> i32 {
        let s = self.ctx.s;
        if !s.here(self.to) || self.ctx.a.id == self.to {
            return 0;
        }
        let p = slot(self.to);
        let amount = (s.get(p + 3) as i32 / 3).min(600);
        match self.l.act {
            7 => s.get(p + 2) as i32,
            3 if self.l.topic.kind == 4 => amount + s.get(p + 1) as i32 / 2,
            16 | 0 | 3 | 1 => amount,
            _ => 0,
        }
    }
    pub(super) fn commitment(&self) -> i32 {
        let s = self.ctx.s;
        let id = self.ctx.a.id;
        if self.l.targets == NONE || self.l.targets == 0 {
            return 0;
        }
        let who = self.l.targets.trailing_zeros();
        let (a, b) = match (self.l.act, self.l.object) {
            (7, 6) => (who, id),
            (8, 0) => (id, who),
            _ => return 0,
        };
        let t = s.book.commitments;
        let found = (0..t.n).any(|i| {
            let g = |k| t.at(i, k);
            g(0) == id && g(3) == a && g(4) == b && g(5) >= s.turns.slice && g(6) == 0
        });
        700 * found as i32
    }
}
