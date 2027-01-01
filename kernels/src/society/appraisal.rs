//! FUT-06. Replay one person's receipts. The ten signed contributions per
//! receipt stay on the page and are also the input to recovery.
use crate::{Check, Fault, Page, require};

const DAY: u32 = 86400;
const INPUT: u32 = 16;
const OUTPUT: u32 = 21;
const READING: u32 = 21;
const CAUSE: u32 = 13;

fn header(p: &Page) -> Check {
    require(p.len() >= INPUT, Fault::Invalid)?;
    require(p.get(0) == 1 && p.get(15) == 0, Fault::Invalid)?;
    require(p.get(3) <= 64, Fault::Capacity)?;
    require(p.len() == INPUT + p.get(3) * READING, Fault::Invalid)?;
    require(p.get(4) <= 4, Fault::Range)?;
    for i in 0..10 {
        require(p.get(5 + i) <= 3000, Fault::Range)?;
    }
    Ok(())
}

fn receipt(p: &Page, k: u32) -> u64 {
    p.get(k) as u64 | ((p.get(k + 1) as u64) << 32)
}

fn references(p: &Page, k: u32) -> Check {
    let id = receipt(p, k);
    let exercise = p.get(k + 18);
    require(id != 0, Fault::Invalid)?;
    require(p.get(k + 2) == p.get(1), Fault::Denied)?;
    let mut prior = INPUT;
    while prior < k {
        require(receipt(p, prior) != id, Fault::Duplicate)?;
        require(
            exercise == 0 || p.get(prior + 18) != exercise,
            Fault::Duplicate,
        )?;
        prior += READING;
    }
    let at = p.get(k + 8);
    require(p.get(k + 9) == 0 && at <= p.get(2), Fault::Time)?;
    if k != INPUT {
        let prev = p.get(k - READING + 8);
        require(
            at > prev || (at == prev && id > receipt(p, k - READING)),
            Fault::Time,
        )?;
    }
    Ok(())
}

fn measures(p: &Page, k: u32) -> Check {
    require(p.get(k + 5) <= 11 && p.get(k + 10) <= 19, Fault::Invalid)?;
    require(p.get(k + 6) <= 10000 && p.get(k + 7) <= 10000, Fault::Range)?;
    require((p.get(k + 11) as i32).unsigned_abs() <= 10000, Fault::Range)?;
    for j in 12..18 {
        require(p.get(k + j) <= 10000, Fault::Range)?;
    }
    require(p.get(k + 12) + p.get(k + 13) <= 10000, Fault::Range)
}

fn practice(p: &Page, k: u32) -> Check {
    let signal = p.get(k + 19) as i32;
    let direct = p.get(k + 20);
    require(direct <= 1, Fault::Invalid)?;
    require((signal == 0) == (p.get(k + 18) == 0), Fault::Invalid)?;
    if signal != 0 {
        require(matches!(signal.unsigned_abs(), 5000 | 10000), Fault::Range)?;
        require(
            direct == 1 && p.get(k + 6) >= 10 && p.get(k + 7) == 10000,
            Fault::Denied,
        )?;
    }
    Ok(())
}

// All products are bounded by 10000². Retain each separate truncation.
fn weighted(amount: u32, weight: u32) -> u32 {
    amount * weight / 10000
}

fn directed(signal: u32, strength: u32, positive: u32, opposite: u32, other: u32) -> u32 {
    if signal == positive {
        return strength;
    }
    if signal == opposite {
        return 0u32.wrapping_sub(strength);
    }
    other
}

fn cause(p: &mut Page, k: u32) -> Check {
    let signal = p.get(k + 5);
    let impact = p.get(k + 11) as i32;
    let evidence = weighted(impact.unsigned_abs(), p.get(k + 7));
    let strength = weighted(evidence, p.get(k + 16));
    let gain = if impact > 0 && !matches!(signal, 7 | 8) {
        strength
    } else {
        0
    };
    let loss = if impact < 0 { strength } else { 0 };
    let fear = directed(signal, strength, 0, 7, weighted(strength, p.get(k + 17)));
    let anger = directed(signal, strength, 1, 8, weighted(loss, p.get(k + 13)));
    p.emit([p.get(k), p.get(k + 1), strength])?;
    p.emit([gain, loss, fear, anger])?;
    p.put(strength * u32::from(signal == 3))?;
    p.put(if signal == 10 {
        strength
    } else {
        weighted(strength, p.get(k + 15))
    })?;
    p.put(if signal == 4 {
        strength
    } else {
        weighted(strength, p.get(k + 14))
    })?;
    p.put(if signal == 5 {
        strength
    } else {
        weighted(loss, p.get(k + 12))
    })?;
    p.put(strength * u32::from(signal == 6))?;
    p.put(strength * u32::from(signal == 11))
}

#[derive(Default)]
struct Formation {
    stable: i32,
    trend: i32,
    day: u32,
    first: u32,
    last: u32,
    count: u32,
}

