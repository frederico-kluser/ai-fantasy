//! Bounded history. Retain the last observation at or before the left edge
//! so a stall straddling that edge cannot be silently rounded down.

use super::{Cause, Pressure, STALL_US, Sample, WINDOW_US};

const SLOTS: usize = 256;

#[derive(Clone, Copy, Default)]
struct Point {
    at: u64,
    counters: Pressure,
}

pub(super) struct Window {
    history: [Point; SLOTS],
    head: usize,
    len: usize,
}

impl Window {
    pub fn new() -> Self {
        Self {
            history: [Point::default(); SLOTS],
            head: 0,
            len: 0,
        }
    }

    fn at(&self, index: usize) -> Point {
        self.history[(self.head + index) % SLOTS]
    }

    fn trim(&mut self, now: u64) {
        while self.len > 1 && now - self.at(1).at >= WINDOW_US {
            self.head = (self.head + 1) % SLOTS;
            self.len -= 1;
        }
    }

    fn check_delta(&mut self, next: Point) -> Result<(), Cause> {
        let last = self.at(self.len - 1);
        let gap = next.at.checked_sub(last.at).ok_or(Cause::Clock)?;
        if gap == 0 {
            return Err(Cause::Clock);
        }
        if gap > WINDOW_US {
            return Err(Cause::Stale);
        }
        next.counters.since(last.counters)?;
        self.trim(next.at);
        next.counters.since(self.at(0).counters)
    }

    pub fn push(&mut self, now: u64, sample: Sample) -> Result<bool, Cause> {
        let point = Point {
            at: sample.at_us,
            counters: sample.pressure,
        };
        let age = now.checked_sub(point.at).ok_or(Cause::Clock)?;
        if age > WINDOW_US {
            return Err(Cause::Stale);
        }
        if point.counters.oom {
            return Err(Cause::Oom);
        }
        let primed = self.len != 0;
        if primed {
            self.check_delta(point)?;
        }
        if self.len == SLOTS {
            return Err(Cause::Counter);
        }
        self.history[(self.head + self.len) % SLOTS] = point;
        self.len += 1;
        Ok(primed)
    }
}

impl Pressure {
    fn since(self, old: Pressure) -> Result<(), Cause> {
        let system = self
            .system_us
            .checked_sub(old.system_us)
            .ok_or(Cause::Counter)?;
        let group = self
            .group_us
            .checked_sub(old.group_us)
            .ok_or(Cause::Counter)?;
        if system >= STALL_US {
            return Err(Cause::SystemPressure);
        }
        if group >= STALL_US {
            return Err(Cause::GroupPressure);
        }
        Ok(())
    }
}
