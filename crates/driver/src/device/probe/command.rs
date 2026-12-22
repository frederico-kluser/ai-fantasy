//! Commands contain neither pointers nor native enum representations.

use super::{Difference, Invalid, Pattern, Plan};
use crate::capacity::{GIB, MIB};
use std::io::{Read, Write};

pub(super) const DEADLINE_US: u64 = 100_000;

/// No implicit work. The caller chooses exactly one diagnostic.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Resolve and unload the module without a launch.
    #[default]
    Load,
    /// Transfer the agreed ABI records, with a single writer per row.
    Abi(Plan),
}

/// Recorded facts about one worker operation, including failed attempts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Available bytes measured immediately before the buffer allocation.
    pub free: u64,
    /// A real launch was accepted by the driver.
    pub submitted: bool,
    /// The completion event was successfully synchronized.
    pub confirmed: bool,
    /// Elapsed device time between recorded events, rounded up.
    pub gpu_ns: u64,
    /// Elapsed host microseconds from the first event through completion.
    pub wall_us: u64,
    /// Cleanup statuses for drain, end event, start event and device allocation.
    pub release: [i32; 4],
}

impl Progress {
    fn valid(self, active: bool) -> bool {
        if !active {
            return self == Self::default();
        }
        self.submitted
            && self.confirmed
            && self.free >= 2 * GIB + 16 * MIB
            && self.release == [0; 4]
            && self.wall_us <= DEADLINE_US
            && self.gpu_ns <= DEADLINE_US * 1000
    }
}

impl Job {
    /// Encode five explicit little-endian words for the private worker.
    ///
    /// # Errors
    ///
    /// Reject an incomplete command.
    pub fn send(self, mut pipe: impl Write) -> Result<(), Invalid> {
        let words = match self {
            Self::Load => [1, 0, 0, 0, 0],
            Self::Abi(p) => [1, 1, p.count, p.block, p.pattern as u32],
        };
        pipe.write_all(words.map(u32::to_le_bytes).as_flattened())
            .map_err(|_| Invalid::Command)
    }

    /// Parse and recheck the command inside the worker.
    ///
    /// # Errors
    ///
    /// Fail closed on truncation, version drift, invalid tags or lengths.
    pub fn receive(mut pipe: impl Read) -> Result<Self, Invalid> {
        let mut bytes = [[0; 4]; 5];
        pipe.read_exact(bytes.as_flattened_mut())
            .map_err(|_| Invalid::Command)?;
        Self::decode(bytes.map(u32::from_le_bytes))
    }

    pub(super) fn decode(words: [u32; 5]) -> Result<Self, Invalid> {
        match words {
            [1, 0, 0, 0, 0] => Ok(Self::Load),
            [1, 1, count, block, value] => {
                let pattern = match value {
                    1 => Pattern::Zero,
                    2 => Pattern::Max,
                    3 => Pattern::Alternating,
                    4 => Pattern::Mixed,
                    _ => return Err(Invalid::Command),
                };
                Plan::new(count, block, pattern).map(Self::Abi)
            }
            _ => Err(Invalid::Command),
        }
    }

    /// Number of records in the validated command.
    #[must_use]
    pub fn count(self) -> u32 {
        match self {
            Self::Load => 0,
            Self::Abi(p) => p.count,
        }
    }

    /// Threads per one-dimensional block. Zero for load-only.
    #[must_use]
    pub fn block(self) -> u32 {
        match self {
            Self::Load => 0,
            Self::Abi(p) => p.block,
        }
    }

    pub(crate) fn input(self) -> Vec<u8> {
        match self {
            Self::Load => Vec::new(),
            Self::Abi(p) => p.input(),
        }
    }

    /// Compare the full reply with this exact request, after resource release.
    ///
    /// # Errors
    ///
    /// Reject any inconsistent status, deadline, byte count or content.
    pub fn verify(self, data: &[u8], progress: &Progress) -> Result<(), Difference> {
        if !progress.valid(self.count() != 0) {
            return Err(Difference::Completion);
        }
        match self {
            Self::Load if data.is_empty() => Ok(()),
            Self::Load => Err(Difference::Size),
            Self::Abi(p) => p.verify(data),
        }
    }
}
