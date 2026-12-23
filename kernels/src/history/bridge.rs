//! Two independent summations of the same bounded path support.
//! Integer mass is at most 4^30. No possible path need be materialized.
use crate::rules::{Call, Check, Fault, require};
#[derive(Clone, Copy)]
struct Plan {
    variant: u32,
    total: usize,
    limit: usize,
    care16: bool,
    weighted: bool,
}

impl Plan {
    fn factors(self, day: u32) -> [u64; 4] {
        let rumor = day >= 6 && (self.variant == 0 || day < 16);
        let (a, b) = match (self.weighted, self.variant) {
            (false, _) => (1, 1),
            (true, 2) => (2, 2),
            _ => (if rumor { 1 } else { 3 }, 1),
        };
        let mass = if self.weighted { 4 } else { 2 };
        if (10..=12).contains(&day) {
            let w = if self.weighted { 4 } else { 1 };
            return [w, w, 0, 0];
        }
        if day == 16 && self.care16 {
            return [0, 0, a, b];
        }
        [mass - a, mass - b, a, b]
    }
    #[inline(never)]
    fn forward(self) -> u64 {
        let mut v = [0u64; 56];
        v[0] = 1;
        for day in 1..=30 {
            let [wa, wb, ca, cb] = self.factors(day);
            for count in (0..=self.total).rev() {
                let p = 2 * count;
                let work = v[p] * wa + v[p + 1] * wb;
                let care = if p == 0 {
                    0
                } else {
                    v[p - 2] * ca + v[p - 1] * cb
                };
                let valid = day > 20 || count <= self.limit;
                v[p] = if valid { work } else { 0 };
                v[p + 1] = if valid { care } else { 0 };
            }
        }
        v[2 * self.total] + v[2 * self.total + 1]
    }
    #[inline(never)]
    fn backward(self) -> u64 {
        let mut v = [0u64; 58];
        v[2 * self.total] = 1;
        v[2 * self.total + 1] = 1;
        for day in (1..=30).rev() {
            let [wa, wb, ca, cb] = self.factors(day);
            for count in 0..=self.total {
                let p = 2 * count;
                let work = if day <= 20 && count > self.limit {
                    0
                } else {
                    v[p]
                };
                let care = if day <= 20 && count >= self.limit {
                    0
                } else {
                    v[p + 3]
                };
                v[p] = work * wa + care * ca;
                v[p + 1] = work * wb + care * cb;
            }
        }
        v[0]
    }
}
pub(super) fn check(c: &mut Call) -> Check {
    let p = Plan {
        variant: c.range(0, 2)?,
        total: c.range(0, 27)? as usize,
        limit: 17 - c.range(0, 17)? as usize,
        care16: c.range(0, 1)? != 0,
        weighted: c.range(0, 1)? != 0,
    };
    let mass = p.forward();
    require(mass == p.backward(), Fault::Conflict)?;
    c.emit([mass as u32, (mass >> 32) as u32])
}

fn select(mode: u32, state: &mut u64, left: u32) -> u32 {
    if mode == 1 {
        return 0;
    }
    if mode == 2 {
        return left - 1;
    }
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state % left as u64) as u32
}

pub(super) fn reflect(c: &mut Call) -> Check {
    let days = c.range(1, 3650)?;
    let target = c.range(0, days)?;
    let mode = c.range(0, 2)?;
    let mut remaining = target;
    let mut seed = 0x9e3779b97f4a7c15;
    let mut forced = 0;
    let mut last = false;
    for left in (1..=days).rev() {
        forced += u32::from(remaining == left || remaining == 0);
        last = select(mode, &mut seed, left) < remaining;
        require(
            if last {
                remaining > 0
            } else {
                remaining < left
            },
            Fault::Conflict,
        )?;
        remaining -= u32::from(last)
    }
    c.emit([target - remaining, remaining, forced, u32::from(last)])
}
