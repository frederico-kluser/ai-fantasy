//! Host library of the Hermeneutic Core.
//!
//! Build metadata is available without a GPU or an application.
//!
//! ```
//! let info = hermeneutic_core::build_info();
//! assert_eq!((info.compute.major, info.compute.minor), (8, 9));
//! ```

// Compile the public consumer unchanged in the offline transport tests.
#[cfg(test)]
extern crate self as hermeneutic_core;

use hermeneutic_driver as driver;
pub use hermeneutic_schema::ComputeCapability;
pub use hermeneutic_schema::batch::Mode;
#[cfg(unix)]
mod checkpoint;
mod runner;
pub use runner::{Error, Gpu, Output, Record, Timing};
pub mod production;
pub mod repair;
pub mod resident;
mod rules;
pub mod scene;
pub mod trade;
pub use scene::month;
pub mod village;
pub mod world_map;
pub use hermeneutic_schema::rule::{Refusal, Rule};
pub use rules::{Call, Outcome};

/// Reference CUDA build requirements. See [LocalGpu::backend] for platform selection. These fields do not attest to hardware availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildInfo {
    /// Version of the engine crate.
    pub version: &'static str,
    /// Driver interface used by the host.
    pub driver: &'static str,
    /// Architecture of the device library.
    pub compute: ComputeCapability,
}

/// Return the CUDA build requirements without initializing a driver or allocating resources.
#[must_use]
pub fn build_info() -> BuildInfo {
    BuildInfo {
        version: env!("CARGO_PKG_VERSION"),
        driver: driver::INTERFACE,
        compute: driver::TARGET,
    }
}

mod local;
pub use local::{Backend, Decision, LocalGpu};

pub mod agenda;
pub mod appraisal;
pub mod biography;
pub mod bulletins;
pub mod chronicle;
pub mod clock;
pub mod delegation;
pub mod encounter;
pub mod futures;
pub mod game;
pub mod goals;
pub mod households;
pub mod journal;
pub mod listeners;
pub mod loans;
pub mod package;
pub mod parameters;
pub mod pickup;
pub mod planning;
pub mod practice;
pub mod prices;
pub mod recall;
pub mod routines;
pub mod rumors;
pub mod shifts;
pub mod society;
pub mod staging;
pub mod stories;
pub mod turns;
pub mod walk;
pub mod world;
