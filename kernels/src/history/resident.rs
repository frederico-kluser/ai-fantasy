//! One lane owns one resident at an inclusive clock cut.
//! The input contains no guessed feelings of other residents.
use crate::rules::{Call, Check, Fault, List, require};

const WINDOW: u32 = 8;
const RECEIPT: u32 = 11;
const PRESSURE: u32 = 10;

fn pair(low: u32, high: u32) -> u64 {
    low as u64 | ((high as u64) << 32)
}

#[derive(Clone, Copy)]
struct Cut {
    owner: u32,
    now: u64,
    until: u64,
    activity: u32,
    traits: List,
}

impl Cut {
    fn read(c: &mut Call) -> Check<Self> {
        let owner = c.next()?;
        let now = pair(c.next()?, c.next()?);
        let until = pair(c.next()?, c.next()?);
        require(now <= until, Fault::Time)?;
        let activity = c.range(0, 6)?;
        let traits = c.table(10)?;
        require(traits.n == 1, Fault::Invalid)?;
        for i in 0..10 {
            require(
                (traits.at(0, i) as i32).unsigned_abs() <= 10000,
                Fault::Range,
            )?;
        }
        Ok(Self {
            owner,
            now,
            until,
            activity,
            traits,
        })
    }

    // The slowest clock reaches its cap in less than 28 days at the lowest rate.
    fn seconds(self) -> u32 {
        (self.until - self.now).min(28 * 86400) as u32
    }

    fn elapsed(self) -> u32 {
        let mut age = self.seconds() * 2;
        if self.activity == 1 {
            age *= 2;
        }
        if self.activity == 2 {
            age /= 2;
        }
        if self.activity == 3 {
            age += self.seconds();
        }
        age
    }

    fn base(self, axis: u32) -> i32 {
        let t = |i| self.traits.at(0, i) as i32;
        let base = match axis {
            0 => 1000 + t(7) / 4 + t(6) / 10,
            1 => 500 - t(7) / 10,
            2 => 500 - t(0) / 10,
            3 => 500 + t(4) / 10,
            _ => 0,
        };
        base.clamp(0, 3000)
    }
}

// Same fixed-point counters as vital/clocks. Saturation also clears the remainder.
fn body(c: &mut Call, cut: Cut) -> Check {
    let counters = c.table(2)?;
    require(counters.n == 4, Fault::Invalid)?;
    for i in 0..4 {
        let points = counters.at(i, 0);
        let rem = counters.at(i, 1);
        let start = points as i64 * 3600 + rem as i64;
        require(start <= 36_000_000 && rem < 3600, Fault::Range)?;
        let rate = match i {
            0 if cut.activity == 1 => -900,
            0 => 300,
            1 => 250,
            2 => 360,
            _ => 125,
        };
        let value = (start + cut.seconds() as i64 * rate).clamp(0, 36_000_000) as u32;
        c.emit([value / 3600, value % 3600])?;
    }
    Ok(())
}

fn received(list: List, i: u32) -> u64 {
    pair(list.at(i, 9), list.at(i, 10))
}

fn unique(list: List, i: u32) -> Check {
    for j in 0..i {
        let same = received(list, j) == received(list, i)
            && list.at(j, 0) == list.at(i, 0)
            && list.at(j, 1) == list.at(i, 1);
        require(!same || list.at(j, 2) != list.at(i, 2), Fault::Duplicate)?;
    }
    Ok(())
}

fn validate(list: List, cut: Cut, incoming: bool) -> Check<u32> {
    require(list.n <= WINDOW, Fault::Capacity)?;
    let mut count = 0;
    for i in 0..list.n {
        let r = |k| list.at(i, k);
        require(r(3) == 1 || (r(3) == 0 && r(4) == 0), Fault::Invalid)?;
        require(r(6) < 12 && r(7) <= 10000 && r(8) <= 10000, Fault::Range)?;
        unique(list, i)?;
        let at = received(list, i);
        if incoming {
            require(at == cut.until, Fault::Time)?;
        } else {
            require(r(2) == cut.owner, Fault::Denied)?;
            require(
                at <= cut.now && (i == 0 || received(list, i - 1) <= at),
                Fault::Time,
            )?;
        }
        count += (r(2) == cut.owner) as u32;
    }
    Ok(count)
}

fn axis_of(signal: u32) -> u32 {
    // The twelve appraisal codes of disposition/affect, four bits per code.
    ((0x9503_2876_4132_u64 >> ((signal & 15) * 4)) & 15) as u32
}

