//! A resident counts a known origin once. Anonymous echoes collapse by
//! version and cannot add weight to the same version with a named source.
use super::*;
#[derive(Default, Clone, Copy)]
pub(super) struct Vote {
    pub version: u32,
    pub origin: u32,
    pub speaker: u32,
    pub at: u32,
    pub own: bool,
    pub strength: u32,
}
impl Vote {
    pub fn weigh(&mut self, fidelity: u32, trust: i32) -> Check {
        require(
            fidelity <= 10000 && trust.unsigned_abs() <= 10000,
            Fault::Range,
        )?;
        let credibility = (6500 + trust / 4) as u32;
        self.strength = if self.own {
            fidelity
        } else {
            fidelity * credibility / 10000
        };
        Ok(())
    }
    fn same(self, other: Self) -> bool {
        self.origin == other.origin && (self.origin != NONE || self.version == other.version)
    }
}
const VOTES: usize = 36;
pub(super) struct Review {
    slots: [Vote; VOTES],
    n: usize,
    own: bool,
}
impl Review {
    pub fn new() -> Self {
        Self {
            slots: [Vote::default(); VOTES],
            n: 0,
            own: false,
        }
    }
    pub fn consider(&mut self, r: Vote) -> Check {
        if r.own {
            self.n = 1;
            self.slots[0] = r;
            self.own = true;
            return Ok(());
        }
        if self.own {
            return Ok(());
        }
        if let Some(prior) = self.slots[..self.n].iter_mut().find(|v| v.same(r)) {
            if prior.version != r.version || prior.strength < r.strength {
                *prior = r
            }
        } else {
            require(self.n < VOTES, Fault::Capacity)?;
            self.slots[self.n] = r;
            self.n += 1
        }
        Ok(())
    }
    fn independent(&self) -> u64 {
        let all = &self.slots[..self.n];
        let mut mask = 0;
        for (i, r) in all.iter().enumerate() {
            let hidden = r.origin == NONE
                && all
                    .iter()
                    .any(|v| v.origin != NONE && v.version == r.version);
            if !hidden {
                mask |= 1 << i
            }
        }
        mask
    }
    fn groups(&self, mask: u64) -> ([Group; 16], usize) {
        let mut out = [Group::default(); 16];
        let mut n = 0;
        for i in indices(mask) {
            let v = self.slots[i as usize];
            let idx = out[..n]
                .iter()
                .position(|g| g.version == v.version)
                .unwrap_or(n);
            n = n.max(idx + 1);
            out[idx].version = v.version;
            out[idx].sum += v.strength;
            out[idx].votes |= 1 << i
        }
        for i in 1..n {
            let mut j = i;
            while j > 0 && out[j].key() < out[j - 1].key() {
                out.swap(j, j - 1);
                j -= 1
            }
        }
        (out, n)
    }
    #[cfg(feature = "journey")]
    pub fn prediction(&self, wanted: u32) -> Check<(u32, u32)> {
        let votes = self.independent();
        require((1..=16).contains(&votes.count_ones()), Fault::Denied)?;
        let (groups, n) = self.groups(votes);
        let accepted = if diagnosis(&groups, n) == 0 {
            groups[0].version
        } else {
            NONE
        };
        let hit = indices(votes)
            .filter(|&i| self.slots[i as usize].version == wanted)
            .count() as u32;
        Ok((accepted, hit * 10000 / votes.count_ones()))
    }
    pub fn write(&self, c: &mut Call) -> Check {
        let mask = self.independent();
        if mask.count_ones() > 16 {
            return c.emit([NONE, 5, 0]);
        }
        let (groups, n) = self.groups(mask);
        let reason = diagnosis(&groups, n);
        let result = if reason == 0 { groups[0].version } else { NONE };
        c.emit([result, reason, n as u32])?;
        for g in &groups[..n] {
            c.emit([g.version, g.sum, g.votes.count_ones()])?;
            let mut bits = g.votes;
            while bits != 0 {
                let i = indices(bits)
                    .min_by_key(|&j| self.slots[j as usize].origin.wrapping_add(1))
                    .ok_or(Fault::Missing)?;
                let v = self.slots[i as usize];
                c.emit([u32::from(!v.own), v.origin, v.speaker, v.at, v.strength])?;
                bits &= !(1 << i)
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Default)]
struct Group {
    version: u32,
    sum: u32,
    votes: u64,
}
impl Group {
    fn key(self) -> (u32, u32) {
        (NONE - self.sum, self.version)
    }
}
fn diagnosis(g: &[Group; 16], n: usize) -> u32 {
    if n == 0 {
        return 2;
    }
    let lead = g[0].sum - g[1].sum;
    if lead == 0 {
        1
    } else if g[0].sum < 3000 {
        3
    } else if lead < 1000 {
        4
    } else {
        0
    }
}
#[cfg(feature = "mind")]
pub(super) fn run(c: &mut Call) -> Check {
    let l = c.table(7)?;
    let mut review = Review::new();
    for i in 0..l.n {
        let r = |k| l.at(i, k);
        require(r(0) != NONE && r(3) <= 1, Fault::Invalid)?;
        let mut v = Vote {
            version: r(0),
            origin: r(1),
            speaker: r(2),
            own: r(3) != 0,
            at: r(4),
            strength: 0,
        };
        v.weigh(r(5), r(6) as i32)?;
        review.consider(v)?
    }
    review.write(c)
}
