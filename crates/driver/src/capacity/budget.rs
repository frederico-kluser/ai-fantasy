//! One conservative, checked sum over all outstanding promises.

use super::{Available, Cause, Decision, Footprint, GIB, Sample};
use hermeneutic_memory::Limits;

// The ceilings that price a batch in advance also supervise its execution.
const LIMITS: Limits = Limits::PROBE;

impl Footprint {
    pub(super) fn validate(self) -> Result<(), Decision> {
        if self.pinned > self.rss || self.buffers > self.device {
            return Err(Decision::Interrupt(Cause::Invalid));
        }
        Ok(())
    }

    pub(super) fn add(self, other: Self) -> Result<Self, Decision> {
        let sum = |a: u64, b| a.checked_add(b).ok_or(Decision::Interrupt(Cause::Overflow));
        Ok(Self {
            rss: sum(self.rss, other.rss)?,
            pinned: sum(self.pinned, other.pinned)?,
            device: sum(self.device, other.device)?,
            buffers: sum(self.buffers, other.buffers)?,
            disk: sum(self.disk, other.disk)?,
        })
    }

    fn limit(self) -> Option<Cause> {
        if self.rss > LIMITS.rss {
            return Some(Cause::Rss);
        }
        if self.pinned > LIMITS.pinned {
            return Some(Cause::Pinned);
        }
        if self.device > LIMITS.device {
            return Some(Cause::Device);
        }
        (self.buffers > LIMITS.buffers).then_some(Cause::Probe)
    }
}

impl Available {
    fn margin(self, planned: Footprint) -> Result<(), Decision> {
        if self.ram.saturating_sub(planned.rss) <= LIMITS.ram {
            return Err(Decision::Retreat(Cause::Ram));
        }
        if self.device.saturating_sub(planned.device) < LIMITS.headroom {
            return Err(Decision::Retreat(Cause::Headroom));
        }
        if self.disk.saturating_sub(planned.disk) < 10 * GIB {
            return Err(Decision::Retreat(Cause::Disk));
        }
        Ok(())
    }
}

pub(super) fn check(sample: Sample, planned: Footprint) -> Result<(), Decision> {
    if sample.free.ram <= 5 * GIB {
        return Err(Decision::Interrupt(Cause::Ram));
    }
    sample.used.validate()?;
    if sample.used.disk != 0 {
        return Err(Decision::Interrupt(Cause::Invalid));
    }
    if let Some(cause) = sample.used.limit() {
        return Err(Decision::Interrupt(cause));
    }
    if let Some(cause) = sample.used.add(planned)?.limit() {
        return Err(Decision::Retreat(cause));
    }
    sample.free.margin(planned)
}
