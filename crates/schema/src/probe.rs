//! Wire layout of the diagnostic ABI. Only initialized integer bytes cross the boundary.
//! The host encodes at canonical offsets and checks these target-specific measurements.

use super::ComputeCapability;
use core::mem::{align_of, offset_of, size_of};

/// Upper bound of this fixed-width probe, independent of the launch geometry.
pub const CAPACITY: usize = 33;

/// Version of the field layout, including the sentinel bytes.
pub const VERSION: u32 = 1;

/// One record. There are no implicit holes, pointer fields or invalid bit patterns.
#[repr(C)]
pub struct Record {
    /// Unrestricted byte, not a discriminant.
    pub tag: u8,
    /// Preserved byte before the aligned halfword.
    pub first_gap: u8,
    /// Unsigned halfword.
    pub level: u16,
    /// Unsigned word.
    pub value: u32,
    /// Unsigned doubleword.
    pub epoch: u64,
    /// Nested pair of fixed-width fields, used here as a bit pattern.
    pub capability: ComputeCapability,
    /// Signed two's complement word.
    pub delta: i32,
    /// Payload index, never used for addressing.
    pub index: u32,
    /// Physical lane (low six bits) and threads per block (upper ten bits).
    pub owner: u16,
    /// Explicit tail padding, always initialized.
    pub last_gap: [u8; 2],
}

/// The entire allocation. Each output row has one writer. Only thread zero writes the layout.
#[repr(C)]
pub struct Frame {
    /// Leading canary.
    pub prefix: [u8; 64],
    /// Device's view of its own layout.
    pub layout: [u32; 32],
    /// Read-only values and untouched unused slots.
    pub input: [Record; CAPACITY],
    /// Echoed fields, canaries, writer IDs and untouched unused slots.
    pub output: [Record; CAPACITY],
    /// Trailing canary.
    pub suffix: [u8; 64],
}

/// Computed independently by each target compiler. Positions and units are frozen in ABI v1.
pub const LAYOUT: [u32; 32] = [
    u32::from_le_bytes(*b"HCAB"),
    VERSION,
    u32::from_ne_bytes([1, 2, 3, 4]),
    size_of::<Record>() as u32,
    align_of::<Record>() as u32,
    size_of::<ComputeCapability>() as u32,
    align_of::<ComputeCapability>() as u32,
    offset_of!(Record, tag) as u32,
    offset_of!(Record, first_gap) as u32,
    offset_of!(Record, level) as u32,
    offset_of!(Record, value) as u32,
    offset_of!(Record, epoch) as u32,
    offset_of!(Record, capability) as u32,
    offset_of!(Record, delta) as u32,
    offset_of!(Record, index) as u32,
    offset_of!(Record, owner) as u32,
    offset_of!(Record, last_gap) as u32,
    offset_of!(ComputeCapability, major) as u32,
    offset_of!(ComputeCapability, minor) as u32,
    size_of::<u8>() as u32,
    size_of::<u16>() as u32,
    size_of::<u32>() as u32,
    size_of::<u64>() as u32,
    size_of::<i32>() as u32,
    size_of::<Frame>() as u32,
    align_of::<Frame>() as u32,
    offset_of!(Frame, prefix) as u32,
    offset_of!(Frame, layout) as u32,
    offset_of!(Frame, input) as u32,
    offset_of!(Frame, output) as u32,
    offset_of!(Frame, suffix) as u32,
    CAPACITY as u32,
];

// Make an oversized transfer impossible even before the runtime layout check.
const _: () = {
    assert!(size_of::<Record>() == 32);
    assert!(align_of::<Record>() == 8);
    assert!(size_of::<Frame>() == 2368);
    assert!(align_of::<Frame>() == 8);
    assert!(CAPACITY <= 64);
};
