//! Host library of the Hermeneutic Core.
//!
//! Build metadata is available without a GPU or an application.
//!
//! ```
//! let info = hermeneutic_core::build_info();
//! assert_eq!((info.compute.major, info.compute.minor), (8, 9));
//! ```

use hermeneutic_driver as driver;
pub use hermeneutic_schema::ComputeCapability;
pub use hermeneutic_schema::batch::Mode;
#[cfg(unix)]
mod checkpoint;
mod runner;
pub use runner::{Error, Gpu, Output, Record, Timing};
mod rules;
pub mod scene;
pub use scene::month;
pub mod village;
pub use hermeneutic_schema::rule::{Refusal, Rule};
pub use rules::{Call, Outcome};

/// Requirements compiled into the library. These fields do not attest to hardware availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildInfo {
    /// Version of the engine crate.
    pub version: &'static str,
    /// Driver interface used by the host.
    pub driver: &'static str,
    /// Architecture of the device library.
    pub compute: ComputeCapability,
}

/// Return the build requirements without initializing the driver or allocating resources.
#[must_use]
pub fn build_info() -> BuildInfo {
    BuildInfo {
        version: env!("CARGO_PKG_VERSION"),
        driver: driver::INTERFACE,
        compute: driver::TARGET,
    }
}