fn impact(cut: Cut, incoming: List, axis: u32) -> i32 {
    let mut delta = 0;
    for i in 0..incoming.n {
        if incoming.at(i, 2) != cut.owner {
            continue;
        }
        let signal = incoming.at(i, 6);
        let force = (incoming.at(i, 7) * incoming.at(i, 8) / 10000) as i32;
        if axis == PRESSURE && signal < 10 {
            delta += if signal < 7 { force / 2 } else { -(force / 2) };
        }
        if axis == axis_of(signal) {
            delta += if matches!(signal, 7 | 8) {
                -force
            } else {
                force
            };
        }
    }
    delta
}

// Two half-seconds per civil second at rest. Segment factors are fixed R07 data.
fn period(axis: u32) -> u32 {
    if axis == 5 {
        return 1800;
    }
    if axis == 9 {
        return 14400;
    }
    if axis == PRESSURE {
        return 172800;
    }
    43200
}

// Four 16-bit constants per register avoid an addressable lookup table in AIR.
fn factor(i: u32) -> i64 {
    const FIRST: u64 = 10000 | (9170 << 16) | (8409 << 32) | (7711 << 48);
    const LAST: u64 = 7071 | (6484 << 16) | (5946 << 32) | (5453 << 48);
    if i >= 8 {
        return 5000;
    }
    let factors = if i < 4 { FIRST } else { LAST };
    ((factors >> ((i & 3) * 16)) & 65535) as i64
}

fn recover(origin: i32, base: i32, age: u32, half: u32) -> i32 {
    let count = age / half;
    if count >= 14 {
        return base;
    }
    let width = half / 8;
    let index = age % half / width;
    let tail = (age % width) as i64;
    let scale = factor(index) * (width as i64 - tail) + factor(index + 1) * tail;
    let divisor = (10000 * width as i64) << count;
    base + (((origin - base) as i64 * scale) / divisor) as i32
}

fn track(c: &mut Call, cut: Cut, previous: List, incoming: List, axis: u32) -> Check<u32> {
    let half = period(axis);
    let base = cut.base(axis);
    let (origin, age) = if previous.n == 0 {
        (base, 0)
    } else {
        (previous.at(axis, 0) as i32, previous.at(axis, 1))
    };
    require(
        (0..=10000).contains(&origin) && age <= half * 14,
        Fault::Range,
    )?;
    let elapsed = (age + cut.elapsed()).min(half * 14);
    let before = recover(origin, base, elapsed, half);
    let level = (before + impact(cut, incoming, axis)).clamp(0, 10000);
    let (point, duration) = if level != before {
        (level, 0)
    } else {
        (origin, elapsed)
    };
    c.emit([point as u32, duration, level as u32, base as u32])?;
    Ok(level as u32)
}

fn feelings(c: &mut Call, cut: Cut, previous: List, incoming: List) -> Check {
    require(matches!(previous.n, 0 | 11), Fault::Invalid)?;
    let mut tense = false;
    for axis in 0..PRESSURE {
        let level = track(c, cut, previous, incoming, axis)?;
        tense |= matches!(axis, 1..=4 | 6..=8) && level >= 5000;
    }
    let pressure = track(c, cut, previous, incoming, PRESSURE)?;
    c.put((tense || pressure >= 3000) as u32 + (pressure >= 7500) as u32)
}

fn remember(c: &mut Call, cut: Cut, past: List, incoming: List, count: u32) -> Check {
    let total = past.n + count;
    let first = total.saturating_sub(WINDOW);
    c.put(total.min(WINDOW))?;
    for i in first..past.n {
        for j in 0..RECEIPT {
            c.put(past.at(i, j))?;
        }
    }
    for i in 0..incoming.n {
        if incoming.at(i, 2) == cut.owner {
            for j in 0..RECEIPT {
                c.put(incoming.at(i, j))?;
            }
        }
    }
    Ok(())
}

pub(super) fn advance(c: &mut Call) -> Check {
    let cut = Cut::read(c)?;
    c.emit([cut.owner, cut.until as u32, (cut.until >> 32) as u32])?;
    body(c, cut)?;
    let previous = c.table(2)?;
    let past = c.table(RECEIPT)?;
    let incoming = c.table(RECEIPT)?;
    validate(past, cut, false)?;
    let count = validate(incoming, cut, true)?;
    if count > 0 && past.n > 0 {
        require(received(past, past.n - 1) < cut.until, Fault::Duplicate)?;
    }
    feelings(c, cut, previous, incoming)?;
    remember(c, cut, past, incoming, count)
}
