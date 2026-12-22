//! Fail-closed admission and supervision. This state machine never allocates,
//! consults a clock, accesses the driver, or mutates simulation state.

mod budget;
mod model;
mod pressure;

pub use model::*;
use pressure::Window;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Active,
    Draining,
}

/// Sole owner of an attempt's admission state. Store every returned event
/// before issuing another command. After a stop, reap the isolated worker
/// and explicitly acknowledge its release before requesting another start.
pub struct Monitor {
    phase: Phase,
    attempt: u64,
    confirmed: u64,
    observed: Option<u64>,
    promised: Footprint,
    window: Window,
}

impl Monitor {
    /// Begin without admission at the last known durable revision.
    #[must_use]
    pub fn new(confirmed: u64) -> Self {
        Self {
            phase: Phase::Idle,
            attempt: 0,
            confirmed,
            observed: None,
            promised: Footprint::default(),
            window: Window::new(),
        }
    }

    /// Process a single monotonic tick. Missing telemetry cancels immediately.
    /// Elapsed time is in microseconds, from the same origin as the sample.
    #[must_use]
    pub fn step(&mut self, now: u64, sample: Option<Sample>, order: Order) -> Event {
        let decision = self.evaluate(now, sample, order).unwrap_or_else(|d| d);
        if matches!(decision, Decision::Interrupt(_) | Decision::Retreat(_)) {
            if self.phase == Phase::Active {
                self.phase = Phase::Draining;
            }
            self.window = Window::new();
        }
        self.observed = Some(self.observed.unwrap_or(0).max(now));
        Event {
            at_us: now,
            attempt: self.attempt,
            confirmed: self.confirmed,
            decision,
        }
    }

    /// Acknowledge release only after the owning supervisor verified termination.
    /// A subsequent attempt needs new readings and an explicit start.
    ///
    /// # Errors
    ///
    /// Returns `Cause::Order` for a live worker or an unrelated attempt.
    pub fn released(&mut self, attempt: u64) -> Result<(), Cause> {
        if self.phase != Phase::Draining || self.attempt != attempt {
            return Err(Cause::Order);
        }
        self.phase = Phase::Idle;
        self.window = Window::new();
        self.promised = Footprint::default();
        Ok(())
    }

    fn evaluate(
        &mut self,
        now: u64,
        reading: Option<Sample>,
        order: Order,
    ) -> Result<Decision, Decision> {
        let sample = reading.ok_or(Decision::Interrupt(Cause::Missing))?;
        self.clock(now, sample.at_us)?;
        let ready = self.window.push(now, sample).map_err(Decision::Interrupt)?;
        budget::check(sample, self.promised)?;
        if self.phase == Phase::Draining {
            return Ok(Decision::Refuse(Cause::Release));
        }
        if !ready && order != Order::Observe {
            return Ok(Decision::Refuse(Cause::Baseline));
        }
        match (self.phase, order) {
            (Phase::Idle, Order::Observe) => Ok(Decision::Idle),
            (Phase::Idle, Order::Begin(demand)) => self.begin(sample, demand),
            (Phase::Active, command) => self.active(sample, command),
            _ => Ok(Decision::Refuse(Cause::Order)),
        }
    }

    fn clock(&self, now: u64, sampled: u64) -> Result<(), Decision> {
        let Some(last) = self.observed else {
            return Ok(());
        };
        if sampled < last {
            return Err(Decision::Interrupt(Cause::Clock));
        }
        let elapsed = now
            .checked_sub(last)
            .ok_or(Decision::Interrupt(Cause::Clock))?;
        if self.phase == Phase::Active && elapsed > WINDOW_US {
            return Err(Decision::Interrupt(Cause::Stale));
        }
        Ok(())
    }

    fn begin(&mut self, sample: Sample, demand: Footprint) -> Result<Decision, Decision> {
        demand.validate()?;
        budget::check(sample, demand)?;
        self.attempt = self
            .attempt
            .checked_add(1)
            .ok_or(Decision::Interrupt(Cause::Overflow))?;
        self.promised = demand;
        self.phase = Phase::Active;
        Ok(Decision::Admit)
    }

    fn active(&mut self, sample: Sample, order: Order) -> Result<Decision, Decision> {
        match order {
            Order::Observe => Ok(Decision::Monitor),
            Order::Grow(id, demand) if id == self.attempt => {
                demand.validate()?;
                let peak = self.promised.add(demand)?;
                budget::check(sample, peak)?;
                self.promised = peak;
                Ok(Decision::Reserve)
            }
            Order::Confirm(id, revision) if id == self.attempt && revision > self.confirmed => {
                self.confirmed = revision;
                Ok(Decision::Confirm)
            }
            Order::Pause(id) if id == self.attempt => Ok(Decision::Retreat(Cause::Requested)),
            _ => Ok(Decision::Refuse(Cause::Order)),
        }
    }
}
