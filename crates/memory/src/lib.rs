//! Price a batch before its first reservation.
//!
//! A [`Plan`] declares every buffer of the batch: rows, columns, purpose,
//! simultaneous copies and the phases in which it stays reserved.
//! [`Plan::price`] converts it into bytes and [`Budget`] compares each phase
//! with a live reading. Nothing here allocates device memory, reads a sensor
//! or changes the requested configuration.

mod admission;
pub mod arena;
pub mod capacity;
mod layout;
mod plan;
pub mod pressure;
pub mod probe;
pub mod publication;
mod report;
pub mod ring;

pub use admission::{Budget, Limit, Limits, Reading, Refusal};
pub use layout::{Column, Invalid, Layout, Span, layout};
pub use plan::{Buffer, Cost, Grain, Life, Line, Place, Plan, Price, Purpose, Rows};

/// Bytes in one mebibyte.
pub const MIB: u64 = 1 << 20;
/// Bytes in one gibibyte.
pub const GIB: u64 = 1 << 30;
