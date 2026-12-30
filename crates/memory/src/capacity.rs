//! Independent checkpoints for the two-pass, four-producer capacity trial.
//!
//! The GPU supplies counts, status, prefixes and items. The host compares
//! every word with a fixed case, including untouched output on refusal.

mod reservations;
pub use reservations::{Failure, Reservations};

const GUARD: u32 = 0xd3d3_d3d3;
const MAGIC: u32 = u32::from_le_bytes(*b"HCQ6");

// The first 47 identifiers are common to all successful batches. Only
// the length of producer three's sequence differs between cases.
const IDS: [u32; 65] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0x10000, 0x10001, 0x10002, 0x10003, 0x10004, 0x10005,
    0x10006, 0x10007, 0x10008, 0x10009, 0x1000a, 0x1000b, 0x1000c, 0x1000d, 0x1000e, 0x1000f,
    0x10010, 0x20000, 0x20001, 0x20002, 0x20003, 0x20004, 0x20005, 0x20006, 0x20007, 0x20008,
    0x20009, 0x2000a, 0x2000b, 0x2000c, 0x2000d, 0x2000e, 0x2000f, 0x20010, 0x20011, 0x20012,
    0x30000, 0x30001, 0x30002, 0x30003, 0x30004, 0x30005, 0x30006, 0x30007, 0x30008, 0x30009,
    0x3000a, 0x3000b, 0x3000c, 0x3000d, 0x3000e, 0x3000f, 0x30010, 0x30011,
];

fn header(width: u32, items: u32, capacity: u32, op: u32) -> [u32; 12] {
    let fourth = items.saturating_sub(47);
    [MAGIC, 1, op, 1, width, capacity, 4, 0, 11, 17, 19, fourth]
}

/// Prepare the single upload for COUNT, leaving every result and guard
/// poisoned. The caller admits 63–65 items for 64 slots or 65 for 65 slots.
#[must_use]
pub fn initial(width: u32, items: u32, capacity: u32) -> [u32; 128] {
    let mut words = [GUARD; 128];
    words[..12].copy_from_slice(&header(width, items, capacity, 1));
    words
}

fn checkpoint(items: u32, capacity: u32, op: u32) -> Result<[u32; 4], usize> {
    match (items, capacity, op) {
        (63, 64, 1) => Ok([0, 63, u32::MAX, 0]),
        (63, 64, 2) => Ok([0, 63, u32::MAX, 63]),
        (64, 64, 1) => Ok([0, 64, u32::MAX, 0]),
        (64, 64, 2) => Ok([0, 64, u32::MAX, 64]),
        (65, 64, 1) => Ok([1, 65, 3, 0]),
        (65, 65, 1) => Ok([0, 65, u32::MAX, 0]),
        (65, 65, 2) => Ok([0, 65, u32::MAX, 65]),
        (63..=64, 65, _) => Err(5),
        _ => Err(2),
    }
}

/// Verify the complete record after COUNT (1) or EMIT (2). A correctly
/// reported overflow is a valid COUNT checkpoint and has no EMIT checkpoint.
/// Only a verified COUNT with status zero permits reserving the output.
///
/// # Errors
///
/// Return the zero-based index of an invalid request field or the first
/// mismatched device word. There are no partial successes.
pub fn verify(
    width: u32,
    items: u32,
    capacity: u32,
    op: u32,
    words: &[u32; 128],
) -> Result<(), usize> {
    if !matches!(width, 64 | 128 | 256) {
        return Err(4);
    }
    if !matches!(capacity, 64 | 65) {
        return Err(5);
    }
    if !matches!(items, 63..=65) {
        return Err(11);
    }
    let control = checkpoint(items, capacity, op)?;
    let expected = header(width, items, capacity, op)
        .into_iter()
        .chain(control)
        .chain([GUARD; 8])
        .chain([0, 11, 28, 47])
        .chain([GUARD; 4])
        .chain(IDS[..control[3] as usize].iter().copied())
        .chain(std::iter::repeat(GUARD));
    match words
        .iter()
        .zip(expected)
        .position(|(&got, want)| got != want)
    {
        Some(word) => Err(word),
        None => Ok(()),
    }
}
