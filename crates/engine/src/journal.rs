//! Private, portable HCJ1 journal of [crate::clock] advances.
//!
//! Publish each generation under a fresh name in trusted storage. Keep the
//! last successful path while new commands are in flight. [Journal::reopen]
//! checks the bytes and compares every recorded cut with a fresh GPU reply.
//! This detects damage and inconsistent receipts. It does not authenticate
//! a writer or protect against substitution of another valid journal.
use crate::{
    LocalGpu,
    clock::{Clock, ClockError, Event, Tick},
};
use std::io::{self, Read, Write};

#[cfg(test)]
pub(crate) mod tests;
mod wire;
pub(crate) use wire::{MAX_BYTES, checksum};

/// Maximum number of confirmed commands in one HCJ1 file.
pub const MAX_RECORDS: usize = 256;

/// Advance through this second, adding these requests to the pending agenda.
/// Submit competitors together before closing their instant, as required by
/// [LocalGpu::advance_clock]. The first command carries the initial events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// Inclusive simulated second.
    pub until: u64,
    /// Only new requests, in submission order.
    pub events: Vec<Event>,
}

/// An original command and the entire confirmed cut, including denied bids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Input recorded before submission.
    pub command: Command,
    /// GPU reply, including the remaining clock, draws and next block.
    pub tick: Tick,
}

/// An admitted journal always has at least one confirmed cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Journal {
    origin: Clock,
    records: Vec<Record>,
}

/// Storage, transport or replay failure. No partial journal is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalError {
    /// File operation failed, including a collision with an existing name.
    Io(io::ErrorKind),
    /// Invalid framing, version, bounds or storage checksum.
    Format,
    /// The GPU did not reproduce a stored receipt.
    Mismatch,
    /// No room for another command in this journal.
    Full,
    /// The event clock rejected the command or could not run.
    Clock(ClockError),
}

impl From<io::Error> for JournalError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

impl Journal {
    fn empty(origin: Clock) -> Self {
        Self {
            origin,
            records: Vec::new(),
        }
    }

    /// Open the first cut from a complete agenda, recording the initial
    /// clock coordinates and the supplied requests.
    ///
    /// # Errors
    /// Returns the clock error if the GPU cannot confirm the first cut.
    pub fn start(
        gpu: &LocalGpu,
        mut initial: Clock,
        until: u64,
        block: u32,
    ) -> Result<Self, JournalError> {
        let events = std::mem::take(&mut initial.events);
        let mut journal = Self::empty(initial);
        journal.advance(gpu, Command { until, events }, block)?;
        Ok(journal)
    }

    /// Confirmed cuts in command order, starting with revision one.
    #[must_use]
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// In-memory revision within this journal. Compare with the revision
    /// returned by the last successful publication.
    #[must_use]
    pub fn revision(&self) -> usize {
        self.records.len()
    }

    /// Current point of continuation, including in-progress requests.
    #[must_use]
    pub fn latest(&self) -> &Tick {
        &self
            .records
            .last()
            .expect("journal admitted with a cut")
            .tick
    }

    fn request(&self, command: &Command) -> Result<Clock, JournalError> {
        if self.records.len() >= MAX_RECORDS {
            return Err(JournalError::Full);
        }
        let mut clock = self
            .records
            .last()
            .map_or(&self.origin, |r| &r.tick.clock)
            .clone();
        if command.events.len() > crate::clock::LIMIT - clock.events.len() {
            return Err(JournalError::Clock(crate::Error::Shape.into()));
        }
        clock.events.extend_from_slice(&command.events);
        Ok(clock)
    }

    /// Submit one command together with all remaining events. A failure
    /// leaves both the history and the next draw unchanged.
    ///
    /// # Errors
    /// Rejects a full journal, an oversized agenda or a failed GPU advance.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        command: Command,
        block: u32,
    ) -> Result<&Tick, JournalError> {
        let clock = self.request(&command)?;
        let tick = gpu
            .advance_clock(&clock, command.until, block)
            .map_err(JournalError::Clock)?;
        self.records.push(Record { command, tick });
        Ok(self.latest())
    }

    /// Write a complete HCJ1 generation to an unpublished stream.
    /// A failed write can leave a prefix in the stream.
    ///
    /// # Errors
    /// Reports any write or flush failure.
    pub fn save(&self, mut output: impl Write) -> Result<(), JournalError> {
        output.write_all(&wire::encode(self))?;
        output.flush()?;
        Ok(())
    }

    /// Synchronize a private file, link it under a new name and synchronize
    /// the directory. Keep the last acknowledged path until success.
    ///
    /// # Errors
    /// Requires a trusted local directory with hard links and directory sync.
    /// Existing names are never replaced. A late sync failure may leave the
    /// new name visible without acknowledging the revision.
    #[cfg(unix)]
    pub fn publish(&self, path: impl AsRef<std::path::Path>) -> Result<usize, JournalError> {
        crate::checkpoint::persist(path.as_ref(), |file| self.save(file))?;
        Ok(self.revision())
    }

    /// Read a bounded generation and replay every command on the GPU.
    /// Only verified replies enter the returned journal.
    ///
    /// # Errors
    /// Fails on malformed storage, clock failure or any receipt mismatch.
    pub fn reopen(gpu: &LocalGpu, input: impl Read, block: u32) -> Result<Self, JournalError> {
        let bytes = wire::read(input)?;
        Self::replay(gpu, &bytes, block, |_, _| Ok(()))
    }

    // A bounded outer format can check the complete command sequence before
    // the first dispatch. Saved receipts remain opaque until device replay.
    pub(crate) fn replay<E: From<JournalError>>(
        gpu: &LocalGpu,
        bytes: &[u8],
        block: u32,
        inspect: impl FnOnce(&Clock, &[(Command, &[u8])]) -> Result<(), E>,
    ) -> Result<Self, E> {
        let saved = wire::parse(bytes)?;
        inspect(&saved.origin, &saved.records)?;
        let mut journal = Self::empty(saved.origin);
        for (command, expected) in saved.records {
            let tick = journal.advance(gpu, command, block)?;
            if wire::receipt(tick) != expected {
                return Err(JournalError::Mismatch.into());
            }
        }
        Ok(journal)
    }
}

impl Journal {
    pub(crate) fn prefix(&self, count: usize) -> Option<Self> {
        let entries = self.records.get(..count)?;
        (!entries.is_empty()).then(|| Self {
            origin: self.origin.clone(),
            records: entries.to_vec(),
        })
    }
}
