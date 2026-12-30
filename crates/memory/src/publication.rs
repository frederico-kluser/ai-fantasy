//! Independent full-frame oracle for a fixed atomic publication trial.
//!
//! The host submits the same command sequence for every reviewed block width.
//! Each expected checkpoint is static. Verification never derives a decision
//! or a subsequent state from the previous snapshot.

mod report;
#[cfg(test)]
mod tests;
mod vectors;

pub use report::report;
pub use vectors::{COMMANDS, STEPS};

/// First divergence from the fixed publication transcript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    /// The submitted block width has no reviewed transcript.
    Block,
    /// Missing or extra frame, or a step outside the script.
    Count,
    /// The indicated device word differs from its reference.
    Word {
        /// Zero-based position in [`COMMANDS`].
        step: usize,
        /// Zero-based offset within the 64-word frame.
        word: usize,
    },
}

// Includes the newline and all fields at their widest decimal representation.
pub(crate) const REPORT_LINE: usize = 768;
const MAGIC: u32 = u32::from_le_bytes(*b"HCPR");
const SHARED: [u32; 2] = [71, 72];
const GUARDS: [u32; 5] = [0xd3d3_d3d3; 5];

/// Upload exactly once. The caller admits a width of 64, 128 or 256 threads.
/// The root is page zero. A candidate index of three means no candidate.
#[must_use]
pub fn initial(block: u32) -> [u32; 64] {
    let mut words = [0; 64];
    words[..8].copy_from_slice(&[MAGIC, 1, 0, 1, block, 0, 0, 0]);
    words[11] = 3;
    words[16..18].copy_from_slice(&SHARED);
    words[24..32].copy_from_slice(&[1, 2, 10, 11, 20, 21, 0, 1]);
    words[59..].copy_from_slice(&GUARDS);
    words
}

// Publication visible at a verified, one-based event. Reading the same
// static checkpoints keeps the pressure gate independent of the kernel.
pub(crate) fn active(event: u32) -> Option<(u32, u32)> {
    let (control, _, pages, _) = vectors::SNAPSHOTS.get(event.checked_sub(1)? as usize)?;
    let root = control[2];
    Some((root, pages.get(root as usize)?[0]))
}

/// Check every word after a completed command, before issuing the next one.
/// This does not allocate or execute the publication logic.
///
/// # Errors
///
/// Reject unknown geometry, an out-of-range step or the first differing word.
pub fn verify_step(block: u32, step: usize, frame: &[u32; 64]) -> Result<(), Difference> {
    if !matches!(block, 64 | 128 | 256) {
        return Err(Difference::Block);
    }
    let &[op, a, b, c] = COMMANDS.get(step).ok_or(Difference::Count)?;
    let header = [MAGIC, 1, op, 1, block, a, b, c];
    let (control, readers, pages, view) = &vectors::SNAPSHOTS[step];
    let expected = header
        .iter()
        .chain(control)
        .chain(&SHARED)
        .chain(readers)
        .chain(pages.as_flattened())
        .chain(view)
        .chain(&GUARDS);
    if let Some(word) = frame.iter().zip(expected).position(|(x, y)| x != y) {
        return Err(Difference::Word { step, word });
    }
    Ok(())
}

/// Check the entire ordered transcript, including every refusal.
///
/// # Errors
///
/// Reject an incomplete or oversized reply and any [`verify_step`] mismatch.
pub fn verify(block: u32, frames: &[[u32; 64]]) -> Result<(), Difference> {
    if frames.len() != STEPS {
        return Err(Difference::Count);
    }
    for (step, frame) in frames.iter().enumerate() {
        verify_step(block, step, frame)?;
    }
    Ok(())
}
