use super::{Eye, FLAGS};
use crate::{
    acoustics::Voice,
    people::{THREAT, VIEW},
    rules::NONE,
};

impl Eye {
    pub(super) fn perceive(self, id: u32) -> u32 {
        let s = self.s;
        let g = s.now.stage.g;
        let here = self.a.cell();
        let to = s.actor(id).cell();
        let v = s.now.aware(here, to);
        let near = v.distance <= 1;
        let loud = !v.hears && Voice::new(2, 0).earshot(g, here, to) == 0;
        let private = near && Voice::new(0, 0).earshot(g, here, to) == 0;
        let mut mask = (v.hears as u32)
            | ((loud as u32) << 1)
            | (((v.distance <= 3) as u32) << 2)
            | ((near as u32) << 3)
            | (((!near && v.sees) as u32) << 4)
            | ((private as u32) << 5);
        let f = s.book.facts;
        for i in (0..f.n).rev() {
            if f.at(i, 0) < s.turns.start {
                break;
            }
            if f.at(i, 1) == NONE {
                continue;
            }
            let author = f.at(i, 2);
            if author == self.a.id && f.at(i, 6) == 0 && s.directed(id, i) {
                mask |= 64
            }
            if author == id && f.at(i, 6) == 6 && s.directed(self.a.id, i) {
                mask |= 128
            }
        }
        mask
    }
    fn recent(self, i: u32, window: u32) -> bool {
        let t = self.s.book.facts;
        let tick = t.at(i, 1);
        tick != NONE
            && t.at(i, 0) >= self.s.turns.start
            && self.s.turns.tick.saturating_sub(tick) <= window
    }
    fn conflict(self, i: u32) -> bool {
        let f = self.s.book.facts;
        if !self.recent(i, 18) || !matches!(f.at(i, 6), 6 | 10) {
            return false;
        }
        let listener = f.at(i, 8);
        listener.count_ones() == 1
            && listener & (1 << self.a.id) == 0
            && f.at(i, 2) != self.a.id
            && self.s.direct(self.a.id, i)
    }
    fn tried(self, i: u32, parties: u32) -> bool {
        let f = self.s.book.facts;
        self.recent(i, 12)
            && f.at(i, 2) == self.a.id
            && matches!(f.at(i, 6), 2 | 8)
            && f.at(i, 8) != NONE
            && f.at(i, 8) & parties != 0
    }
    fn warmth(self, target: u32) -> i32 {
        (0..3).map(|k| self.a.axis(target, k)).max().unwrap_or(0)
    }
    pub(super) fn mediate(self) -> [u32; 11] {
        let s = self.s;
        let f = s.book.facts;
        let recent = f.n.saturating_sub(12)..f.n;
        let Some(i) = recent.clone().rev().find(|&i| self.conflict(i)) else {
            return [NONE; 11];
        };
        let (speaker, target) = (f.at(i, 2), f.at(i, 8).trailing_zeros());
        let parties = (1 << speaker) | (1 << target);
        if parties & !self.other != 0 {
            return [NONE; 11];
        }
        let ready = parties & s.get(FLAGS);
        let count = ((ready >> speaker) & 1) + ((ready >> target) & 1);
        let d = s.book.debts;
        let busy = (0..d.n).any(|j| d.at(j, 0) == self.a.id);
        let tension = if f.at(i, 6) == 10 { 7500 } else { 5500 };
        let bond = self.warmth(speaker).max(self.warmth(target));
        let chance = if busy {
            2500
        } else {
            3000 + 3000 * count as i32
        };
        let threat = self.a.get(self.a.link(speaker) + VIEW);
        let safe = 10000 - self.a.get(THREAT).max(threat);
        let control = (self.a.effective(4) + 10000) / 2;
        let score = (3 * tension + 2 * (bond + chance + safe) + control) / 10;
        let cool = recent.clone().any(|j| self.tried(j, parties));
        [
            f.at(i, 0),
            speaker,
            target,
            tension as u32,
            bond as u32,
            chance as u32,
            safe as u32,
            control as u32,
            ((score - 5000) / 5) as u32,
            ready,
            cool as u32,
        ]
    }
}
