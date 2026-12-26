//! Commands contain neither pointers nor native enum representations.

use super::{Batch, Difference, Invalid, Pattern, Plan, Progress, Vector};
use hermeneutic_schema::batch::Mode;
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
    /// Run the bounded integer transform with physical ownership tags.
    Dispatch(Vector),
    /// Independent simulations sharing a supervised launch.
    Batch(Batch),
}

impl Job {
    /// True only for a resident GPU program with a private work queue.
    #[must_use]
    pub fn program(self) -> bool {
        !self.modules().is_empty()
    }

    pub(crate) fn modules(self) -> &'static [Mode] {
        match self {
            Self::Batch(b) => hermeneutic_schema::program::modules(b.mode()),
            _ => &[],
        }
    }

    /// Number of fresh memory authorizations for auxiliary loads and allocation.
    #[must_use]
    pub fn permits(self) -> usize {
        usize::from(self.count() != 0) + self.modules().len()
    }

    /// Name the work that follows one authorization. Modules keep the catalog
    /// order and the last authorization covers the buffers.
    #[must_use]
    pub fn step(self, index: usize) -> &'static str {
        self.modules().get(index).map_or("memory", |m| m.image())
    }

    /// Select the exact reviewed module. Callers cannot supply an arbitrary path.
    #[must_use]
    pub fn image(self) -> &'static str {
        match self {
            Self::Batch(b) => b.mode().image(),
            _ => "",
        }
    }
    /// Encode five explicit little-endian words for the private worker.
    ///
    /// # Errors
    ///
    /// Reject an incomplete command.
    pub fn send(self, mut pipe: impl Write) -> Result<(), Invalid> {
        let words = match self {
            Self::Load => [1, 0, 0, 0, 0],
            Self::Abi(p) => [1, 1, p.count, p.block, p.pattern as u32],
            Self::Dispatch(v) => [1, 2, v.count, v.block, v.fault.into()],
            Self::Batch(b) => [1, 3, b.count, b.block, b.mode as u32],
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
            [1, 3, n, b, tag] => {
                Batch::new(Mode::from_tag(tag).ok_or(Invalid::Command)?, n, b).map(Self::Batch)
            }
            [1, 2, n, b, 0] => Vector::new(n, b).map(Self::Dispatch),
            [1, 2, n, b, 1] => Vector::new(n, b)?.with_sync_fault().map(Self::Dispatch),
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
            Self::Dispatch(v) => v.count,
            Self::Batch(b) => b.count,
        }
    }

    /// Threads per one-dimensional block. Zero for load-only.
    #[must_use]
    pub fn block(self) -> u32 {
        match self {
            Self::Load => 0,
            Self::Abi(p) => p.block,
            Self::Dispatch(v) => v.block,
            Self::Batch(b) => b.block,
        }
    }

    /// Only these stable, NUL-terminated names can be resolved.
    #[must_use]
    pub fn entry(self) -> &'static std::ffi::CStr {
        match self {
            Self::Load | Self::Abi(_) => c"hc_abi_v1",
            Self::Dispatch(_) => c"hc_dispatch_v1",
            Self::Batch(b) => b.mode.entry(),
        }
    }

    /// Number of physical blocks. Empty jobs never enter the launch API.
    #[must_use]
    pub fn grid(self) -> u32 {
        if let Self::Batch(b) = self {
            return b.grid();
        }
        if self.count() == 0 {
            0
        } else {
            self.count().div_ceil(self.block())
        }
    }

    /// Total frame size in bytes including both guards.
    #[must_use]
    pub fn size(self) -> usize {
        match self {
            Self::Load => 0,
            Self::Abi(p) => {
                if p.count == 0 {
                    0
                } else {
                    2368
                }
            }
            Self::Dispatch(v) => v.size(),
            Self::Batch(b) => b.size(),
        }
    }

    /// A post-submission failure control can never produce a positive receipt.
    #[must_use]
    pub fn inject_sync(self) -> bool {
        matches!(self,Self::Dispatch(v) if v.fault)
    }

    pub(crate) fn input(self) -> Vec<u8> {
        match self {
            Self::Load | Self::Batch(_) => Vec::new(),
            Self::Abi(p) => p.input(),
            Self::Dispatch(v) => v.input(),
        }
    }

    /// Compare the full reply with this exact request, after resource release.
    ///
    /// # Errors
    ///
    /// Reject any inconsistent status, deadline, byte count or content.
    pub fn verify(self, data: &[u8], progress: &Progress) -> Result<(), Difference> {
        if self.inject_sync()
            || !progress.valid(self.count() != 0)
            || !progress.program.matches(*progress, self.program())
        {
            return Err(Difference::Completion);
        }
        match self {
            Self::Load if data.is_empty() => Ok(()),
            Self::Load => Err(Difference::Size),
            Self::Abi(p) => p.verify(data),
            Self::Dispatch(v) => v.verify(data),
            // Batch confirmation also requires the supervisor's original request.
            Self::Batch(_) => Err(Difference::Completion),
        }
    }

    /// Packed caller bytes expected before this launch. Diagnostics take no caller data.
    #[must_use]
    pub fn payload_size(self) -> usize {
        match self {
            Self::Batch(batch) => batch.input_bytes(),
            _ => 0,
        }
    }

    /// Verify a batch on the supervisor using its own copy of the initial request.
    ///
    /// # Errors
    ///
    /// Reject wrong inputs, device errors, damage or missing ownership evidence.
    pub fn confirm(self, data: &[u8], progress: &Progress, input: &[u8]) -> Result<(), Difference> {
        match self {
            Self::Batch(batch)
                if progress.valid(true) && progress.program.matches(*progress, self.program()) =>
            {
                batch.validate(data, input)
            }
            _ if input.is_empty() => self.verify(data, progress),
            _ => Err(Difference::Completion),
        }
    }
}
