//! Rust-only device library and qualification image. No domain rules.
#![no_std]
#![feature(abi_ptx, stdarch_nvptx)]

#[cfg(not(target_arch = "nvptx64"))]
compile_error!("hermeneutic-kernels requires the nvptx64-nvidia-cuda target");

/// Compute capability used when rebuilding the device runtime and the shared schema.
pub use hermeneutic_schema::SM_89 as TARGET;

#[cfg(target_arch = "nvptx64")]
#[path = "../probe/mod.rs"]
mod probe;
