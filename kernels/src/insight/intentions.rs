//! Intentions expire in logical ticks. Only direct recollections are eligible.
use super::{Eye, FLAGS};
use crate::rules::NONE;

impl Eye {
    fn witnessed(self, i: u32) -> bool {
        let s = self.s;
        let f = s.book.facts;
        f.at(i, 0) >= s.turns.start && f.at(i, 1) <= s.turns.tick && s.direct(self.a.id, i)
    }
    fn private(self, id: u32) -> bool {
        let mask = self.s.get(FLAGS);
        if mask & (1 << id) == 0 {
            return false;
        }
        let s = self.s;
        !self.witnesses().any(|who| {
            who != id
                && mask & (1 << who) != 0
                && s.now.aware(self.a.cell(), s.actor(who).cell()).sees
        })
    }
    fn response(self, origin: u32, target: u32, apology: u32, private: bool) -> (u32, u32) {
        let f = self.s.book.facts;
        let wait = (f.at(apology, 0), 3);
        let Some(i) = (apology + 1..f.n)
            .find(|&i| self.witnessed(i) && f.at(i, 2) == target && f.at(i, 8) == 1 << self.a.id)
        else {
            return wait;
        };
        if !(3..=5).contains(&f.at(i, 9)) || f.at(i, 10) != origin {
            return wait;
        }
        let cue = f.at(i, 0);
        match f.at(i, 6) {
            11 | 12 => (cue, 4),
            2 => (cue, if private { 2 } else { 1 }),
            _ => wait,
        }
    }
    pub(super) fn intention(self) -> [u32; 5] {
        let f = self.s.book.facts;
        let id = self.a.id;
        let Some(i) = (0..f.n)
            .rev()
            .find(|&i| self.witnessed(i) && f.at(i, 2) == id && f.at(i, 5) & (1 << id) != 0)
        else {
            return [NONE; 5];
        };
        let origin = f.at(i, 0);
        let target = f.at(i, 8);
        let expiry = f.at(i, 1) + 60;
        if target.count_ones() != 1 || self.s.turns.tick >= expiry {
            return [NONE; 5];
        }
        let apologized = (i + 1..f.n).find(|&j| {
            self.witnessed(j)
                && f.at(j, 2) == id
                && f.at(j, 6) == 9
                && f.at(j, 13) == 0
                && f.at(j, 8) == target
                && (3..=5).contains(&f.at(j, 9))
                && f.at(j, 10) == origin
        });
        let to = target.trailing_zeros();
        let private = self.private(to);
        let (cue, mode) = match apologized {
            None => (origin, u32::from(!private)),
            Some(j) => self.response(origin, to, j, private),
        };
        [origin, to, expiry, cue, mode]
    }
}
