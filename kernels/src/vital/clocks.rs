//! Fixed-point integration in 1/3600 units. The first rising threshold
//! shares its instant with any coincident completion, alarm or charge.
use super::{Body, Call, Check, Fault, Interval, NONE, REST, URGENT, require};
const SCALE: i64 = 3600;
const CEILING: i64 = 10000 * SCALE;
#[derive(Clone, Copy, Default)]
pub(super) struct Wake {
    pub at: u32,
    pub urgent: u32,
    pub alarm: bool,
    pub done: bool,
    pub reason: u32,
    pub charge: bool,
}
impl Wake {
    pub fn stop(self) -> bool {
        self.done || self.urgent != 0 || self.alarm || self.reason != 0
    }
    pub fn write(self, c: &mut Call) -> Check {
        c.emit([
            self.at,
            self.urgent,
            self.alarm as u32,
            self.done as u32,
            self.reason,
            self.charge as u32,
        ])
    }
}
pub(super) struct Counters([i64; 4]);
fn rates(sleep: bool) -> [i64; 4] {
    [if sleep { -900 } else { 300 }, 250, 360, 125]
}
impl Counters {
    pub fn read(c: &mut Call) -> Check<Self> {
        let mut row = Self([0; 4]);
        for v in &mut row.0 {
            *v = i64::from(c.range(0, 10000)?) * SCALE + i64::from(c.range(0, 3599)?);
            require(*v <= CEILING, Fault::Range)?
        }
        Ok(row)
    }
    pub fn level(&self, j: usize) -> u32 {
        (self.0[j] / SCALE) as u32
    }
    pub fn reduce(&mut self, k: usize, n: u32) {
        self.0[k] = (self.0[k] - i64::from(n) * SCALE).max(0)
    }
    pub fn step(&mut self, seconds: u32, sleep: bool) {
        for (x, rate) in self.0.iter_mut().zip(rates(sleep)) {
            *x = (*x + i64::from(seconds) * rate).clamp(0, CEILING)
        }
    }
    pub fn write(&self, c: &mut Call) -> Check {
        for &x in &self.0 {
            c.emit([(x / SCALE) as u32, (x % SCALE) as u32])?
        }
        Ok(())
    }
    fn wake(&self, sleep: bool, limit: u32) -> (u32, u32) {
        let mut earliest = i64::from(limit);
        let mut rising = 0;
        for (i, rate) in rates(sleep).iter().enumerate() {
            let remaining = i64::from(URGENT) * SCALE - self.0[i];
            if remaining <= 0 || *rate <= 0 {
                continue;
            }
            let seconds = (remaining + rate - 1) / rate;
            if seconds < earliest {
                rising = 0;
                earliest = seconds
            }
            if seconds == earliest {
                rising |= 1 << i
            }
        }
        (earliest as u32, rising)
    }
}
impl Body {
    pub(super) fn next(&self, r: Interval) -> Wake {
        let due = self.stock.due();
        let stop = r
            .action
            .end
            .min(r.alarm)
            .min(r.restriction)
            .min(due.unwrap_or(NONE));
        let (dt, urgent) = self
            .counters
            .wake(r.action.kind == REST, stop.saturating_sub(self.now));
        let at = self.now + dt;
        let reason = if r.restriction == at { r.cause } else { 0 };
        Wake {
            at,
            urgent,
            reason,
            alarm: r.alarm != NONE && at == r.alarm,
            done: at == r.action.end,
            charge: Some(at) == due,
        }
    }
}
