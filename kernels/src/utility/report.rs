//! Follow up to eight accessible report references. An explicit
//! delivery and a group utterance do not prove the same audience.
use super::{Context, Grade, ROOT};
use crate::rules::NONE;

impl Context {
    fn known(&self, i: u32) -> bool {
        i != NONE && self.s.details(self.s.known(self.a.id, i))
    }
    pub(super) fn origin(&self, mut i: u32) -> u32 {
        let f = self.s.book.facts;
        if !self.known(i) {
            return NONE;
        }
        for _ in 0..8 {
            if f.at(i, 1) == NONE || f.at(i, 6) != 3 || !(3..=5).contains(&f.at(i, 9)) {
                break;
            }
            let parent = self.s.book.index(f.at(i, 10));
            if parent >= i || !self.known(parent) {
                break;
            }
            i = parent
        }
        f.at(i, 0)
    }
    fn root(&self, key: u32) -> u32 {
        let i = self.s.book.index(key);
        if i == NONE {
            NONE
        } else {
            self.s.get(ROOT + i)
        }
    }
}
impl Grade<'_> {
    fn sent(&self, i: u32, root: u32) -> bool {
        let s = self.ctx.s;
        let f = |k| s.book.facts.at(i, k);
        f(1) != NONE
            && f(2) == self.ctx.a.id
            && f(6) == 3
            && f(8) != NONE
            && f(13) == self.l.lie as u32
            && f(16) == self.l.blamed
            && s.turns.tick.saturating_sub(f(1)) <= 48
            && (3..=5).contains(&f(9))
            && self.ctx.root(f(10)) == root
    }
    pub(super) fn progress(&self) -> [u32; 4] {
        let empty = [NONE, 0, 0, 0];
        if self.l.act != 3 || !(3..=5).contains(&self.l.topic.kind) {
            return empty;
        }
        let root = self.ctx.root(self.l.topic.arg);
        if root == NONE {
            return empty;
        }
        let s = self.ctx.s;
        let t = s.book.facts;
        let mut confirmed = 0;
        for i in (0..t.n).rev() {
            if t.at(i, 0) < s.turns.start {
                break;
            }
            if self.sent(i, root) {
                confirmed |= t.at(i, 8)
            }
        }
        let n = self.listeners.count_ones();
        let informed = (self.listeners & confirmed).count_ones();
        let penalty = -(900 * informed as i32) / (n.max(1) as i32);
        [root, n, informed, penalty as u32]
    }
}