impl Formation {
    fn close(&mut self) {
        // A full elapsed day also guarantees distinct civil days.
        if self.count >= 30 && self.last - self.first >= DAY {
            self.stable =
                (self.stable + if self.trend < 0 { -500 } else { 500 }).clamp(-10000, 10000);
            self.count = 0;
        }
        let decay = (self.trend.unsigned_abs() / 10).max(1) as i32;
        self.trend -= if self.trend < 0 { -decay } else { decay };
        if self.trend.unsigned_abs() < 6000 {
            self.count = 0;
        }
    }

    fn advance(&mut self, at: u32) {
        let day = at / DAY;
        while self.day < day && self.trend != 0 {
            self.close();
            self.day += 1;
        }
        self.day = day;
    }

    fn train(&mut self, at: u32, signal: i32, importance: u32) {
        self.advance(at);
        let rate = (importance / 10) as i32;
        self.trend += (signal - self.trend) * rate / 10000;
        if self.trend.unsigned_abs() < 6000 || (self.trend < 0) != (signal < 0) {
            self.count = 0;
            return;
        }
        if self.count == 0 {
            self.first = at;
        }
        self.last = at;
        self.count += 1;
    }
}

fn personality(p: &mut Page) {
    let mut track = Formation::default();
    for i in 0..p.get(3) {
        let k = INPUT + READING * i;
        if p.get(k + 18) != 0 {
            track.train(p.get(k + 8), p.get(k + 19) as i32, p.get(k + 6));
        }
    }
    track.advance(p.get(2));
    let effective = (track.stable + track.trend * 3000 / 10000).clamp(-10000, 10000);
    p.fill(5, track.stable as u32);
    p.fill(6, track.trend as u32);
    p.fill(7, effective as u32);
    p.fill(8, track.count);
}

// Same half-second periods and eight interpolation segments as PSI-03.
// Pack constants into registers to avoid a device-side lookup table.
fn factor(index: u32) -> i64 {
    const FIRST: u64 = 10000 | (9170 << 16) | (8409 << 32) | (7711 << 48);
    const LAST: u64 = 7071 | (6484 << 16) | (5946 << 32) | (5453 << 48);
    if index >= 8 {
        return 5000;
    }
    let data = if index < 4 { FIRST } else { LAST };
    ((data >> ((index & 3) * 16)) & 65535) as i64
}

struct Track {
    origin: i32,
    base: i32,
    changed: u32,
    half: u32,
}

impl Track {
    fn value(&self, at: u32) -> i32 {
        let elapsed = at - self.changed;
        let age = elapsed.min(7 * self.half) * 2;
        let count = age / self.half;
        if count >= 14 {
            return self.base;
        }
        let width = self.half / 8;
        let index = age % self.half / width;
        let tail = (age % width) as i64;
        let scale = factor(index) * (width as i64 - tail) + factor(index + 1) * tail;
        let divisor = (10000 * width as i64) << count;
        self.base + (((self.origin - self.base) as i64 * scale) / divisor) as i32
    }

    fn apply(&mut self, at: u32, delta: i32) {
        if delta != 0 {
            let before = self.value(at);
            let level = (before + delta).clamp(0, 10000);
            if level != before {
                self.origin = level;
                self.changed = at;
            }
        }
    }
}

fn level(p: &Page, axis: u32) -> u32 {
    let half = match axis {
        5 => 1800,
        9 => 14400,
        _ => 43200,
    };
    let base = p.get(5 + axis) as i32;
    let mut track = Track {
        base,
        origin: base,
        half,
        changed: 0,
    };
    let mut delta = 0;
    let n = p.get(3);
    for i in 0..n {
        let k = INPUT + READING * i;
        let at = p.get(k + 8);
        delta += p.output(OUTPUT + CAUSE * i + 3 + axis) as i32;
        if i + 1 == n || p.get(k + READING + 8) != at {
            track.apply(at, delta);
            delta = 0;
        }
    }
    track.value(p.get(2)) as u32
}

fn reactions(p: &mut Page) {
    let mut tense = false;
    for axis in 0..10 {
        let current = level(p, axis);
        p.fill(11 + axis, current);
        tense |= matches!(axis, 1..=4 | 6..=8) && current >= 5000;
    }
    if p.get(4) == 1 {
        p.fill(4, 1 + u32::from(tense));
    }
    let goal = p.output(13) as i32 + p.output(12) as i32 - p.output(11) as i32;
    let tone = p.output(14) as i32 - p.output(18) as i32 - p.output(7) as i32;
    p.fill(9, (goal / 10).clamp(-1000, 1000) as u32);
    p.fill(10, (tone / 10).clamp(-1000, 1000) as u32);
}

pub fn run(p: &mut Page) -> Check {
    header(p)?;
    p.emit([1, p.get(1), p.get(2), p.get(3)])?;
    for _ in 4..OUTPUT {
        p.put(0)?;
    }
    for i in 0..p.get(3) {
        let k = INPUT + i * READING;
        references(p, k)?;
        measures(p, k)?;
        practice(p, k)?;
        cause(p, k)?;
    }
    personality(p);
    reactions(p);
    Ok(())
}
