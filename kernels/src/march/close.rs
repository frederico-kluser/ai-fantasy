//! Keep IDs stable on departure. The old roster is returned in ID order
//! with campaign fields only for those who left. The mask separates them.
use super::{Call, Check, Ending, campaign};
impl Ending {
    fn keep(&self, j: u32) -> bool {
        !self.involved(j) && !self.expired(j)
    }
    fn matched(&self, j: u32) -> bool {
        let b = self.s.book.bands;
        let d = self.s.book.debts;
        (0..d.n).any(|i| d.at(i, 0) == b.at(j, 1) && d.at(i, 2) == b.at(j, 0) && self.keep(i))
    }
    fn walkers(&self, c: &mut Call) -> Check {
        let at = c.reserve(1)?;
        let mut n = 0;
        let s = self.s;
        for id in s.ids() {
            let slot = 9600 + 3 * id;
            let kind = s.get(slot);
            if kind != 0 && self.gone & (1 << id) == 0 {
                c.emit([id, kind - 1, s.get(slot + 1), s.get(slot + 2)])?;
                n += 1
            }
        }
        c.fill(at, n);
        Ok(())
    }
    pub(super) fn publish(&self, c: &mut Call) -> Check {
        let s = self.s;
        let t = s.turns;
        let live = s.live & !self.gone;
        let end = if live.count_ones() <= 1 {
            1
        } else {
            2 * (t.quiet >= 60) as u32
        };
        c.emit([t.tick + 1, live, t.leaving & !self.gone, t.goals, end])?;
        s.publish(c)?;
        self.walkers(c)?;
        campaign::owned(c, s.book.debts, 8, |i| self.keep(i))?;
        let changed = self.gone != 0 || (0..s.book.debts.n).any(|i| self.expired(i));
        campaign::owned(c, s.book.bands, 3, |i| !changed || self.matched(i))
    }
}
