//! Dial's algorithm with one CTA and three cyclic frontiers. The key
//! is (cost, first step). A better first step at equal cost never
//! requires a requeue because all incoming edge weights are positive.
use super::{Grid, page::Page};
use crate::device::Row;
use crate::rules::{Call, Check, Fault, NONE, require};
use core::sync::atomic::Ordering::Relaxed;

const SIZE: u32 = 48 * 48;
const LAND: u32 = 0;
const COST: u32 = LAND + SIZE;
const FRONT: u32 = COST + SIZE;
const COUNT: u32 = FRONT + 3 * SIZE;
pub(super) const PICK: u32 = COUNT + 3;
pub(super) const MASK: u32 = 4095;
const TAKEN: u32 = 8;
#[derive(Clone, Copy)]
pub(super) struct Terrain {
    pub r: Page,
    pub g: Grid,
}

fn edges(g: Grid, cell: u32) -> u32 {
    let x = (cell % g.width) as i32;
    let mut bits = 0;
    for k in 0..9 {
        let dx = k % 3 - 1;
        let dy = (k / 3 - 1) * g.width as i32;
        let p = cell as i32 + dx + dy;
        if k == 4 || !(0..g.width as i32).contains(&(x + dx)) || !(0..g.n as i32).contains(&p) {
            continue;
        }
        if g.kind(p as u32) < 4
            && g.kind((cell as i32 + dx) as u32) < 4
            && g.kind((cell as i32 + dy) as u32) < 4
        {
            bits |= 1 << k
        }
    }
    bits
}

impl Terrain {
    #[inline(never)]
    pub fn new(r: Row, g: Grid) -> Self {
        let r = Page(r);
        let mut cell = r.lane;
        while cell < g.n {
            let v = g.cell(cell);
            let ticks = if v & 7 < 4 { 1 + (v & 1) } else { 0 };
            let exit = (v & 8) >> 1;
            r.put(LAND + cell, ticks | exit | (edges(g, cell) << 8));
            cell += r.width
        }
        r.sync();
        Self { r, g }
    }
    pub fn distance(self, p: u32) -> u32 {
        self.r.get(COST + p)
    }
    pub fn free(self, p: u32) -> bool {
        let bits = self.r.get(LAND + p);
        bits & TAKEN == 0 && bits & 3 != 0
    }
    pub fn exit(self, p: u32) -> bool {
        self.r.get(LAND + p) & 4 != 0
    }
    pub fn ticks(self, p: u32) -> u32 {
        self.r.get(LAND + p) & 3
    }
    pub fn set(self, p: u32, taken: bool) {
        if self.r.lane == 0 {
            let v = self.r.get(LAND + p) & !TAKEN;
            self.r.put(LAND + p, v | if taken { TAKEN } else { 0 })
        }
    }

    fn reset(self, source: u32) {
        let r = self.r;
        let mut p = r.lane;
        r.sync();
        while p < self.g.n {
            r.put(COST + p, if p == source { source } else { NONE });
            p += r.width;
        }
        if r.lane == 0 {
            r.put(COUNT, 1);
            r.put(COUNT + 1, 0);
            r.put(COUNT + 2, 0);
            r.put(FRONT, source);
        }
        r.sync()
    }

    #[inline(never)]
    pub fn search(self, source: u32, loose: bool, reverse: bool, stop: u32) {
        let r = self.r;
        self.reset(source);
        for level in 0..2 * self.g.n {
            let bucket = level % 3;
            let n = r.get(COUNT + bucket);
            if n == 0 && r.get(COUNT + (level + 1) % 3) == 0 && r.get(COUNT + (level + 2) % 3) == 0
            {
                break;
            }
            if stop != NONE && self.distance(stop) >> 12 <= level {
                break;
            }
            // No one starts relaxing before every lane has read the counts.
            r.sync();
            let mut k = r.lane;
            while k < n {
                let p = r.get(FRONT + bucket * SIZE + k);
                self.expand(p, level, loose, reverse);
                k += r.width;
            }
            // Only future buckets are written by expand.
            if r.lane == 0 {
                r.put(COUNT + bucket, 0)
            }
            r.sync();
        }
        r.sync()
    }

    fn expand(self, p: u32, level: u32, loose: bool, reverse: bool) {
        let prior = self.r.atomic(COST + p).load(Relaxed);
        if prior >> 12 != level {
            return;
        }
        let flags = self.r.get(LAND + p);
        let mut edges = flags >> 8;
        while edges != 0 {
            let k = edges.trailing_zeros() as i32;
            edges &= edges - 1;
            let q = (p as i32 + (k / 3 - 1) * self.g.width as i32 + k % 3 - 1) as u32;
            let land = self.r.get(LAND + q);
            if !loose && land & TAKEN != 0 {
                continue;
            }
            let step = if reverse { flags } else { land } & 3;
            let first = if reverse {
                p
            } else if level == 0 {
                q
            } else {
                prior & MASK
            };
            self.relax(q, level + step, first)
        }
    }

    fn relax(self, q: u32, cost: u32, first: u32) {
        let old = self
            .r
            .atomic(COST + q)
            .fetch_min((cost << 12) | first, Relaxed);
        if old >> 12 > cost {
            // Exactly one successful insertion per (cell,cost). Different
            // costs sharing a bucket are at least three levels apart.
            let b = cost % 3;
            let n = self.r.atomic(COUNT + b).fetch_add(1, Relaxed);
            assert!(n < SIZE);
            self.r.put(FRONT + b * SIZE + n, q)
        }
    }

    pub fn path(self, c: &mut Call, from: u32, to: u32) -> Check {
        require(self.free(to), Fault::Missing)?;
        self.search(to, false, true, from);
        require(self.distance(from) != NONE, Fault::Missing)?;
        if self.r.lane != 0 {
            return Ok(());
        }
        let n = self.path_len(from, to)?;
        c.put(n)?;
        let mut p = from;
        for _ in 0..n {
            p = self.distance(p) & MASK;
            c.put(p)?;
        }
        Ok(())
    }
    fn path_len(self, mut p: u32, to: u32) -> Check<u32> {
        for i in 0..self.g.n {
            if p == to {
                return Ok(i);
            }
            p = self.distance(p) & MASK;
            require(p < self.g.n, Fault::Conflict)?
        }
        Err(Fault::Cycle)
    }
}
