//! Private checkpoint of one biography and its recipient's device inputs.
use super::*;
use crate::{
    biography::{Change, Error},
    clock::Clock,
    journal::MAX_RECORDS,
};
mod storage;
#[cfg(test)]
mod tests;

/// Input to the resident at the same cut as a proposed biography change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Experience {
    /// Interpret a receipt delivered at this cut.
    Receive(Impression),
    /// Refresh recency through a granted telling action.
    Retell(Retell),
}

/// An error leaves the biography, clock, private memory and their inputs intact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryError {
    /// The underlying clock or biography rejected the operation.
    Book(Error),
    /// The resident could not admit or recall this input.
    Memory(MemoryError),
    /// Damaged or incompatible private envelope.
    Format,
    /// Confirmed private records differed on replay.
    Mismatch,
}

impl From<Error> for HistoryError {
    fn from(error: Error) -> Self {
        Self::Book(error)
    }
}

impl From<MemoryError> for HistoryError {
    fn from(error: MemoryError) -> Self {
        Self::Memory(error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Step {
    revision: usize,
    action: Experience,
}

/// Coordinator-owned biography, clock and private inputs of one recipient.
///
/// Keep this object and its saved bytes in trusted storage. Give the resident
/// only the result of [Self::inspect]. Branch IDs must be unique.
pub struct PersonalHistory {
    book: Book,
    memory: Memory,
    steps: Vec<Step>,
}

impl Experience {
    fn apply(
        self,
        gpu: &LocalGpu,
        book: &Book,
        memory: &mut Memory,
        block: u32,
    ) -> Result<(), MemoryError> {
        match self {
            Self::Receive(entry) => memory.receive(gpu, book, entry, block).map(|_| ()),
            Self::Retell(telling) => memory.recount(gpu, book, telling, block),
        }
    }
}

impl PersonalHistory {
    /// Start an empty biography and private memory for this resident.
    ///
    /// # Errors
    /// Rejects reserved identities and any failure of the initial clock cut.
    pub fn start(
        gpu: &LocalGpu,
        clock: Clock,
        branch: u32,
        recipient: u32,
        block: u32,
    ) -> Result<Self, HistoryError> {
        if recipient == NONE {
            return Err(HistoryError::Format);
        }
        let book = Book::start(gpu, clock, branch, block)?;
        let memory = Memory::new(&book, recipient);
        Ok(Self {
            book,
            memory,
            steps: Vec::new(),
        })
    }

    /// Privileged coordinator access to the confirmed biography and clock.
    #[must_use]
    pub fn book(&self) -> &Book {
        &self.book
    }

    /// Confirm a change and the ordered inputs to this resident as one unit.
    ///
    /// # Errors
    /// Rejects invalid clock commands, annotations, private actions or failed submissions.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        change: Change,
        inputs: &[Experience],
        block: u32,
    ) -> Result<(), HistoryError> {
        let book = self.book.advanced(gpu, change, block)?;
        let mut memory = self.memory.clone();
        for input in inputs {
            input.apply(gpu, &book, &mut memory, block)?;
        }
        let revision = book.journal().revision();
        self.steps
            .extend(inputs.iter().map(|&action| Step { revision, action }));
        self.book = book;
        self.memory = memory;
        Ok(())
    }

    /// Query only this resident's current memory. No historical audit is performed.
    ///
    /// # Errors
    /// Rejects any other cut, invalid cues and device failures.
    pub fn inspect(&self, gpu: &LocalGpu, cue: CueV1, block: u32) -> Result<Recall, MemoryError> {
        if u64::from(cue.as_of) != self.book.journal().latest().clock.now {
            return Err(MemoryError::Scope);
        }
        self.memory.inspect(gpu, &self.book, cue, block)
    }

    /// Cut a branch and replay only the private inputs accepted in its prefix.
    ///
    /// # Errors
    /// Rejects invalid branches or cuts and failed device confirmations.
    pub fn fork(
        &self,
        gpu: &LocalGpu,
        branch: u32,
        revision: usize,
        block: u32,
    ) -> Result<Self, HistoryError> {
        let book = self.book.fork(gpu, branch, revision, block)?;
        let end = self.steps.partition_point(|step| step.revision <= revision);
        let steps = self.steps[..end].to_vec();
        Self::replay(gpu, book, self.memory.recipient, steps, block)
    }

    fn replay(
        gpu: &LocalGpu,
        book: Book,
        recipient: u32,
        steps: Vec<Step>,
        block: u32,
    ) -> Result<Self, HistoryError> {
        // Restore the exact clock anchor from start(), including the case of
        // many empty cuts before the first receipt or no private inputs at all.
        let mut memory = Memory::new(&book, recipient);
        memory.revision = 1;
        memory.updated = book.journal().records()[0].tick.clock.now as u32;
        for group in steps.chunk_by(|a, b| a.revision == b.revision) {
            let cut = book.cut(gpu, group[0].revision, block)?;
            for step in group {
                step.action.apply(gpu, &cut, &mut memory, block)?;
            }
        }
        Ok(Self {
            book,
            memory,
            steps,
        })
    }
}
