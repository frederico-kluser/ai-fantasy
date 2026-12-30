//! Independent drawing for the one-row probe. All positions are byte offsets.

use super::{CANARY, Difference, Invalid, Probe};
use hermeneutic_memory::{arena::Usage, probe::PAGE};
use std::fmt::Write;

pub(crate) const CYCLES: u32 = 10_000;
pub(crate) const WORDS: usize = 24;
pub(crate) const EXTRA: usize = PAGE as usize + 8 * WORDS;

// Snapshots for persistent, transfer, temporary awaiting completion and
// temporary after completion. Next are slot, offset, first/last generations,
// rejected replacements and a terminal retirement. Two allocation counts end it.
pub(crate) fn snapshot(usage: Usage) -> [u64; 4] {
    [
        usage.useful,
        usage.alignment,
        usage.fragmentation,
        usage.free,
    ]
}

const EXPECTED: [u64; WORDS] = [
    52,
    0,
    0,
    PAGE - 52,
    112,
    0,
    0,
    PAGE - 112,
    PAGE - 263,
    263,
    0,
    0,
    PAGE - 271,
    256,
    15,
    0,
    3,
    776,
    u64::MAX - CYCLES as u64,
    u64::MAX,
    CYCLES as u64,
    1,
    3,
    3,
];

fn ledger(bytes: &[u8]) -> [u64; WORDS] {
    let words = bytes[bytes.len() - WORDS * 8..].as_chunks::<8>().0;
    std::array::from_fn(|i| u64::from_le_bytes(words[i]))
}

impl Probe {
    /// Request one index launch, a warm-up and 10,000 steps on fixed pages.
    ///
    /// # Errors
    ///
    /// Reject block sizes outside the reviewed memory kernel's profile.
    pub fn arenas(block: u32) -> Result<Self, Invalid> {
        Self::checked(1, block, false, true)
    }

    /// Whether the three fixed arena pages stay resident across all phases.
    #[must_use]
    pub fn is_arena(self) -> bool {
        self.arena
    }

    /// Format raw observations, even before validation. No device addresses.
    #[must_use]
    pub fn arena_report(self, reply: &[u8]) -> Option<String> {
        if !self.arena || reply.len() != self.size() {
            return None;
        }
        let words = ledger(reply);
        let mut text = String::new();
        let names = ["persistent", "transfer", "waiting", "completed"];
        for (name, row) in names.iter().zip(words[..16].as_chunks::<4>().0) {
            let (used, align, holes, free) = (row[0], row[1], row[2], row[3]);
            writeln!(
                text,
                "arena={name} useful={used} alignment={align} fragmentation={holes} free={free}"
            )
            .ok()?;
        }
        writeln!(
            text,
            "slot={} offset={} first_generation={} last_generation={} refused={} retired={}",
            words[16], words[17], words[18], words[19], words[20], words[21]
        )
        .ok()?;
        write!(
            text,
            "cycles={CYCLES} allocations_before={} allocations_after={}",
            words[22], words[23]
        )
        .ok()?;
        Some(text)
    }

    pub(super) fn verify_arena(self, extra: &[u8], base: usize) -> Result<(), Difference> {
        if ledger(extra) != EXPECTED {
            return Err(Difference::Completion);
        }
        let epoch = self.stepped(0).1.to_le_bytes();
        let page = &extra[..PAGE as usize];
        for (i, &actual) in page.iter().enumerate() {
            if actual != expected(i, &epoch) {
                return Err(Difference::Gap(base + i));
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn arena_answer(self, reply: &mut Vec<u8>) {
        let epoch = self.stepped(0).1.to_le_bytes();
        reply.extend((0..PAGE as usize).map(|i| expected(i, &epoch)));
        reply.extend(EXPECTED.map(u64::to_le_bytes).as_flattened());
    }
}

fn expected(i: usize, epoch: &[u8; 8]) -> u8 {
    match i {
        0 => 0x11,
        8..263 => 0x22,
        512..769 => 0x33,
        776..784 => epoch[i - 776],
        784.. => 0x44,
        _ => CANARY,
    }
}
