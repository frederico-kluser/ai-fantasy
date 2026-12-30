//! One shared buffer for the diagnostic Step. The immutable root precedes
//! the published revision, reverse index, next revision, scratch and guard.

use super::Error;
use crate::device::probe::{Probe, memory as slot};
use hermeneutic_schema::batch::CANARY;
use hermeneutic_schema::memory::{Operation, WORDS};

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

/// The permutation is a fixed input to Step. This probe never launches Index.
fn inputs(bytes: &mut [u8], probe: Probe) {
    bytes.fill(CANARY);
    bytes[..FACTS].copy_from_slice(&probe.input());
    let index = bytes[INDEX..INDEX + COUNT * 4].as_chunks_mut::<4>().0;
    for (entry, row) in index.iter_mut().zip((0..ROWS).rev()) {
        *entry = row.to_le_bytes();
    }
}

/// Relocate the record only after checking the entire device address range.
pub(super) fn prepare(frame: &mut [u8], address: u64, width: u32) -> Result<(), Error> {
    if frame.len() != BYTES || address == 0 || !address.is_multiple_of(8) {
        return Err(Error::Input);
    }
    address.checked_add(BYTES as u64).ok_or(Error::Input)?;
    let probe = shape(width)?;
    let base = address + ROOT as u64;
    let record = probe.record(Operation::Step, |slot| match slot {
        slot::PUBLISHED => base,
        slot::INDEX => base + INDEX as u64,
        slot::NEXT => base + NEXT as u64,
        slot::SCRATCH => base + SCRATCH as u64,
        _ => 0,
    });
    let (root, body) = frame.split_at_mut(ROOT);
    root.copy_from_slice(record.map(u32::to_le_bytes).as_flattened());
    inputs(body, probe);
    Ok(())
}

/// The runtime compares the relocated root before handing over the body.
/// The scratch column must equal the independently verified new epochs.
pub(super) fn verify(body: &[u8], width: u32) -> Result<(), Error> {
    if body.len() != BYTES - ROOT {
        return Err(Error::Verification);
    }
    let probe = shape(width)?;
    let mut expected = [0; NEXT];
    inputs(&mut expected, probe);
    let revision = &body[NEXT..SCRATCH];
    if body[..NEXT] != expected
        || body[SCRATCH..END] != revision[EPOCH..EPOCH + COUNT * 8]
        || body[END..] != [CANARY; 16]
    {
        return Err(Error::Verification);
    }
    probe.verify_next(revision).map_err(|_| Error::Verification)
}

#[cfg(test)]
mod tests;
