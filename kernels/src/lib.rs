//! Device-side Hermeneutic Core. The host can only submit bounded input records.
#![no_std]
#![feature(abi_ptx, stdarch_nvptx)]

#[cfg(not(target_arch = "nvptx64"))]
compile_error!("hermeneutic-kernels requires the nvptx64-nvidia-cuda target");

/// Compute capability used when rebuilding the device runtime and the shared schema.
pub use hermeneutic_schema::SM_89 as TARGET;

#[cfg(all(target_arch = "nvptx64", feature = "archive"))]
mod archive;
#[cfg(all(target_arch = "nvptx64", feature = "credit"))]
mod credit;
#[cfg(target_arch = "nvptx64")]
#[allow(
    unsafe_code,
    reason = "Typed CUDA entry points and checked address primitives"
)]
mod device;
#[cfg(all(
    target_arch = "nvptx64",
    any(feature = "village", feature = "history", feature = "settlement")
))]
mod draws;
#[cfg(all(target_arch = "nvptx64", feature = "history"))]
mod history;
#[cfg(target_arch = "nvptx64")]
#[path = "../probe/mod.rs"]
mod probe;
#[cfg(all(
    target_arch = "nvptx64",
    any(
        feature = "history",
        feature = "archive",
        feature = "settlement",
        feature = "credit"
    )
))]
mod rules;
#[cfg(all(target_arch = "nvptx64", feature = "settlement"))]
mod settlement;
#[cfg(all(target_arch = "nvptx64", feature = "village"))]
mod village;
