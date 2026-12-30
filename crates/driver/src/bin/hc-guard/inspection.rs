//! Supervise a single profile request. Never emit a reply before release.

use super::{Cause, Decision, Event, Failure, Injection, Lab, Order, PEAK};
use crate::inspect::{Loader, Probe};
use hermeneutic_driver::device::link::Receipt;

type Pending = (Event, Result<Profile, Error>);
use hermeneutic_driver::device::{Error, LocalId, Profile};

// A legacy job still has a single budget of 24 samples. A program
// gets an independent JIT budget at each grant and a bounded execution
// window after its last allocation. No unused time is carried forward.
struct LoadWindow {
    left: usize,
    remaining: usize,
    advance: usize,
}
impl LoadWindow {
    fn new(count: usize) -> Self {
        Self {
            left: 24,
            remaining: if count > 1 { count } else { 0 },
            advance: 0,
        }
    }
    // A request that is already here at the limit still needs a new reading.
    // The next step pays for it, so no step and no program gains a sample.
    fn poll(&mut self, arrived: impl FnOnce() -> bool) -> bool {
        if self.left == 0 {
            self.advance = usize::from(self.remaining > 0 && arrived());
            return self.advance > 0;
        }
        self.left -= 1;
        true
    }
    fn granted(&mut self) {
        if self.remaining > 0 {
            self.remaining -= 1;
            let budget = if self.remaining == 0 { 72 } else { 24 };
            self.left = budget - std::mem::take(&mut self.advance);
        }
    }
}
impl Lab {
    pub(crate) fn inspect(
        &mut self,
        host: &mut impl Probe,
        id: LocalId,
    ) -> Result<Profile, Failure> {
        let (last, reply) = self.preflight(host, id)?;
        self.finish(host, last, reply)
    }

    fn preflight(&mut self, host: &mut impl Probe, id: LocalId) -> Result<Pending, Failure> {
        let baseline = self.poll(host, Order::Observe, Injection::Actual);
        if baseline.decision != Decision::Idle {
            return Err(Failure::Gate(baseline.decision));
        }
        let start = self.poll(host, Order::Begin(self.peak), Injection::Actual);
        if start.decision != Decision::Admit {
            return Err(Failure::Gate(start.decision));
        }
        host.spawn(start.attempt)?;
        let ready = self.check(host, start)?;
        if let Err(error) = host.request(id) {
            return self.interrupt(host, ready, Failure::Device(error));
        }
        self.wait_profile(host, ready)
    }

    fn check(&mut self, host: &mut impl Probe, last: Event) -> Result<Event, Failure> {
        let event = self.poll(host, Order::Observe, Injection::Actual);
        if event.decision != Decision::Monitor {
            self.stop(host, last.at_us, event)?;
            return Err(Failure::Gate(event.decision));
        }
        Ok(event)
    }

    fn wait_profile(&mut self, host: &mut impl Probe, mut last: Event) -> Result<Pending, Failure> {
        // Keep the entire run inside the 64 records preallocated in Lab.
        for tick in 0..=24 {
            if tick != 0 {
                last = self.check(host, last)?;
            }
            if let Some(reply) = host.reply() {
                return Ok((last, reply));
            }
        }
        self.interrupt(host, last, Failure::Late)
    }

    pub(crate) fn admitted(
        &mut self,
        host: &mut impl Probe,
        id: LocalId,
    ) -> Result<(Event, Profile), Failure> {
        let (last, reply) = self.preflight(host, id)?;
        let profile = match reply {
            Ok(value) => value,
            Err(error) => {
                self.close(host, last)?;
                return Err(Failure::Device(error));
            }
        };
        let ready = self.check(host, last)?;
        if self.available(&profile) < PEAK.device + 2 * super::GIB {
            return self.interrupt(host, ready, Failure::Device(Error::Memory));
        }
        Ok((ready, profile))
    }

    pub(crate) fn load(
        &mut self,
        host: &mut impl Loader,
        id: LocalId,
    ) -> Result<(Profile, Receipt), Failure> {
        let (ready, profile) = self.admitted(host, id)?;
        if let Err(error) = host.activate() {
            return self.interrupt(host, ready, Failure::Device(error));
        }
        self.wait_module(host, ready, profile)
    }

    fn wait_module(
        &mut self,
        host: &mut impl Loader,
        mut last: Event,
        profile: Profile,
    ) -> Result<(Profile, Receipt), Failure> {
        let mut window = LoadWindow::new(host.permits());
        loop {
            // Read once after each accepted observation, including the last.
            if let Some(result) = host.loaded() {
                self.replied = Some(host.now_us());
                self.finish(host, last, Ok(profile))?;
                return result
                    .map(|receipt| (profile, receipt))
                    .map_err(Failure::Module);
            }
            if !window.poll(|| host.arrived()) {
                return self.interrupt(host, last, Failure::Late);
            }
            let request = host.pending();
            last = self.check(host, last)?;
            if self.available(&profile) < PEAK.device + 2 * super::GIB {
                return self.interrupt(host, last, Failure::Device(Error::Memory));
            }
            if let Some(request) = request {
                self.grant(host, last, request)?;
                window.granted();
            }
        }
    }

    fn grant(&mut self, host: &mut impl Loader, last: Event, request: u64) -> Result<(), Failure> {
        if let Err(error) = host.permit() {
            return self.interrupt(host, last, Failure::Device(error));
        }
        self.permits.push(super::Permit {
            step: host.step(self.permits.len()),
            request,
            sample: last.at_us,
            grant: host.now_us(),
        });
        Ok(())
    }

    fn interrupt<T>(
        &mut self,
        host: &mut impl Probe,
        last: Event,
        failure: Failure,
    ) -> Result<T, Failure> {
        // No new sensor wait on a broken pipe or an unresponsive driver.
        let event = self.gate.step(last.at_us, None, Order::Observe);
        self.records.push(super::Record {
            fault: Injection::Actual,
            actual: Err(super::Sensor::Worker),
            event,
            timing: None,
        });
        let timing = host.stop(last.attempt, true)?;
        self.records.last_mut().ok_or(Failure::Unexpected)?.timing = Some(timing);
        if !timing.timely(last.at_us, last.at_us) {
            return Err(Failure::Late);
        }
        Err(failure)
    }

    fn finish(
        &mut self,
        host: &mut impl Probe,
        last: Event,
        reply: Result<Profile, Error>,
    ) -> Result<Profile, Failure> {
        self.close(host, last)?;
        let profile = reply.map_err(Failure::Device)?;
        if self.available(&profile) < PEAK.device + 2 * super::GIB {
            return Err(Failure::Device(Error::Memory));
        }
        Ok(profile)
    }

    fn close(&mut self, host: &mut impl Probe, last: Event) -> Result<(), Failure> {
        let stop = self.poll(host, Order::Pause(last.attempt), Injection::Actual);
        self.stop(host, last.at_us, stop)?;
        if stop.decision != Decision::Retreat(Cause::Requested) {
            return Err(Failure::Gate(stop.decision));
        }
        self.gate
            .released(stop.attempt)
            .map_err(|_| Failure::Unexpected)
    }

    pub(crate) fn available(&self, profile: &Profile) -> u64 {
        self.records
            .iter()
            .map(|record| match record.actual {
                Ok(s) => profile.available(s.free.device, s.used.device),
                Err(_) => 0,
            })
            .min()
            .unwrap_or(0)
    }
}
