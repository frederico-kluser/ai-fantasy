//! One shared buffer for Index and both diagnostic Steps. Only the header
//! changes between the completed index and the first Step.

use super::Error;
use crate::device::probe::{Probe, memory as slot};
use hermeneutic_schema::batch::CANARY;
use hermeneutic_schema::memory::WORDS;
mod lease;
pub(super) use lease::prepare;

/// The last row occupies a new group for all three supported widths.
pub(super) const ROWS: u32 = 257;
const COUNT: usize = ROWS as usize;
pub(super) const ROOT: usize = WORDS * 4;

// Offsets from the first byte after the root. Align both 64-bit columns
// and the start of each revision, including the one after the u32 index.
const EPOCH: usize = COUNT.next_multiple_of(8);
const FACTS: usize = (EPOCH + 8 * COUNT + 2 * COUNT).next_multiple_of(8);
const INDEX: usize = FACTS;
const NEXT: usize = (INDEX + 4 * COUNT).next_multiple_of(8);
const SCRATCH: usize = NEXT + FACTS;
const END: usize = SCRATCH + 8 * COUNT;
pub(super) const BYTES: usize = ROOT + END + 16;

fn shape(width: u32) -> Result<Probe, Error> {
    let probe = Probe::new(ROWS, width, false).map_err(|_| Error::Input)?;
    if probe.bytes(slot::PUBLISHED) != FACTS || probe.bytes(slot::NEXT) != FACTS {
        return Err(Error::Input);
    }
    Ok(probe)
}

/// No index word is supplied by the host. All 257 must change on the device.
fn inputs(bytes: &mut [u8], probe: Probe) {
    bytes.fill(CANARY);
    bytes[..FACTS].copy_from_slice(&probe.input());
}

fn verify_inputs(body: &[u8], probe: Probe) -> Result<(), Error> {
    if body.len() != BYTES - ROOT {
        return Err(Error::Verification);
    }
    let end = INDEX + COUNT * 4;
    let index = body[INDEX..end].as_chunks::<4>().0;
    let intact = index
        .iter()
        .zip((0..ROWS).rev())
        .all(|(word, expected)| u32::from_le_bytes(*word) == expected);
    if !intact
        || body[..FACTS] != probe.input()
        || body[end..NEXT] != [CANARY; NEXT - INDEX - COUNT * 4]
    {
        return Err(Error::Verification);
    }
    Ok(())
}

/// Before Step, every byte beyond the resident index must still be untouched.
fn verify_index(body: &[u8], probe: Probe) -> Result<(), Error> {
    verify_inputs(body, probe)?;
    if body[NEXT..].iter().any(|&byte| byte != CANARY) {
        return Err(Error::Verification);
    }
    Ok(())
}

/// The runtime compares the relocated root before handing over the body.
/// The scratch column must equal the independently verified new epochs.
pub(super) fn verify(body: &[u8], width: u32) -> Result<(), Error> {
    let probe = shape(width)?;
    verify_inputs(body, probe)?;
    let revision = &body[NEXT..SCRATCH];
    if body[SCRATCH..END] != revision[EPOCH..EPOCH + COUNT * 8] || body[END..] != [CANARY; 16] {
        return Err(Error::Verification);
    }
    probe.verify_next(revision).map_err(|_| Error::Verification)
}

/// Two fixed-size samples, each containing the first eight tags and the
/// first complete epoch. No addresses or relocated root words can escape.
#[cfg(target_os = "macos")]
pub(super) fn samples(frame: &[u8]) -> Result<[[u8; 16]; 2], Error> {
    if frame.len() != BYTES {
        return Err(Error::Input);
    }
    Ok([ROOT, ROOT + NEXT].map(|start| {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&frame[start..start + 8]);
        bytes[8..].copy_from_slice(&frame[start + EPOCH..start + EPOCH + 8]);
        bytes
    }))
}

#[cfg(test)]
mod tests;
