//! Emit the exact stage used by Begin, including the opening draws and
//! one private view of each known fact per witness. Drafts stay internal.
use super::{Forge, graph::FACTS};
use crate::{
    people::WORDS,
    rules::{Call, Check, NONE},
};
impl Forge {
    #[inline(never)]
    pub(super) fn scene(&self, c: &mut Call) -> Check {
        let start = c.reserve(1)?;
        self.setting.context(c)?;
        c.emit([
            0,
            0,
            self.facts,
            self.setting.player,
            self.setting.manual,
            0,
            NONE,
            0,
            0,
            0,
            0,
            1,
        ])?;
        let rng = c.reserve(33)?;
        self.streams.publish(c, rng);
        let n = self.people.n;
        c.emit([0, 0, (1 << n) - 1, n])?;
        for id in 0..n {
            let actor = self.people.actor(id);
            for i in 0..WORDS {
                c.put(actor.get(i) as u32)?
            }
        }
        self.emit_history(c)?;
        self.memories(c)?;
        // No evidence, debts, bands, walking orders, applied history or pledges.
        c.emit([0; 6])?;
        self.associations(c)?;
        c.put(0)?; // No crystallized traits yet.
        let end = c.reserve(0)?;
        c.fill(start, end - start - 1);
        c.put(0) // No inactive cast on opening.
    }
    #[inline(never)]
    fn emit_history(&self, c: &mut Call) -> Check {
        c.put(self.facts)?;
        for f in 0..self.facts {
            let k = FACTS + 8 * f;
            c.emit([
                f,
                NONE,
                self.load(k + 2),
                NONE,
                self.load(k + 4),
                self.load(k + 5),
                self.load(k + 1),
                self.load(k + 3),
            ])?;
            c.emit([0; 9])?
        }
        Ok(())
    }
    #[inline(never)]
    fn memories(&self, c: &mut Call) -> Check {
        let count = c.reserve(1)?;
        let mut known = 0;
        for owner in 0..self.people.n {
            for f in 0..self.facts {
                let importance = self.importance(owner, FACTS + f * 8);
                if importance != NONE {
                    c.emit([owner, f, 0, 8000, 8000, importance, NONE, NONE, 0, 0, 0, 0])?;
                    known += 1
                }
            }
        }
        c.fill(count, known);
        Ok(())
    }
    fn importance(&self, owner: u32, k: u32) -> u32 {
        if self.load(k + 2) == owner {
            self.load(k + 6)
        } else if self.load(k + 3) == owner {
            self.load(k + 7)
        } else {
            NONE
        }
    }
    fn associations(&self, c: &mut Call) -> Check {
        let count = c.reserve(1)?;
        let mut total = 0;
        for id in 0..self.people.n {
            let start = 44 * id + 37;
            let n = self.load(start);
            for j in 0..n {
                let k = start + 1 + 2 * j;
                c.emit([id, 0, self.load(k), self.load(k + 1)])?
            }
            total += n
        }
        c.fill(count, total);
        Ok(())
    }
}
