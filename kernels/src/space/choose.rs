use super::{
    Grid,
    path::{MASK, PICK, Terrain},
    ray::distance,
    walk::Roster,
};
use crate::rules::{Call, Check, Fault, NONE, require};
use core::sync::atomic::Ordering::Relaxed;
#[derive(Clone, Copy)]
pub(super) enum Goal<'a> {
    Cell(u32),
    Approach(u32),
    Withdraw(u32),
    Exit,
    Private(u32, &'a Roster),
}
impl Goal<'_> {
    fn rank(self, t: Terrain, p: u32, cost: u32) -> u32 {
        let far = |q| distance(t.g.width, p, q);
        let rank = (cost << 12) | p;
        match self {
            Self::Cell(q) if q == p => rank,
            Self::Approach(q) if far(q) == 1 => rank,
            Self::Withdraw(q) if far(q) >= 4 => rank,
            Self::Withdraw(q) => 0x8000_0000 | ((48 - far(q)) << 12) | p,
            Self::Exit if t.exit(p) => rank,
            Self::Private(q, others) if cost <= 6 && far(q) == 1 && others.private(t.g, p, q) => {
                rank
            }
            _ => NONE,
        }
    }
}
impl Terrain {
    #[inline(never)]
    fn best(self, goal: Goal<'_>) -> u32 {
        let r = self.r;
        let mut p = r.lane;
        let mut best = NONE;
        if r.lane == 0 {
            r.put(PICK, NONE)
        }
        while p < self.g.n {
            let key = self.distance(p);
            if key != NONE {
                best = best.min(goal.rank(self, p, key >> 12))
            }
            p += r.width;
        }
        r.sync();
        if best != NONE {
            r.atomic(PICK).fetch_min(best, Relaxed);
        }
        r.sync();
        let chosen = r.get(PICK);
        r.sync();
        if chosen == NONE { NONE } else { chosen & MASK }
    }
    #[inline(never)]
    pub fn find(self, from: u32, goal: Goal<'_>) -> u32 {
        let stop = if let Goal::Cell(p) = goal { p } else { NONE };
        for loose in [false, true] {
            self.search(from, loose, false, stop);
            let found = self.best(goal);
            if found != NONE || matches!(goal, Goal::Withdraw(_) | Goal::Private(..)) {
                return found;
            }
        }
        NONE
    }
}

pub(super) fn navigate(c: &mut Call, g: Grid) -> Check {
    let (a, b) = (g.pos(c)?, g.pos(c)?);
    let op = c.range(0, 3)?;
    let occupied = c.table(1)?;
    require(g.kind(a) < 4, Fault::Range)?;
    let t = Terrain::new(c.team(), g);
    for i in 0..occupied.n {
        let p = occupied.at(i, 0);
        require(p < g.n, Fault::Range)?;
        if p != a {
            t.set(p, true)
        }
    }
    t.r.sync();
    let goal = match op {
        0 => return t.path(c, a, b),
        1 => Goal::Approach(b),
        2 => Goal::Withdraw(b),
        _ => Goal::Exit,
    };
    let found = t.find(a, goal);
    require(found != NONE, Fault::Missing)?;
    if t.r.lane == 0 {
        c.put(found)?
    }
    Ok(())
}
