//! Root record of the memory probe. Each buffer is an allocation with its own
//! life, so the kernel receives column addresses and assumes no neighbour.
//! The record is an array of little-endian words written by the host.

/// First word of a valid record.
pub const MAGIC: u32 = u32::from_le_bytes(*b"HCVM");
/// Version of the positions below.
pub const VERSION: u32 = 1;
/// Magic, version, operation, rows, threads per block and a zero word.
pub const HEADER: usize = 6;

/// First address of the published revision, followed by its other columns.
pub const PUBLISHED: usize = 0;
/// First address of the next revision.
pub const NEXT: usize = 3;
/// First address of the reader queue.
pub const QUEUE: usize = 6;
/// Address of the lookup permutation.
pub const INDEX: usize = 9;
/// Address of the temporary column.
pub const SCRATCH: usize = 10;

/// Length of the record in words. Each address has a low and a high word.
pub const WORDS: usize = HEADER + 2 * (SCRATCH + 1);

/// Work of a single launch. Any other value leaves every column untouched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Operation {
    /// Write the reverse permutation into the index.
    Index = 1,
    /// Derive the next revision through the index and the temporary column.
    Step = 2,
    /// Copy the retained revision into the reader queue.
    Read = 3,
}
