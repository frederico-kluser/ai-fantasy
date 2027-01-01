//! Commands contain neither pointers nor native enum representations.

use super::{Batch, Difference, Invalid, Pattern, Plan, Probe, Progress, Vector, memory};
use hermeneutic_schema::{
    batch::Mode,
    rule::{MAX_INPUT, Rule},
};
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
    /// Reserve and release the buffers of a priced plan, phase by phase.
    Memory(Probe),
}

type HistoryRow = [u8; 4 * Mode::History.inputs()];

fn history_image(row: &HistoryRow) -> Option<&'static str> {
    let words = row.as_chunks::<4>().0;
    if u32::from_le_bytes(words[1]) as usize > MAX_INPUT {
        return None;
    }
    specialized(Rule::decode(u32::from_le_bytes(words[0]))?)
}

fn specialized(rule: Rule) -> Option<&'static str> {
    match rule {
        Rule::Timeline | Rule::Counter => Some("clock"),
        Rule::Geography => Some("geography"),
        Rule::Resident => Some("resident"),
        Rule::Planning => Some("planning"),
        Rule::Production => Some("production"),
        Rule::Encounter => Some("encounter"),
        Rule::Trade => Some("trade"),
        _ => None,
    }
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

    /// True when several launches are timed one by one inside the same job.
    pub(crate) fn sequence(self) -> bool {
        self.program() || matches!(self, Self::Memory(_))
    }

    /// Number of fresh memory authorizations for auxiliary loads and allocation.
    #[must_use]
    pub fn permits(self) -> usize {
        match self {
            Self::Memory(p) => p.steps().len(),
            _ => usize::from(self.count() != 0) + self.modules().len(),
        }
    }

    /// Name the work that follows one authorization. Modules keep the catalog
    /// order and the last authorization covers the buffers. The arena probe
    /// requests a fresh reading before each page and each launch series.
    #[must_use]
    pub fn step(self, index: usize) -> &'static str {
        if let Self::Memory(probe) = self {
            return probe.steps().get(index).copied().unwrap_or("memory");
        }
        self.modules().get(index).map_or("memory", |m| m.image())
    }

    /// Default image before the exact payload is available. See [Self::image_for].
    #[must_use]
    pub fn image(self) -> &'static str {
        match self {
            Self::Batch(b) => b.mode().image(),
            Self::Memory(_) => "memory",
            _ => "",
        }
    }

    /// Derive a reviewed image solely from the validated shape and wire tags.
    /// The client, supervisor and worker make this same choice independently.
    /// The GPU still owns payload validation and all domain decisions.
    #[must_use]
    pub fn image_for(self, input: &[u8]) -> &'static str {
        if !matches!(self, Self::Batch(batch) if batch.mode() == Mode::History)
            || input.len() != self.payload_size()
        {
            return self.image();
        }
        let rows = input.as_chunks::<{ 4 * Mode::History.inputs() }>().0;
        if let Some((first, rest)) = rows.split_first()
            && let Some(image) = history_image(first)
            && rest.iter().all(|row| history_image(row) == Some(image))
        {
            return image;
        }
        self.image()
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
            Self::Memory(p) if p.is_arena() => [1, 5, 1, p.block, 0],
            Self::Memory(p) if p.is_publication() => [1, 6, 1, p.block, 0],
            Self::Memory(p) => match p.capacity_job() {
                Some(request) => [1, 7, 1, p.block, request.tag()],
                None => [1, 4, p.rows, p.block, p.reader().into()],
            },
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
            [1, 7, 1, b, tag] => {
                Probe::capacity(b, tag & 255, (tag >> 8) & 255, tag >> 16).map(Self::Memory)
            }
            [1, 6, 1, b, 0] => Probe::publication(b).map(Self::Memory),
            [1, 5, 1, b, 0] => Probe::arenas(b).map(Self::Memory),
            [1, 4, n, b, flag @ (0 | 1)] => Probe::new(n, b, flag == 1).map(Self::Memory),
            [1, 2, n, b, 0] => Vector::new(n, b).map(Self::Dispatch),
            [1, 2, n, b, 1] => Vector::new(n, b)?.with_sync_fault().map(Self::Dispatch),
            [1, 1, count, block, tag] => Plan::new(count, block, pattern(tag)?).map(Self::Abi),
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
            Self::Memory(p) => p.rows,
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
            Self::Memory(p) => p.block,
        }
    }

    /// Only these stable, NUL-terminated names can be resolved.
    #[must_use]
    pub fn entry(self) -> &'static std::ffi::CStr {
        match self {
            Self::Load | Self::Abi(_) => c"hc_abi_v1",
            Self::Dispatch(_) => c"hc_dispatch_v1",
            Self::Batch(b) => b.mode.entry(),
            Self::Memory(_) => c"hc_memory_v1",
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

    /// Extent of the allocation given to the kernel as its first argument.
    pub(crate) fn frame(self) -> usize {
        match self {
            Self::Memory(p) => p.bytes(memory::ROOT),
            _ => self.size(),
        }
    }

    /// Total reply size in bytes including both guards.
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
            Self::Memory(p) => p.size(),
        }
    }

    /// A post-submission failure control can never produce a positive receipt.
    #[must_use]
    pub fn inject_sync(self) -> bool {
        matches!(self,Self::Dispatch(v) if v.fault)
    }

    pub(crate) fn capacity_injection(self) -> u32 {
        match self {
            Self::Memory(p) => p.capacity_job().map_or(0, |c| c.injection),
            _ => 0,
        }
    }

    pub(crate) fn input(self) -> Vec<u8> {
        match self {
            Self::Load | Self::Batch(_) | Self::Memory(_) => Vec::new(),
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
            || !progress.program.matches(*progress, self.sequence())
        {
            return Err(Difference::Completion);
        }
        match self {
            Self::Load if data.is_empty() => Ok(()),
            Self::Load => Err(Difference::Size),
            Self::Abi(p) => p.verify(data),
            Self::Dispatch(v) => v.verify(data),
            Self::Memory(p) => p.confirm(progress, data),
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

fn pattern(tag: u32) -> Result<Pattern, Invalid> {
    match tag {
        1 => Ok(Pattern::Zero),
        2 => Ok(Pattern::Max),
        3 => Ok(Pattern::Alternating),
        4 => Ok(Pattern::Mixed),
        _ => Err(Invalid::Command),
    }
}
