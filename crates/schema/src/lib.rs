//! Fixed-width metadata and qualification records shared by host and device crates.
#![no_std]

/// The NVIDIA architecture required by this build, independent of the installed driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ComputeCapability {
    /// Major architecture revision.
    pub major: u16,
    /// Minor architecture revision.
    pub minor: u16,
}

/// Architecture selected in the workspace's NVPTX compiler flags.
pub const SM_89: ComputeCapability = ComputeCapability { major: 8, minor: 9 };

const _: () = assert!(size_of::<ComputeCapability>() == 4);

pub mod batch;
pub mod memory;
pub mod probe;
pub mod program;
pub mod rule;
