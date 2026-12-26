//! Parallel tournament with a strict order on score and input position.
//! A barrier separates rounds to prevent a fast lane from overwriting a
//! finalist while another lane still compares its label.
use super::{Election, Finalists, K, NONE};
use crate::{
    alternative::Alternative,
    rules::{Check, Fault, require},
};
const TALLY: u32 = 320;
const INDEX: u32 = 640;
const OUT: u32 = 9600;
impl Election {
    fn prepare(&self) -> Check<(u32, u32)> {
        let r = self.s.people.r;
        let mut count = 0;
        let mut i = r.lane;
        while i < self.list.n {
            let Ok(a) = Alternative::read(self.list, i) else {
                count = NONE;
                break;
            };
            if a.l.act == 19 {
                count += 1 + ((a.l.tone == 5) as u32) * 65536
            }
            self.s.put(OUT + i, 0);
            i += r.width
        }
        self.s.put(TALLY + r.lane, count);
        r.sync();
        let mut sum = 0;
        for j in 0..r.width {
            let val = self.s.get(TALLY + j);
            require(val != NONE, Fault::Range)?;
            sum += val
        }
        Ok((sum & 65535, sum >> 16))
    }
    fn better(&self, a: u32, b: u32) -> u32 {
        if b == NONE {
            return a;
        }
        if a == NONE {
            return b;
        }
        let x = self.score(a);
        let y = self.score(b);
        if x > y || (x == y && a < b) { a } else { b }
    }
    #[inline(never)]
    fn nominate(&self, last: u32) -> u32 {
        let r = self.s.people.r;
        let mut i = r.lane;
        let mut best = NONE;
        let label = if last == NONE {
            [NONE; 11]
        } else {
            self.list.fields(last)
        };
        while i < self.list.n {
            if self.s.get(OUT + i) == 0 {
                if self.list.fields::<11>(i) == label {
                    self.s.put(OUT + i, 1)
                } else {
                    best = self.better(best, i)
                }
            }
            i += r.width;
        }
        best
    }
    #[inline(never)]
    fn elect(&self, last: u32) -> u32 {
        let r = self.s.people.r;
        let mut best = self.nominate(last);
        self.s.put(INDEX + r.lane, best);
        let mut half = r.width / 2;
        while half != 0 {
            r.sync();
            if r.lane < half {
                best = self.better(best, self.s.get(INDEX + r.lane + half));
                self.s.put(INDEX + r.lane, best)
            }
            half /= 2;
        }
        r.sync();
        let winner = self.s.get(INDEX);
        r.sync();
        winner
    }
    pub(super) fn rank(&self) -> Check<Finalists> {
        let (total, hostile) = self.prepare()?;
        let mut top = Finalists {
            order: [NONE; K],
            n: 0,
            total,
            hostile,
        };
        let mut last = NONE;
        while top.n < K {
            last = self.elect(last);
            if last == NONE {
                break;
            }
            top.order[top.n] = last;
            top.n += 1;
        }
        Ok(top)
    }
}
