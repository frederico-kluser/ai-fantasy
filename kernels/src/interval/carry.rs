//! Character persistence has a different lifetime from body, the
//! transient view of other actors, and the mood of the current scene.
use super::Interval;
use crate::campaign::reset;
use crate::{
    people::*,
    rules::{Call, Check, List, NONE},
    scene::Book,
};

fn fade(mut amount: i32, rate: i32, days: u32) -> i32 {
    for _ in 0..days {
        let step = bp(amount, rate);
        if step == 0 {
            break;
        }
        amount -= step;
    }
    amount
}
pub(super) fn settled(t: List, i: u32) -> bool {
    t.at(i, 2) >= 30 && t.at(i, 3) != NONE && t.at(i, 4) != NONE
}

impl Interval {
    fn longing(&self, a: Actor, target: u32) {
        let link = a.link(target);
        if self.days == 0 || a.get(link) < 0 || self.together[a.id as usize] & (1 << target) != 0 {
            return;
        }
        if a.axis(target, 1).max(a.axis(target, 7)) >= 6000 {
            let more = self.days.min(20) as i32 * 500;
            a.set(link + DIR, scale(a.directed(target, 0) + more))
        }
    }
    pub(super) fn adjust(&self, a: Actor) {
        let t = self.s.book.traits;
        for i in 0..t.n {
            if t.at(i, 0) == a.id && settled(t, i) {
                let k = t.at(i, 1);
                let delta = a.get(TEND + k).signum() * 500;
                a.set(TRAITS + k, bipolar(a.get(TRAITS + k) + delta))
            }
        }
        for i in TEND..APT {
            a.set(i, fade(a.get(i), 1000, self.days))
        }
        for target in 0..8 {
            self.longing(a, target);
            let k = a.link(target) + DIR + 3;
            if a.get(k) >= 0 {
                a.set(k, fade(a.get(k), 1000, self.days))
            }
        }
        reset(a)
    }
    pub(super) fn keep(&self, id: u32) {
        let s = self.s;
        let t = s.book.copies;
        let mut best = [0u32; 50];
        let mut n = 0;
        for i in 0..s.book.facts.n {
            let m = s.known(id, i);
            if m == NONE || t.at(m, 5) < 6000 {
                continue;
            }
            let value = (t.at(m, 5) << 12) + i;
            let mut k = n;
            while k > 0 && best[k - 1] < value {
                if k < 50 {
                    best[k] = best[k - 1]
                }
                k -= 1
            }
            if k < 50 {
                best[k] = value;
                n = (n + 1).min(50)
            }
        }
        for &score in &best[..n] {
            s.put(9600 + s.known(id, score & 4095), 1)
        }
    }
    pub(super) fn age(&self, j: u32) {
        if self.s.get(9600 + j) == 0 {
            return;
        }
        let t = self.s.book.copies;
        let a = self.s.actor(t.at(j, 0));
        let rate = 100 - a.get(APT + 2) / 200;
        let fidelity = fade(t.at(j, 3) as i32, rate, self.days);
        self.s.put(9600 + j, 1 + fidelity as u32)
    }
    pub(super) fn faded(&self, j: u32) -> bool {
        self.days != 0 && self.s.get(9600 + j) <= 3000
    }
    pub(super) fn memory(&self, c: &mut Call, j: u32) -> Check {
        let Book { copies: t, .. } = self.s.book;
        let field = |k| t.at(j, k);
        let faded = self.faded(j);
        c.emit([
            field(0),
            field(1),
            field(2),
            self.s.get(9600 + j) - 1,
            field(4),
            field(5),
        ])?;
        if faded {
            c.emit([NONE, field(7), 1, 0, 0, 0])
        } else {
            for k in 6..12 {
                c.put(field(k))?
            }
            Ok(())
        }
    }
}
