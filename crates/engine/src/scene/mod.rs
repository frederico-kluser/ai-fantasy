//! Record, inspect, replay and branch native scenes. Simulation and
//! perspective filtering are performed entirely by supervised GPU jobs.
//! Sessions contain private data. Provide only a filtered observation
//! to an authorized character. The binary format is independent of JSONL.
use crate::{Call, Error, Gpu, Mode, Refusal, Rule, Timing};
use hermeneutic_schema::program::STEPS;
use std::sync::Arc;

pub mod catalog;
pub mod dialogue;
pub use catalog::*;
mod archive;
mod campaign;
pub use campaign::{Campaign, Reunion};
mod input;
pub mod month;
mod perspective;
mod record;
mod replay;
mod run;
mod session;
mod setup;
mod wire;
pub use input::*;
pub use perspective::*;
pub use record::{Draw, Event, EventKind, Route, Step};
pub use run::{Batch, Run};
pub use session::{Session, State};
pub use setup::*;

const NONE: u32 = u32::MAX;
const MAX_WORDS: usize = 4 * 1024 * 1024;
const MAX_STEPS: usize = 16384;
type Words = Arc<[u32]>;
type Check<T> = Result<T, Failure>;

/// Failure before the next revision is published.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// A bounded input, recording or state page would overflow.
    Capacity,
    /// Unsupported shape or invalid binary envelope.
    Format,
    /// The device rejected the transaction. No partial steps are visible.
    Refused(Refusal),
    /// The supervisor or transport failed.
    Transport(Error),
    /// A stored result disagreed with the replay. Step zero is creation.
    Diverged {
        /// First different step in the session.
        step: usize,
    },
    /// Failed to read or publish an archive.
    Io,
}
impl From<std::io::Error> for Failure {
    fn from(_: std::io::Error) -> Self {
        Self::Io
    }
}
impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}
fn bound(n: usize, limit: usize) -> Check<u32> {
    if n > limit {
        return Err(Failure::Capacity);
    }
    u32::try_from(n).map_err(|_| Failure::Capacity)
}
fn optional(id: Option<u8>) -> u32 {
    id.map_or(NONE, u32::from)
}

#[cfg(test)]
#[path = "../../examples/support/scene.rs"]
pub(crate) mod story;
#[cfg(test)]
mod tests;
