//! Device-only library. Executable entry points require a separate module qualification.
#![no_std]

#[cfg(not(target_arch = "nvptx64"))]
compile_error!("hermeneutic-kernels requires the nvptx64-nvidia-cuda target");

/// Compute capability used when rebuilding the device runtime and the shared schema.
pub use hermeneutic_schema::SM_89 as TARGET;
