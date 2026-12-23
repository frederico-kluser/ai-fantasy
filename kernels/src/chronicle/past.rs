//! Apply the hidden side of a history event only once, and only when
//! the recipient recovers a detailed account with the real offenders.
use super::{
    Note,
    report::{DISCOVERED, slot},
};
use crate::{
    backstory::{EFFECTS, PAST},
    people::*,
    rules::{Call, Check, NONE},
};
fn effect(a: Actor, target: u32, key: u32, change: i32) {
    let link = a.link(target);
    match key {
        0..8 => {
            if a.get(link) < 0 {
                a.set(link, 0)
            }
            a.bump(link + AXIS + key, change);
        }
        13..=15 | 22 => {
            let j = if key == 22 { 3 } else { key - 13 };
            a.set(link + DIR + j, scale(a.directed(target, j) + change))
        }
        8..23 => a.bump(NEED + key - 8, change),
        _ => {
            if key >= 33 && a.effective(7) <= 0 {
                return;
            }
            let i = SHIFT + (key - 23) % 10;
            a.set(i, bipolar(a.get(i) + change))
        }
    }
}
impl Note {
    fn learns(&self, id: u32) -> bool {
        let s = self.s;
        if self.episode == NONE || s.get(slot(id) + DISCOVERED) == 0 {
            return false;
        }
        let f = |k| s.book.facts.at(self.episode, k);
        if f(1) != NONE || f(7) != id || f(4) == 0 || PAST[f(6) as usize][1] == 0 {
            return false;
        }
        let t = s.book.applied;
        !(0..t.n).any(|j| t.at(j, 0) == id && t.at(j, 1) == f(0))
    }
    pub(super) fn deferred(&self, id: u32) {
        if !self.learns(id) {
            return;
        }
        let a = self.s.actor(id);
        let f = |k| self.s.book.facts.at(self.episode, k);
        for &(key, delta) in EFFECTS[f(6) as usize * 2 + 1] {
            effect(a, f(2), key, delta)
        }
        let traits = core::array::from_fn(|i| a.get(TRAITS + i as u32));
        let shifts = core::array::from_fn(|i| a.get(SHIFT + i as u32));
        for (i, x) in baselines(&traits, &shifts).into_iter().enumerate() {
            a.set(BASE + i as u32, x)
        }
    }
    pub(super) fn applied(&self, c: &mut Call) -> Check {
        let t = self.s.book.applied;
        let start = c.reserve(1)?;
        let mut n = 0;
        for id in self.s.ids() {
            let mut pending = self.learns(id);
            for j in 0..t.n {
                if t.at(j, 0) != id {
                    continue;
                }
                let previous = t.at(j, 1);
                if pending && previous > self.label.topic.arg {
                    c.emit([id, self.label.topic.arg])?;
                    pending = false;
                    n += 1
                }
                c.emit([id, previous])?;
                n += 1
            }
            if pending {
                c.emit([id, self.label.topic.arg])?;
                n += 1
            }
        }
        c.fill(start, n);
        Ok(())
    }
}
