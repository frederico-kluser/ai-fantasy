//! A one-command window. No device state is derived from an authorization.

use super::{Case, DEVICE, EVENT_US, Error, LOW_DEVICE, RAM, RAM_READINGS, Reason, Report};
use crate::publication;

/// Admission state owned by one parent for one isolated worker.
pub struct Supervisor {
    now: u64,
    record: Report,
}

impl Supervisor {
    /// Begin an explicitly admitted attempt. No event is yet confirmed.
    #[must_use]
    pub fn new(case: Case) -> Self {
        Self {
            now: 0,
            record: Report::initial(case),
        }
    }

    /// Inspect the recovery point without granting or confirming any work.
    #[must_use]
    pub fn report(&self) -> Report {
        self.record
    }

    fn latch(&mut self, reason: Reason) {
        self.record.reason.get_or_insert(reason);
        self.record.stop_us.get_or_insert(self.now);
    }

    fn fail<T>(&mut self, error: Error) -> Result<T, Error> {
        self.latch(Reason::Fault);
        self.record.error.get_or_insert(error);
        Err(error)
    }

    fn observe(&mut self, now_us: u64) -> Result<(), Error> {
        if self.record.exit_us.is_some() {
            return Err(Error::Closed);
        }
        if now_us < self.now {
            return self.fail(Error::Clock);
        }
        self.now = now_us;
        Ok(())
    }

    fn reading(&mut self, free_device: u64, projected_ram: u64) {
        if free_device < DEVICE {
            self.latch(Reason::Vram);
        } else if projected_ram <= RAM {
            self.latch(Reason::Ram);
        }
        // Every reading is a separate admission probe, including recoveries.
        self.record.denied += u32::from(self.record.reason.is_some());
    }

    fn inject(&mut self, event: u32) {
        match (self.record.case, event) {
            (Case::Vram, 47) => self.reading(LOW_DEVICE, RAM + 1),
            (Case::Ram, 48) => {
                for projected in RAM_READINGS {
                    self.reading(DEVICE, projected);
                }
            }
            _ => (),
        }
    }

    /// Request exactly the next event after a fresh live monitor check.
    /// Only `Ok(true)` may be relayed to the child as a grant. A warning
    /// returns `Ok(false)` and permanently closes this attempt.
    ///
    /// # Errors
    ///
    /// Reject a duplicate, skipped, concurrent or out-of-range event, a
    /// reversed clock, or any request after observed process exit.
    pub fn grant(&mut self, event: u32, now_us: u64) -> Result<bool, Error> {
        self.observe(now_us)?;
        if self.record.reason.is_some() {
            return Ok(false);
        }
        if event != self.record.sent + 1
            || event > publication::STEPS as u32
            || self.record.sent != self.record.confirmed
        {
            return self.fail(Error::Order);
        }
        self.inject(event);
        if self.record.reason.is_some() {
            return Ok(false);
        }
        self.record.sent = event;
        self.record.grant_us = now_us;
        Ok(true)
    }

    fn pending(&mut self, event: u32, now_us: u64) -> Result<u64, Error> {
        self.observe(now_us)?;
        if self.record.reason.is_some() {
            return self.fail(Error::Closed);
        }
        if event != self.record.sent || event != self.record.confirmed + 1 {
            return self.fail(Error::Order);
        }
        let elapsed = now_us - self.record.grant_us;
        if elapsed > EVENT_US {
            return self.fail(Error::Deadline);
        }
        Ok(elapsed)
    }

    /// Record an ACK received after the adapter verified the entire HCPR
    /// frame with [`publication::verify_step`]. Only this advances recovery.
    ///
    /// # Errors
    ///
    /// Reject the wrong root, revision or event, a withheld ACK, a missed
    /// deadline, or any ACK after admission closed. Errors latch the stop.
    pub fn ack(&mut self, event: u32, root: u32, revision: u32, now_us: u64) -> Result<(), Error> {
        let elapsed = self.pending(event, now_us)?;
        if self.record.case == Case::Frozen && event == 47 {
            return self.fail(Error::Order);
        }
        if publication::active(event) != Some((root, revision)) {
            return self.fail(Error::Revision);
        }
        self.record.confirmed = event;
        self.record.root = root;
        self.record.revision = revision;
        self.record.ack_us = Some(now_us);
        self.record.max_us = self.record.max_us.max(elapsed);
        Ok(())
    }

    /// Record the test adapter's stall marker and immediately request stop.
    /// The marker does not confirm a kernel or advance the publication.
    ///
    /// # Errors
    ///
    /// Only the frozen trial's outstanding event 47 may send this signal.
    /// The same clock and observation deadline apply as to a normal ACK.
    pub fn freeze(&mut self, now_us: u64) -> Result<(), Error> {
        self.pending(47, now_us)?;
        if self.record.case != Case::Frozen {
            return self.fail(Error::Order);
        }
        self.latch(Reason::Frozen);
        Ok(())
    }

    /// Close admission immediately on a real warning, failure or sensor loss.
    /// Repeated stop requests preserve the first reason and time.
    ///
    /// # Errors
    ///
    /// Reject reversed time or a signal after process exit.
    pub fn stop(&mut self, now_us: u64) -> Result<(), Error> {
        self.observe(now_us)?;
        self.latch(Reason::External);
        Ok(())
    }

    /// Record observed worker exit, separately from the stop request.
    /// Supply `killed` only for actual termination of the isolated worker.
    ///
    /// # Errors
    ///
    /// Require the complete case and all timing checks in [`Report::verify`].
    /// A failed attempt remains available through [`Self::report`].
    pub fn finish(&mut self, now_us: u64, killed: bool) -> Result<Report, Error> {
        self.observe(now_us)?;
        self.record.exit_us = Some(now_us);
        self.record.killed = killed;
        if let Err(error) = self.record.verify() {
            self.record.error = Some(error);
            return Err(error);
        }
        Ok(self.record)
    }
}
