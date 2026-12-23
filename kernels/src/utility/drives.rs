//! Current pressure times the strongest satisfaction level. The act
//! and tone never stack rewards for the same need.
use super::{Grade, WEIGHTS};
use crate::{
    motivation,
    people::{WEIGHT, bp},
    rules::NONE,
    verbs::REQUESTS,
};

fn object(id: u32, role: usize) -> u32 {
    REQUESTS.get(id as usize).map_or(NONE, |pair| pair[role])
}
impl Grade<'_> {
    fn answered(&self) -> u32 {
        let s = self.ctx.s;
        let j = self.l.answered(s, self.ctx.a.id);
        if j == NONE {
            return NONE;
        }
        let t = s.book.debts;
        let i = s.book.index(t.at(j, 2));
        if i == NONE || s.book.facts.at(i, 1) == NONE {
            return NONE;
        }
        let id = s.book.facts.at(i, 14);
        match t.at(j, 3) {
            7 => object(id, 1),
            8 => object(id, 0),
            9 => 5,
            10 => 1,
            _ => NONE,
        }
    }
    fn harmful(&self) -> bool {
        let s = self.ctx.s;
        if !(3..=5).contains(&self.l.topic.kind) {
            return false;
        }
        let i = s.book.index(self.l.topic.arg);
        if i == NONE {
            return false;
        }
        let m = s.known(self.ctx.a.id, i);
        if !s.details(m) {
            return false;
        }
        self.l.topic.kind == 4
            || if self.l.lie {
                self.l.blamed != NONE
            } else {
                s.offenders(m, i) != 0
            }
    }
    #[inline(never)]
    pub(super) fn drives(&self) -> i32 {
        let a = self.ctx.a;
        let act = self.l.act;
        let (dynamic, level) = match act {
            7 => (object(self.l.object, 0), 3),
            8 => (object(self.l.object, 1), 3),
            11 => (self.answered(), 2),
            _ => (NONE, 0),
        };
        let topic = u32::from(act == 3 && self.harmful());
        let toward = if self.to == NONE { 0 } else { 1 << self.to };
        let mut sum = 0;
        for d in 0..15 {
            let w = self.ctx.s.get(WEIGHTS + d) as i32;
            let deficit = motivation::maximum(a, d, toward);
            let mut served =
                ACT[act as usize][d as usize].max(TONE[self.l.tone as usize][d as usize]);
            if d == dynamic {
                served = served.max(level)
            }
            if d == 14 {
                served = served
                    .max(topic)
                    .max(2 * u32::from(self.l.tone == 5 && deficit >= 5000))
            }
            sum += bp(bp(w, deficit), served as i32 * 3000);
            if served >= 2 && matches!(d, 5..=7 | 14) && a.get(WEIGHT + d) >= 7000 {
                sum += bp(deficit, 2000)
            }
        }
        sum
    }
}
const ACT: [[u32; 15]; 20] = [
    [0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 3, 2, 0, 0, 0, 0, 0, 1, 0, 2, 0],
    [0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0],
    [0, 0, 0, 0, 2, 0, 0, 0, 3, 0, 2, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 2, 0, 2, 0, 0, 1, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 3, 1],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 3],
    [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 0],
    [0, 0, 0, 1, 0, 3, 0, 0, 0, 2, 0, 0, 0, 0, 0],
    [0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 2],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0, 0],
];
const TONE: [[u32; 15]; 6] = [
    [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0],
    [0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 1],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0],
];
