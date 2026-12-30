//! The publication transcript contains a complete immutable frame per command.
use super::{Difference, Invalid, Probe, Scenario, Trace};
pub(crate) use hermeneutic_memory::publication::STEPS;
use hermeneutic_memory::publication::{self, Difference as Mismatch};

pub(crate) const FRAME: usize = size_of::<[u32; 64]>();

pub(crate) fn words(bytes: &[u8; FRAME]) -> [u32; 64] {
    let raw = bytes.as_chunks::<4>().0;
    std::array::from_fn(|i| u32::from_le_bytes(raw[i]))
}

fn decode(bytes: &[u8]) -> Vec<[u32; 64]> {
    bytes.as_chunks::<FRAME>().0.iter().map(words).collect()
}

impl Probe {
    /// Request the fixed one-row publication sequence.
    ///
    /// # Errors
    /// Rejects a block width outside the reviewed memory kernel profile.
    pub fn publication(block: u32) -> Result<Self, Invalid> {
        Self::checked(1, block, Scenario::Publication)
    }

    pub(crate) fn is_publication(self) -> bool {
        self.scenario == Scenario::Publication
    }

    /// Describe each raw observation, including invalid frames, before the verdict.
    #[must_use]
    pub fn publication_report(self, reply: &[u8]) -> Option<String> {
        if !self.is_publication() || reply.len() != self.size() {
            return None;
        }
        publication::report(&decode(&reply[Trace::BYTES..]))
    }

    pub(super) fn verify_publication(self, trace: Trace, bytes: &[u8]) -> Result<(), Difference> {
        if trace.resident[..2].contains(&0)
            || trace.resident[2..].iter().any(|&n| n != 0)
            || trace.phases[1..].iter().any(|&n| n != 0)
            || trace.phases[0] > trace.before
            || trace.after == 0
        {
            return Err(Difference::Baseline);
        }
        publication::verify(self.block, &decode(bytes)).map_err(|mismatch| match mismatch {
            Mismatch::Count => Difference::Size,
            Mismatch::Block => Difference::Completion,
            Mismatch::Word { step, word } => {
                Difference::Field(Trace::BYTES + step * FRAME + 4 * word)
            }
        })
    }
}
