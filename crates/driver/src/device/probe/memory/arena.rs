//! Independent drawing for the one-row probe. All positions are byte offsets.

use super::{CANARY, Difference, Invalid, Probe};
use hermeneutic_memory::{arena::Usage, probe::PAGE};
use std::fmt::Write;

pub(crate) const CYCLES: u32 = 10_000;
pub(crate) const RING_WORDS: usize = 16;
pub(crate) const WORDS: usize = RING_WORDS + 24;
pub(crate) const EXTRA: usize = PAGE as usize + 8 * WORDS;

// Fixed one-row scenario. Keep the oracle independent of the driver's
// counters, completion order and transfer buffers.
const CONTROLS: [u64; 12] = [
    12_288, 48, 64, // pinned peak and bytes copied to and from the device
    42, 41, // event observation order
    2, 3, 40, // occupied slots, loans and cursor on backpressure
    1, 1, 1, 1, // control ack, cancellation, return and rejected late event
];

// For one row the first word is tag 0x79 and seven padding bytes.
// The second word is the epoch. The new epoch carries the physical width.
fn samples(width: u32) -> [u64; 4] {
    const TAG: u64 = 0xd3d3_d3d3_d3d3_d379;
    const EPOCH: u64 = 0x7f4a_7c15_9e37_79b9;
    [
        TAG,
        EPOCH,
        TAG,
        EPOCH.rotate_left(13) ^ (u64::from(width) << 48),
    ]
}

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

pub(crate) const EXPECTED: [u64; WORDS - RING_WORDS] = [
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

fn report_ring(text: &mut String, ring: &[u64; RING_WORDS]) -> std::fmt::Result {
    let [
        pinned,
        htod,
        dtoh,
        first,
        second,
        slots,
        loans,
        cursor,
        acks,
        cancellations,
        returns,
        late,
        tag41,
        epoch41,
        tag42,
        epoch42,
    ] = *ring;
    // Show each sample in memory order, including leading zero bytes.
    writeln!(
        text,
        "ring pinned_bytes={pinned} htod_bytes={htod} dtoh_bytes={dtoh} observed={first},{second} \
         slots_held={slots} loans_held={loans} full_cursor={cursor} control_acks={acks} \
         cancellations={cancellations} cancel_returns={returns} late_rejected={late} \
         rev41={:016x}{:016x} rev42={:016x}{:016x}",
        tag41.swap_bytes(),
        epoch41.swap_bytes(),
        tag42.swap_bytes(),
        epoch42.swap_bytes(),
    )
}

impl Probe {
    /// Request one index launch, a warm-up and 10,000 steps on fixed pages.
    ///
    /// # Errors
    ///
    /// Reject block sizes outside the reviewed memory kernel's profile.
    pub fn arenas(block: u32) -> Result<Self, Invalid> {
        Self::checked(1, block, super::Scenario::Arenas)
    }

    /// Whether the three fixed arena pages stay resident across all phases.
    #[must_use]
    pub fn is_arena(self) -> bool {
        self.scenario == super::Scenario::Arenas
    }

    /// Format raw observations, even before validation. No device addresses.
    #[must_use]
    pub fn arena_report(self, reply: &[u8]) -> Option<String> {
        if !self.is_arena() || reply.len() != self.size() {
            return None;
        }
        let receipt = ledger(reply);
        let (ring, words) = receipt.split_first_chunk::<RING_WORDS>()?;
        let mut text = String::new();
        report_ring(&mut text, ring).ok()?;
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
        let words = ledger(extra);
        if words[..CONTROLS.len()] != CONTROLS || words[RING_WORDS..] != EXPECTED {
            return Err(Difference::Completion);
        }
        let start = PAGE as usize + CONTROLS.len() * 8;
        let expected_bytes = samples(self.block).map(u64::to_le_bytes);
        for (i, &byte) in expected_bytes.as_flattened().iter().enumerate() {
            if extra[start + i] != byte {
                return Err(Difference::Field(base + start + i));
            }
        }
        self.verify_temporary(&extra[..PAGE as usize], base)
    }

    pub(crate) fn verify_temporary(self, page: &[u8], base: usize) -> Result<(), Difference> {
        if page.len() != PAGE as usize {
            return Err(Difference::Size);
        }
        let epoch = self.stepped(0).1.to_le_bytes();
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
        reply.extend(CONTROLS.map(u64::to_le_bytes).as_flattened());
        reply.extend_from_slice(&self.input()[..16]);
        reply.extend_from_within(super::Trace::BYTES..super::Trace::BYTES + 16);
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
