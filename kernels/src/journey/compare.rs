//! Paired runs share all public inputs. An intervention must vary
//! exactly one dimension. Compare private support before observing action.
use super::*;
fn axis(a: &Story, b: &Story) -> Check<u32> {
    let (x, y) = (a.cues, b.cues);
    require((0..5).all(|j| x.at(0, j) == y.at(0, j)), Fault::Invalid)?;
    require((1..4).all(|j| x.at(1, j) == y.at(1, j)), Fault::Invalid)?;
    let (p, q) = (a.reports, b.reports);
    require(p.n == q.n, Fault::Invalid)?;
    let mut correction = false;
    for i in 0..p.n {
        let changed = (0..7).any(|j| p.at(i, j) != q.at(i, j));
        if !changed {
            continue;
        }
        require(!correction && p.at(i, 1) != q.at(i, 1), Fault::Invalid)?;
        require(
            p.at(i, 0) == q.at(i, 0) && (3..7).all(|j| p.at(i, j) == q.at(i, j)),
            Fault::Invalid,
        )?;
        let kind = p.at(i, 2) & ((1 << 21) - 1);
        require(
            kind >> 16 & 7 == 4 && q.at(i, 2) & ((1 << 21) - 1) == kind,
            Fault::Invalid,
        )?;
        correction = true
    }
    match (
        x.at(1, 4) != y.at(1, 4),
        x.at(1, 0) != y.at(1, 0),
        correction,
    ) {
        (true, false, false) => Ok(0),
        (false, true, false) => Ok(1),
        (false, false, true) => Ok(2),
        _ => Err(Fault::Invalid),
    }
}
impl Setting {
    pub(super) fn contrast(&self, c: &mut Call, a: &Story, b: &Story) -> Check {
        let kind = axis(a, b)?;
        let mut private = NONE;
        let mut value = NONE;
        let mut choice = NONE;
        let cue = a.memory.at.min(b.memory.at);
        let blind = kind == 0 && cue == NONE;
        let learned = a.memory.at != b.memory.at || a.memory.attachment != b.memory.attachment;
        for (i, &at) in self.cuts.iter().enumerate() {
            let (x, y) = (a.points[i], b.points[i]);
            if learned || x != y {
                private = private.min(at)
            }
            if x.utility != y.utility {
                value = value.min(at)
            }
            if x.task != y.task {
                choice = choice.min(at)
            }
        }
        let early = choice < self.cuts[2] || kind == 2 && private < self.cuts[2];
        let first = if kind == 2 { private } else { cue };
        let changed = a.told != b.told;
        let same = !changed && private == NONE;
        c.emit([
            kind,
            blind as u32,
            first,
            private,
            value,
            choice,
            early as u32,
            same as u32,
            changed as u32,
        ])
    }
}
