//! Bounded GPU qualification. All expectations here are fixed diagnostic vectors.

mod batch;
mod bytes;
pub use batch::Batch;
mod command;
pub mod memory;
pub use memory::Probe;
mod progress;
mod vector;
pub use vector::Vector;
pub(crate) mod dispatch;
pub use bytes::Difference;
pub use command::Job;
pub(crate) use progress::Resource;
pub use progress::{ProgramTime, Progress};

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(in crate::device) use tests::heap;

use hermeneutic_schema::probe::LAYOUT;

// Independent of the offsets and sizes in the device crate. No host struct
// representation or padding is ever copied into the device allocation.
const CANONICAL: [u32; 32] = [
    0x4241_4348,
    1,
    0x0403_0201,
    32,
    8,
    4,
    2,
    0,
    1,
    2,
    4,
    8,
    16,
    20,
    24,
    28,
    30,
    0,
    2,
    1,
    2,
    4,
    8,
    4,
    2368,
    8,
    0,
    64,
    192,
    1248,
    2304,
    33,
];

/// Exact data pattern used by the oracle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Pattern {
    /// All payload fields are zero.
    Zero = 1,
    /// Maximum representable value in each signed or unsigned field.
    Max,
    /// Alternating 0x55 and 0xaa in little-endian order.
    Alternating,
    /// Row-sensitive bytes, including a signed minimum and distinct nested fields.
    Mixed,
}

/// Invalid request. No context or buffer is required to reject it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// The host itself does not implement the agreed layout.
    Layout,
    /// Too many records.
    Count,
    /// Unsupported one-dimensional block.
    Block,
    /// Unknown or malformed command.
    Command,
}

/// A validated ABI challenge. Never accepts external host or device addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    count: u32,
    block: u32,
    pattern: Pattern,
}

impl Plan {
    /// Check size and geometry independently of the driver.
    ///
    /// # Errors
    ///
    /// Reject a field mismatch, out-of-bounds length or unsupported block.
    pub fn new(count: u32, block: u32, pattern: Pattern) -> Result<Self, Invalid> {
        if LAYOUT != CANONICAL {
            return Err(Invalid::Layout);
        }
        if count > 33 {
            return Err(Invalid::Count);
        }
        if !matches!(block, 64 | 128 | 256) {
            return Err(Invalid::Block);
        }
        Ok(Self {
            count,
            block,
            pattern,
        })
    }
}
