//! TEM-05. Exact signed arithmetic. Counter integration is independent of
//! the number of empty seconds and preserves remainders for later advances.
use crate::rules::{Call, Check, Fault, List, NONE, require};
const SAFE: i64 = (1i64 << 53) - 1;
fn safe(n: i64) -> Check<i64> {
    require((-SAFE..=SAFE).contains(&n), Fault::Range)?;
    Ok(n)
}

#[derive(Clone, Copy)]
struct Passive {
    id: u32,
    scale: i64,
    rate: i64,
    min: i64,
    max: i64,
    z: i64,
}
impl Passive {
    fn read(q: List, i: u32) -> Check<Self> {
        let signed = |j| q.at(i, j) as i32 as i64;
        let id = q.at(i, 0);
        let level = signed(1);
        let remainder = q.at(i, 2) as i64;
        let scale = q.at(i, 4) as i64;
        let (min, max) = (signed(5), signed(6));
        require(
            (min..=max).contains(&level) && remainder < scale,
            Fault::Range,
        )?;
        let lower = safe(min * scale)?;
        let upper = safe(max * scale)?;
        let z = safe(level * scale + remainder)?;
        Ok(Self {
            id,
            scale,
            rate: signed(3),
            min: lower,
            max: upper,
            z,
        })
    }
    fn moved(self, delta: u32) -> Check<Self> {
        let change = safe(self.rate * delta as i64)?;
        let z = safe(self.z + change)?.clamp(self.min, self.max);
        Ok(Self { z, ..self })
    }
    fn crossing(self, level: u32, fall: u32) -> Check<Option<i64>> {
        require(fall <= 1, Fault::Invalid)?;
        let limit = level as i32 as i64 * self.scale;
        require((self.min..=self.max).contains(&limit), Fault::Range)?;
        let delta = if fall == 0 {
            limit - self.z
        } else {
            self.z - (limit + self.scale - 1)
        };
        if delta <= 0 || self.rate == 0 || (self.rate < 0) != (fall == 1) {
            return Ok(None);
        }
        let speed = self.rate.abs();
        Ok(Some((delta + speed - 1) / speed))
    }
    fn emit(self, c: &mut Call) -> Check {
        c.emit([
            self.id,
            self.z.div_euclid(self.scale) as u32,
            self.z.rem_euclid(self.scale) as u32,
        ])
    }
}
fn validate(q: List, events: List) -> Check {
    for i in 0..q.n {
        Passive::read(q, i)?;
        require((0..i).all(|j| q.at(i, 0) != q.at(j, 0)), Fault::Duplicate)?;
    }
    for i in 0..events.n {
        require(
            (0..q.n).any(|j| q.at(j, 0) == events.at(i, 0)),
            Fault::Missing,
        )?;
        require(
            (0..i).all(|j| (0..3).any(|k| events.at(i, k) != events.at(j, k))),
            Fault::Duplicate,
        )?;
    }
    Ok(())
}

fn when(x: Passive, item: u32, events: List, start: u32) -> Check<u32> {
    let Some(offset) = x.crossing(events.at(item, 1), events.at(item, 2))? else {
        return Ok(NONE);
    };
    let at = start as i64 + offset;
    Ok(u32::try_from(at).unwrap_or(NONE))
}

/// First crossing after `at`. A step of any length drops the remainder of a
/// full level. Without a step, the counter still falls from where it was read.
fn upcoming(q: List, events: List, at: u32, step: Option<u32>) -> Check<u32> {
    let mut first = NONE;
    for i in 0..q.n {
        let x = Passive::read(q, i)?;
        let x = step.map_or(Ok(x), |delta| x.moved(delta))?;
        for j in 0..events.n {
            if x.id == events.at(j, 0) {
                first = first.min(when(x, j, events, at)?)
            }
        }
    }
    Ok(first)
}

fn crossings(c: &mut Call, q: List, events: List, from: u32, to: u32) -> Check {
    let mut found = [(0u32, 0i32, 0u32); 85];
    let mut n = 0;
    for j in 0..events.n {
        let id = events.at(j, 0);
        let i = (0..q.n).find(|&i| q.at(i, 0) == id).ok_or(Fault::Missing)?;
        if when(Passive::read(q, i)?, j, events, from)? == to {
            found[n] = (id, events.at(j, 1) as i32, events.at(j, 2));
            n += 1;
        }
    }
    c.put(n as u32)?;
    for _ in 0..n {
        let j = (0..n).min_by_key(|&j| found[j]).ok_or(Fault::Missing)?;
        let (id, level, side) = found[j];
        c.emit([id, level as u32, side])?;
        found[j] = (NONE, i32::MAX, NONE)
    }
    Ok(())
}

fn publish(c: &mut Call, q: List, until: u32, paused: bool) -> Check {
    let mut next = 0u64;
    for _ in 0..q.n {
        let i = (0..q.n)
            .filter(|&i| q.at(i, 0) as u64 >= next)
            .min_by_key(|&i| q.at(i, 0))
            .ok_or(Fault::Missing)?;
        let x = Passive::read(q, i)?;
        next = x.id as u64 + 1;
        if paused {
            x.emit(c)?
        } else {
            x.moved(until)?.emit(c)?
        }
    }
    Ok(())
}

pub(super) fn apply(c: &mut Call) -> Check {
    let now = c.range(0, NONE - 1)?;
    let target = c.range(0, NONE - 1)?;
    require(target >= now, Fault::Time)?;
    let paused = c.range(0, 1)? != 0;
    let q = c.table(7)?;
    let events = c.table(3)?;
    validate(q, events)?;
    let wake = upcoming(q, events, now, None)?;
    let stop = if paused { now } else { target.min(wake) };
    let reason = if paused { 2 } else { u32::from(stop < target) };
    let next = if paused {
        wake
    } else {
        upcoming(q, events, stop, Some(stop - now))?
    };
    c.emit([stop, reason, next])?;
    publish(c, q, stop - now, paused)?;
    crossings(c, q, events, now, stop)
}
