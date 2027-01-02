//! Private memory for one resident on one biography branch.
//!
//! The simulation owner binds [Memory] to a resident and retains the private
//! state. Only pass authorized [Recall] projections to a consumer. A read
//! neither reinforces episodes nor submits a command to the event clock.
use crate::{
    LocalGpu,
    biography::{Book, LIMIT},
    resident::Perception,
    scene::Act,
    society::{Program, SocietyError},
};

mod continuation;
pub use continuation::{Experience, HistoryError, PersonalHistory};
#[cfg(test)]
mod tests;
mod wire;

const NONE: u32 = u32::MAX;
const EPISODE: usize = 12;
const TELLINGS: usize = 64;

/// One category recognized by this resident.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Topic {
    /// A debt, credit request or overdue payment.
    Debt = 1,
    /// Food or a meal.
    Meal = 2,
    /// A shift or employment.
    Work = 3,
    /// A personal undertaking.
    Promise = 4,
}

/// Domain annotation of a receipt in the current biography revision.
/// Only locally known categories and commitment keys belong here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Impression {
    /// Private link to a fact delivered to this resident at this cut.
    pub event: u32,
    /// The resident's understanding of the situation.
    pub topic: Topic,
    /// Optional commitment recognized by the resident, in their namespace.
    pub commitment: Option<u32>,
    /// Signed effect on the resident's goal, in basis points.
    pub impact: i32,
}

/// A telling sponsored by a simulated action at the current cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Retell {
    /// Local episode number, starting at one.
    pub episode: u32,
    /// Clock event granted to this resident.
    pub cause: u32,
}

/// Version one uses the topic and up to three additional known cues.
/// Missing cues do not count in the denominator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CueV1 {
    /// Last included second, at or before the biography cut.
    pub as_of: u32,
    /// Subject under discussion.
    pub topic: Topic,
    /// Optional recognized counterpart.
    pub person: Option<u32>,
    /// Optional location.
    pub place: Option<u32>,
    /// Optional locally known commitment key.
    pub commitment: Option<u32>,
    /// Maximum number of episodes used in the decision, from one to eight.
    pub limit: u32,
}

/// One authorized projection at the requested second.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Remembered {
    /// Resident-local episode ID.
    pub episode: u32,
    /// Second of reception.
    pub received: u32,
    /// Source still recognized.
    pub source: Option<u32>,
    /// Category retained by the resident.
    pub topic: Topic,
    /// Local commitment if retained.
    pub commitment: Option<u32>,
    /// Place if retained.
    pub place: Option<u32>,
    /// Amount in smallest currency units if disclosed and retained.
    pub amount: Option<u32>,
    /// Original signed impact in basis points.
    pub impact: i32,
    /// Current precision in basis points.
    pub fidelity: u32,
    /// Recency since the latest confirmed telling or reception.
    pub recency: u32,
    /// Fraction of matched cues in basis points.
    pub relevance: u32,
    /// Weighted score in basis points.
    pub score: u32,
    /// Distinct telling actions through this second.
    pub reinforcements: u32,
    /// Firsthand observation or indirect report.
    pub direct: bool,
}

/// Private inputs and the resulting stance for a proposed exchange.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Recall {
    /// Ordered by score, latest receipt and smallest local ID.
    pub rows: Vec<Remembered>,
    /// Accept, refuse or ask for information. No transaction is executed.
    pub answer: Act,
}

/// Failure leaves every private episode and telling unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryError {
    /// Mismatched branch or stale revision.
    Scope,
    /// A reserved value was supplied as an actual key.
    Format,
    /// The operation failed on the device or the reply was malformed.
    Device(SocietyError),
}

impl From<SocietyError> for MemoryError {
    fn from(error: SocietyError) -> Self {
        Self::Device(error)
    }
}

/// Private continuation for a single owner. The coordinator assigns unique
/// branch IDs and keeps one memory per branch and resident.
#[derive(Clone, Eq, PartialEq)]
pub struct Memory {
    branch: u32,
    revision: usize,
    recipient: u32,
    updated: u32,
    episodes: Vec<[u32; EPISODE]>,
    tellings: Vec<[u32; 3]>,
}

impl Memory {
    pub(crate) fn recipient(&self) -> u32 {
        self.recipient
    }

    /// Bind an empty memory to this biography and resident.
    #[must_use]
    pub fn new(book: &Book, recipient: u32) -> Self {
        Self {
            branch: book.evidence(None),
            revision: book.journal().revision(),
            recipient,
            updated: book.journal().latest().clock.now as u32,
            episodes: Vec::new(),
            tellings: Vec::new(),
        }
    }

    /// Incorporate a current receipt and return a resident-compatible copy.
    /// The device checks the receipt and restricts its fields before publication.
    ///
    /// # Errors
    /// Rejects absent, ambiguous or duplicate receipts, invalid annotations,
    /// exhausted capacity and failed device submissions.
    pub fn receive(
        &mut self,
        gpu: &LocalGpu,
        book: &Book,
        entry: Impression,
        block: u32,
    ) -> Result<Perception, MemoryError> {
        let words = self.receipt(book, entry)?;
        let reply = gpu.resolve(Program::Recall, &words, block)?;
        let (row, view) = self.confirm(&reply, entry, words[2])?;
        self.episodes.push(row);
        self.revision = book.journal().revision();
        self.updated = words[2];
        Ok(view)
    }

    /// Rank eligible memories for an immutable inspection or decision.
    /// The coordinator uses the current cut for the game. Earlier cuts are
    /// reserved for authorized historical inquiries and never supplement a
    /// resident’s current recall.
    ///
    /// # Errors
    /// Rejects mismatched scope, future cuts, invalid limits and device failures.
    pub fn inspect(
        &self,
        gpu: &LocalGpu,
        book: &Book,
        cue: CueV1,
        block: u32,
    ) -> Result<Recall, MemoryError> {
        let words = self.question(book, cue)?;
        let reply = gpu.resolve(Program::Recall, &words, block)?;
        wire::projection(&reply, cue)
    }

    /// Reinforce a memory once for a granted telling. Reinforcement refreshes
    /// recency, preserving the original fidelity curve and every lost detail.
    ///
    /// # Errors
    /// Rejects missing or foreign actions, duplicate tellings, unknown episodes,
    /// capacity exhaustion and failed submissions.
    pub fn recount(
        &mut self,
        gpu: &LocalGpu,
        book: &Book,
        telling: Retell,
        block: u32,
    ) -> Result<(), MemoryError> {
        let words = self.action(book, telling)?;
        let reply = gpu.resolve(Program::Recall, &words, block)?;
        let record = [telling.episode, telling.cause, words[2]];
        if self.tellings.len() >= TELLINGS || reply != record {
            return Err(SocietyError::Reply.into());
        }
        self.tellings.push(record);
        self.revision = book.journal().revision();
        self.updated = words[2];
        Ok(())
    }
}
