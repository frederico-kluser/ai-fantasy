//! History adjustments accumulate in signed integers. Clamp once on
//! assembly so changing the order of independent deltas cannot affect it.
use super::{
    Forge,
    catalog::{EFFECTS, PAST},
    graph::{FACTS, pair},
};
use crate::{
    people::*,
    rules::{Call, Check, Fault, NONE, require},
    streams::Chance,
};

fn effect(a: Actor, target: u32, key: u32, delta: i32) -> i32 {
    let link = a.link(target);
    let (pos, impact) = match key {
        0..8 => (link + AXIS + key, 2 * delta.abs()),
        13..=15 => (link + DIR + key - 13, 0),
        22 => (link + DIR + 3, 0),
        8..23 => (NEED + key - 8, 0),
        23..33 => (SHIFT + key - 23, delta.abs()),
        _ if a.get(TRAITS + 7) > 0 => (SHIFT + key - 33, delta.abs()),
        _ => return 0,
    };
    let old = a.get(pos);
    let created = old < 0 && (link + DIR..link + VIEW).contains(&pos);
    a.set(pos, if created { 3000 + delta } else { old + delta });
    impact
}
fn apply(a: Actor, target: u32, idx: u32) -> u32 {
    let mut importance = 3000;
    for &(key, delta) in EFFECTS[idx as usize] {
        importance += effect(a, target, key, delta)
    }
    scale(importance) as u32
}
fn side_tense(a: Actor, target: u32, effects: &[(u32, i32)]) -> bool {
    let delta = |k| {
        effects
            .iter()
            .filter(|&&(j, _)| j == k)
            .map(|&(_, x)| x)
            .sum::<i32>()
    };
    let mask = a.get(a.link(target));
    let justice = a.get(a.link(target) + DIR + 3);
    let grievance = delta(22);
    let total = if justice < 0 && grievance != 0 {
        3000 + grievance
    } else {
        justice + grievance
    };
    mask & 0x1800 != 0
        || total >= 3000
        || a.axis(target, 6) + delta(6) >= 3000
        || a.axis(target, 5) + delta(5) >= 3000
}
fn tense(a: Actor, b: Actor) -> bool {
    let (x, y) = (a.axis(b.id, 4), b.axis(a.id, 4));
    side_tense(a, b.id, &[]) || side_tense(b, a.id, &[]) || (x.max(y) >= 6000 && x.min(y) <= 2000)
}
fn possible(a: Actor, b: Actor, event: u32) -> bool {
    let i = event as usize;
    PAST[i][0] == 10000
        || side_tense(a, b.id, EFFECTS[2 * i])
        || side_tense(b, a.id, EFFECTS[2 * i + 1])
}
impl Forge {
    #[inline(never)]
    pub(super) fn remember(&mut self, event: u32, a: u32, b: u32, secret: bool) {
        let [_, private, offender] = PAST[event as usize];
        let knows = !secret || private == 0;
        let blame = (offender & 1) << a | ((offender >> 1) << b);
        let first = apply(self.people.actor(a), b, event * 2);
        let second = if knows {
            apply(self.people.actor(b), a, event * 2 + 1)
        } else {
            NONE
        };
        self.store(
            FACTS + self.facts * 8,
            [self.facts, event, a, b, secret as u32, blame, first, second],
        );
        self.facts += 1;
        self.tense |= secret
    }
    pub(super) fn inspect(&mut self, lo: u32, hi: u32) {
        let k = pair(lo, hi);
        if self.known == NONE && self.load(k + 3) != 14 {
            self.known = lo * 8 + hi
        }
        self.tense |= tense(self.people.actor(lo), self.people.actor(hi))
    }
    #[inline(never)]
    pub(super) fn hook(&mut self, c: &mut Call) -> Check {
        if self.tense || self.known == NONE {
            return Ok(());
        }
        let (lo, hi) = (self.known / 8, self.known % 8);
        let choose = self.draw(c, lo, 22, Chance::Raw(2))?;
        let (a, b) = if choose == 1 { (hi, lo) } else { (lo, hi) };
        const POOL: [u32; 6] = [3, 2, 20, 11, 18, 15];
        let mut weights = [0; 6];
        for (i, &event) in POOL.iter().enumerate() {
            weights[i] = possible(self.people.actor(a), self.people.actor(b), event) as u32
        }
        let pick = self.draw(c, lo, 23, Chance::Weights(&weights))?;
        let id = POOL[pick as usize];
        let secret = self.secret(c, a, id)?;
        self.remember(id, a, b, secret);
        self.hook = true;
        require(
            secret || tense(self.people.actor(a), self.people.actor(b)),
            Fault::Conflict,
        )
    }
    pub(super) fn history(&self, c: &mut Call) -> Check {
        c.put(self.facts)?;
        for j in 0..self.facts * 8 {
            c.put(self.load(FACTS + j))?
        }
        c.put(self.hook as u32)
    }
}
