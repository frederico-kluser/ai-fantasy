//! A single use of each resource per attempt. Bit sets preserve which
//! creations and releases actually succeeded even when a later step fails.

use super::command::DEADLINE_US;
use crate::capacity::{GIB, MIB};

#[repr(u8)]
#[derive(Clone, Copy)]
pub(crate) enum Resource {
    Context = 1,
    Module = 2,
    Buffer = 4,
    Stream = 8,
    Start = 16,
    End = 32,
}

/// Totals for a sequence of individually timed launches. Single-launch
/// jobs leave this extension at zero and keep their original protocol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgramTime {
    /// Number of completed launches including the control kernels.
    pub launches: u32,
    /// Sum of elapsed times between the CUDA events, in nanoseconds.
    pub gpu_ns: u64,
    /// Sum of elapsed host times for those same intervals, in microseconds.
    pub wall_us: u64,
}
impl ProgramTime {
    pub(crate) fn matches(self, p: Progress, resident: bool) -> bool {
        if !resident {
            return self == Self::default();
        }
        let count = u64::from(self.launches);
        (1..=hermeneutic_schema::program::MAX_CALLS).contains(&self.launches)
            && (p.gpu_ns..=p.gpu_ns.saturating_mul(count)).contains(&self.gpu_ns)
            && (p.wall_us..=p.wall_us.saturating_mul(count)).contains(&self.wall_us)
    }
}

/// Recorded facts about one worker operation, including failed attempts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Accumulated times for a resident program. The ordinary fields retain the peaks.
    pub program: ProgramTime,
    /// Available bytes measured immediately before the buffer allocation.
    pub free: u64,
    /// A real launch was accepted by the driver.
    pub submitted: bool,
    /// Both the event and the queue confirmed completion without a fault.
    pub confirmed: bool,
    /// Elapsed device time between recorded events, rounded up.
    pub gpu_ns: u64,
    /// Elapsed host microseconds from the first event through completion.
    pub wall_us: u64,
    /// Statuses of drain, end event, start event, stream and device allocation.
    pub release: [i32; 5],
    /// Whether abort required an explicit, additional drain attempt.
    pub fallback: bool,
    /// Acquired context, module, buffer, stream and events, in low-to-high bit order.
    pub created: u8,
    /// The corresponding, independently confirmed releases.
    pub closed: u8,
}

impl Progress {
    pub(crate) fn acquire(&mut self, resource: Resource) {
        self.created |= resource as u8;
    }

    pub(crate) fn has(self, resource: Resource) -> bool {
        self.created & resource as u8 != 0
    }

    pub(crate) fn retire(&mut self, resource: Resource, status: i32) {
        if status == 0 {
            self.closed |= resource as u8;
        }
    }

    /// Count resources lacking an explicit successful release. Deferred
    /// cleanup is not credited, even after destruction of the context.
    #[must_use]
    pub fn live(self) -> u32 {
        (self.created & !self.closed).count_ones()
    }

    pub(crate) fn valid(self, active: bool) -> bool {
        if !active {
            return self
                == Self {
                    created: 3,
                    closed: 3,
                    ..Self::default()
                };
        }
        self.created == 63
            && self.closed == 63
            && !self.fallback
            && self.submitted
            && self.confirmed
            && self.free >= 2 * GIB + 16 * MIB
            && self.release == [0; 5]
            && self.wall_us <= DEADLINE_US
            && self.gpu_ns <= DEADLINE_US * 1000
    }
}
