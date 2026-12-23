//! Exact integer interpolation of the historical eight subintervals.
//! Keep the last level and cumulative recovery age between observations.
use super::*;
const PERIOD: [u32; 11] = [
    43200,
    43200,
    43200,
    43200,
    43200,
    1800,
    43200,
    43200,
    43200,
    14400,
    2 * DAY,
];
const FACTOR: [i64; 9] = [10000, 9170, 8409, 7711, 7071, 6484, 5946, 5453, 5000];
const RATE: [u32; 7] = [2, 4, 1, 3, 2, 2, 2];
const EMOTION: [usize; 12] = [2, 3, 1, 4, 6, 7, 8, 2, 3, 0, 5, 9];
#[derive(Default, Clone, Copy)]
struct Track {
    level: i32,
    base: i32,
    changed: u32,
    age: u32,
    causes: u32,
}
#[derive(Default, Clone, Copy)]
struct Impact {
    delta: i32,
    shift: i32,
    causes: u32,
}
pub(super) fn pressure(level: u32, age: u32) -> u32 {
    Track {
        level: level as i32,
        age,
        ..Track::default()
    }
    .value(2 * DAY) as u32
}
impl Track {
    fn value(self, period: u32) -> i32 {
        let count = self.age / period;
        if count >= 14 {
            return self.base;
        }
        let width = period / 8;
        let k = (self.age % period / width) as usize;
        let tail = i64::from(self.age % width);
        let scale = FACTOR[k] * (i64::from(width) - tail) + FACTOR[k + 1] * tail;
        let denominator = (10000 * i64::from(width)) << count;
        self.base + (i64::from(self.level - self.base) * scale / denominator) as i32
    }
    fn apply(&mut self, period: u32, elapsed: u32, at: u32, e: Impact) {
        self.age = (self.age + elapsed).min(period * 14);
        if e.causes == 0 {
            return;
        }
        let before = self.value(period);
        let level = (before + e.delta).clamp(0, 10000);
        let base = (self.base + e.shift).clamp(0, 3000);
        if level == before && base == self.base {
            return;
        }
        *self = Self {
            level,
            base,
            age: 0,
            changed: at,
            causes: e.causes,
        }
    }
}
impl Impact {
    fn add(&mut self, force: i32, shift: i32, bit: u32) {
        if force == 0 && shift == 0 {
            return;
        }
        self.delta += force;
        self.shift += shift;
        self.causes |= bit
    }
}
fn appraise(event: List, at: u32, offset: u32) -> Check<[Impact; 11]> {
    let mut batch = [Impact::default(); 11];
    require(event.n <= 32 - offset, Fault::Capacity)?;
    for i in 0..event.n {
        let r = |j| event.at(i, j);
        let signal = r(1) as usize;
        let shift = r(4) as i32;
        require(
            r(0) > 0 && signal < 12 && shift.unsigned_abs() <= 3000,
            Fault::Invalid,
        )?;
        require(r(2) <= 10000 && r(3) <= 10000, Fault::Range)?;
        require((r(6) == at || r(6) == NONE) && r(7) == 1, Fault::Invalid)?;
        require(!(0..i).any(|j| event.at(j, 0) == r(0)), Fault::Invalid)?;
        let bit = 1 << (offset + i);
        let magnitude = (r(2) * r(3) / 10000) as i32;
        let sign = if signal == 7 || signal == 8 { -1 } else { 1 };
        batch[EMOTION[signal]].add(sign * magnitude, shift, bit);
        if signal < 10 {
            let pressure = if signal < 7 { magnitude } else { -magnitude };
            batch[10].add(pressure / 2, 0, bit)
        }
    }
    Ok(batch)
}
fn report(c: &mut Call, tracks: &[Track; 11]) -> Check {
    let mut current = [0; 11];
    for i in 0..11 {
        let t = tracks[i];
        current[i] = t.value(PERIOD[i]);
        c.emit([
            t.level as u32,
            t.base as u32,
            t.changed,
            t.age,
            t.causes,
            current[i] as u32,
        ])?
    }
    let overloaded = current[10] >= 7500;
    let tense = current[10] >= 3000 || [1, 2, 3, 4, 6, 7, 8].iter().any(|&i| current[i] >= 5000);
    c.emit([
        u32::from(overloaded),
        u32::from(overloaded) + u32::from(tense),
    ])
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut now = c.next()?;
    let mut tracks = [Track {
        changed: now,
        ..Track::default()
    }; 11];
    for t in &mut tracks[..10] {
        t.base = c.range(0, 3000)? as i32;
        t.level = t.base
    }
    let n = c.range(0, 80)?;
    let mut last = None;
    let mut total = 0;
    for _ in 0..n {
        let at = c.range(now, NONE)?;
        let rate = RATE[c.range(0, 6)? as usize];
        let elapsed = (at - now).saturating_mul(rate).min(28 * DAY);
        let events = c.table(8)?;
        if events.n != 0 {
            require(last != Some(at), Fault::Invalid)?;
            last = Some(at)
        }
        let batch = appraise(events, at, total)?;
        total += events.n;
        for i in 0..11 {
            tracks[i].apply(PERIOD[i], elapsed, at, batch[i])
        }
        now = at
    }
    c.emit([now, last.unwrap_or(NONE)])?;
    report(c, &tracks)
}
