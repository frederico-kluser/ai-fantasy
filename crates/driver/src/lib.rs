//! Host boundary for the NVIDIA driver. Reading build metadata never opens a context.

use hermeneutic_schema::{ComputeCapability, SM_89};

/// Name of the runtime interface required by the native build.
pub const INTERFACE: &str = "CUDA Driver API";

/// Compute capability selected at build time. Device discovery must be performed separately.
pub const TARGET: ComputeCapability = SM_89;

pub mod capacity;

pub mod telemetry;

pub mod device;

pub mod cache;
