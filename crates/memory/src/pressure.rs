//! Parent-side admission and recovery evidence for the HCPR pressure trial.
//!
//! Event numbers start at one. The adapter supplies monotonic microseconds
//! since the attempt began. Device commands, live monitoring, child ownership
//! and termination stay with the adapter. The only way to reopen admission
//! after a stop is to create a new supervisor for a newly admitted process.

mod report;
mod supervisor;

pub use report::Report;
pub use supervisor::Supervisor;

const DEVICE: u64 = 2 * crate::GIB;
const RAM: u64 = 10 * crate::GIB;
const LOW_DEVICE: u64 = DEVICE - 1;
const RAM_READINGS: [u64; 4] = [RAM, RAM + 1, RAM - 1, RAM + 1];

/// Maximum interval from a grant to the corresponding parent observation.
pub const EVENT_US: u64 = 100_000;
/// Maximum interval from a stop request to observed worker exit.
pub const STOP_US: u64 = 500_000;

/// One isolated attempt, with at most one injected interruption.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Renewed admission with the complete 64-command transcript.
    Control = 0,
    /// Leave one byte less than the device margin after event 46.
    Vram = 1,
    /// Withhold the acknowledgment of event 47 and stop the worker.
    Frozen = 2,
    /// Oscillate around the RAM floor after event 47.
    Ram = 3,
}

impl TryFrom<u32> for Case {
    type Error = Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Control),
            1 => Ok(Self::Vram),
            2 => Ok(Self::Frozen),
            3 => Ok(Self::Ram),
            _ => Err(Error::Case),
        }
    }
}

/// First reason admission was closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Device memory below the required margin.
    Vram,
    /// Confirmation held by the explicitly selected test adapter.
    Frozen,
    /// Available RAM at or below the stop threshold.
    Ram,
    /// Stop requested by the actual monitor or transport.
    External,
    /// A protocol or timing failure.
    Fault,
}

/// A failed attempt cannot qualify as a successful interruption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Unknown injection selector.
    Case,
    /// Unexpected event, duplicate signal or multiple outstanding commands.
    Order,
    /// Acknowledgment does not name the verified root and revision.
    Revision,
    /// The adapter supplied a time earlier than an existing observation.
    Clock,
    /// A command or the termination exceeded its bound.
    Deadline,
    /// Signal received after admission closed or the process exited.
    Closed,
    /// Missing or inconsistent evidence.
    Evidence,
}

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{self:?}")
    }
}

impl std::error::Error for Error {}
