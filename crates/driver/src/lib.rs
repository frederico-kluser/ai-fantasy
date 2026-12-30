//! Host adapters for CUDA and Metal. Reading build metadata never opens a context.

use hermeneutic_schema::{ComputeCapability, SM_89};

/// Runtime interface of the reference CUDA modules.
pub const INTERFACE: &str = "CUDA Driver API";

/// Compute capability of the reference CUDA modules. Device discovery must be performed separately.
pub const TARGET: ComputeCapability = SM_89;

pub mod capacity;

pub mod telemetry;

pub mod device;

pub mod cache;
