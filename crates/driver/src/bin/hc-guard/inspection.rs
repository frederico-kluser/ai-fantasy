//! Supervise a single profile request. Never emit a reply before release.

use super::{Cause, Decision, Event, Failure, Injection, Lab, Order, PEAK};
use crate::inspect::Probe;
use hermeneutic_driver::device::{Error, LocalId, Profile};

impl Lab {
    pub(crate) fn inspect(
        &mut self,
        host: &mut impl Probe,
        id: LocalId,
    ) -> Result<Profile, Failure> {
        let baseline = self.poll(host, Order::Observe, Injection::Actual);
        if baseline.decision != Decision::Idle {
            return Err(Failure::Gate(baseline.decision));
        }
        let start = self.poll(host, Order::Begin(PEAK), Injection::Actual);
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

    fn wait_profile(&mut self, host: &mut impl Probe, mut last: Event) -> Result<Profile, Failure> {
        // Keep the entire run inside the 32 records preallocated in Lab.
        for _ in 0..24 {
            if let Some(reply) = host.reply() {
                return self.finish(host, last, reply);
            }
            last = self.check(host, last)?;
        }
        self.interrupt(host, last, Failure::Late)
    }

    fn interrupt(
        &mut self,
        host: &mut impl Probe,
        last: Event,
        failure: Failure,
    ) -> Result<Profile, Failure> {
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
        let stop = self.poll(host, Order::Pause(last.attempt), Injection::Actual);
        self.stop(host, last.at_us, stop)?;
        if stop.decision != Decision::Retreat(Cause::Requested) {
            return Err(Failure::Gate(stop.decision));
        }
        self.gate
            .released(stop.attempt)
            .map_err(|_| Failure::Unexpected)?;
        let profile = reply.map_err(Failure::Device)?;
        if self.available(&profile) < PEAK.device + 2 * super::GIB {
            return Err(Failure::Device(Error::Memory));
        }
        Ok(profile)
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
