//! Bounded biographies on top of the confirmed event clock.
//!
//! The trusted coordinator keeps [Book] and [Session]s private. Historical
//! receipts describe what was disclosed. For a resident’s current perspective,
//! use [crate::recall::Memory::inspect] at the current cut.
//! Only a technical observer should receive [Book::diagnostics]. Knowledge
//! comes from receipts, independently of a person's participation in a fact.
use crate::{
    LocalGpu,
    clock::Clock,
    journal::{Command, Journal, JournalError},
    society::{Program, SocietyError},
};
use std::sync::{Arc, Weak};

mod archive;
pub use archive::DiagnosticPages;
mod storage;
#[cfg(test)]
mod tests;
mod wire;
use wire::Data;

const NONE: u32 = u32::MAX;
pub(crate) const LIMIT: usize = 68;
pub(crate) use storage::BOUND as BOOK_BYTES;

/// A failure leaves the previous root and its next draw unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The event clock or its journal failed.
    Journal(JournalError),
    /// Transport error, device refusal or inconsistent response.
    Device(SocietyError),
    /// Malformed storage, unbound event or reserved field value.
    Format,
    /// The candidate would exceed the fixed fact or receipt page.
    Capacity,
    /// A cursor, branch or reader is outside this session.
    Scope,
}

impl From<JournalError> for Error {
    fn from(value: JournalError) -> Self {
        Self::Journal(value)
    }
}

impl From<SocietyError> for Error {
    fn from(value: SocietyError) -> Self {
        Self::Device(value)
    }
}

/// Type of recorded participation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Kind {
    /// Continuous presence at one place.
    Stay = 1,
    /// Hiring of an actor by a target for an organization.
    Hire = 2,
}

/// Proposed annotation of a granted event at this command's deadline.
/// All IDs and optional values reserve u32::MAX for absence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fact {
    /// Unique clock ID on this path.
    pub event: u32,
    /// Activity recorded at that second.
    pub kind: Kind,
    /// Place ID.
    pub place: u32,
    /// Exclusive end of the participation, in seconds.
    pub until: u32,
    /// Same resident as the granted request.
    pub actor: u32,
    /// Second person, such as an employer.
    pub target: Option<u32>,
    /// Participating organization, such as a bakery.
    pub organization: Option<u32>,
    /// Smallest currency units.
    pub amount: Option<u32>,
    /// Earlier event ID in this ancestry.
    pub cause: Option<u32>,
}

/// A receipt discloses the activity, interval and place at the command's
/// deadline. Its mask grants additional fields independently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Notice {
    /// Private reference to the fact.
    pub event: u32,
    /// Recipient of this disclosure.
    pub reader: u32,
    /// Union of the field flags defined on this type.
    pub fields: u32,
    /// Reliability recorded in basis points.
    pub fidelity: u32,
    /// Firsthand observation in the original revision, or later report.
    pub direct: bool,
}

impl Notice {
    /// Identify the actor.
    pub const ACTOR: u32 = 1;
    /// Identify the target.
    pub const TARGET: u32 = 2;
    /// Identify the organization.
    pub const ORGANIZATION: u32 = 4;
    /// Include the amount.
    pub const AMOUNT: u32 = 8;
}

/// Atomic command with the annotations and disclosures to confirm together.
pub struct Change {
    /// New clock inputs and deadline.
    pub command: Command,
    /// Annotations in clock resolution order.
    pub facts: Vec<Fact>,
    /// Receipts delivered at this cut.
    pub notices: Vec<Notice>,
}

/// Participation in a fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    /// First person.
    Actor,
    /// Second person.
    Target,
    /// Associated organization.
    Organization,
}

/// Selection applied to the known fields of each fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Filter {
    /// Every accessible fact.
    All,
    /// A resident in either personal role.
    Person(u32),
    /// One role and the ID in its namespace.
    Role(Role, u32),
    /// Directed actor to target.
    Pair(u32, u32),
    /// Place ID.
    Place(u32),
    /// Direct consequences of an earlier event, for diagnostics.
    Cause(u32),
}

/// One historical window. Use identical bounds and filters across pages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Query {
    /// Membership criterion.
    pub filter: Filter,
    /// First second of the window.
    pub from: u32,
    /// Exclusive upper endpoint, at most one second after the knowledge cut.
    pub until: u32,
    /// Last second when a disclosure could be received.
    pub as_of: u32,
    /// Number of authorized rows, from 1 to 64.
    pub limit: u32,
}

/// Technical provenance, withheld from residents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Origin {
    /// Stable ID of this event.
    pub event: u32,
    /// Label of the branch that first recorded it.
    pub branch: u32,
    /// One-based revision of first publication.
    pub revision: u32,
    /// Clock phase of this event.
    pub phase: u32,
    /// Zero-based position in the clock decisions at this revision.
    pub sequence: u32,
    /// Earlier event that caused this one.
    pub cause: Option<u32>,
}

/// Projected fact. A missing field may be absent or undisclosed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Row {
    /// Present only in diagnostics.
    pub origin: Option<Origin>,
    /// Activity known to this reader.
    pub kind: Kind,
    /// First second of participation.
    pub at: u32,
    /// Exclusive end, clipped to the reader's horizon.
    pub until: u32,
    /// Place of participation.
    pub place: u32,
    /// First person, if disclosed.
    pub actor: Option<u32>,
    /// Second person, if disclosed.
    pub target: Option<u32>,
    /// Participating organization, if disclosed.
    pub organization: Option<u32>,
    /// Currency units, if disclosed.
    pub amount: Option<u32>,
}

/// An opaque position among authorized results of a single query.
pub struct Cursor {
    root: Weak<Data>,
    reader: u32,
    query: Query,
    skip: u32,
}

/// A chronological result without global positions or totals.
pub struct HistoryPage {
    /// Projected rows.
    pub rows: Vec<Row>,
    /// Available only if another authorized row exists.
    pub next: Option<Cursor>,
}

/// Privileged owner of a confirmed branch.
pub struct Book {
    branch: u32,
    journal: Journal,
    root: Arc<Data>,
}

/// Read-only perspective bound to one revision.
pub struct Session<'a> {
    book: &'a Book,
    gpu: &'a LocalGpu,
    reader: u32,
    block: u32,
}

impl Book {
    /// Start at the given clock instant with an empty history of annotations.
    ///
    /// # Errors
    /// Rejects reserved IDs, unsupported seconds and failed clock submissions.
    pub fn start(gpu: &LocalGpu, initial: Clock, branch: u32, block: u32) -> Result<Self, Error> {
        let now = initial.now;
        if branch == NONE || now >= u64::from(NONE) {
            return Err(Error::Format);
        }
        Ok(Self {
            branch,
            journal: Journal::start(gpu, initial, now, block)?,
            root: Arc::default(),
        })
    }

    // Transfer the private tables unchanged for a device-side receipt lookup.
    // Callers can check the owning branch without copying either table.
    pub(crate) fn evidence(&self, output: Option<&mut Vec<u32>>) -> u32 {
        if let Some(words) = output {
            self.root.encode(words);
        }
        self.branch
    }

    /// Privileged access to the complete event agenda and its decisions.
    #[must_use]
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    /// Advance the clock and confirm annotations as one publication.
    ///
    /// # Errors
    /// Rejects overflow, missing grants, invalid links and any failed device call.
    pub fn advance(&mut self, gpu: &LocalGpu, change: Change, block: u32) -> Result<(), Error> {
        *self = self.advanced(gpu, change, block)?;
        Ok(())
    }

    pub(crate) fn advanced(
        &self,
        gpu: &LocalGpu,
        change: Change,
        block: u32,
    ) -> Result<Self, Error> {
        let mut journal = self.journal.clone();
        let mut data = (*self.root).clone();
        journal.advance(gpu, change.command, block)?;
        data.append(&journal, self.branch, change.facts, change.notices)?;
        let root = data.confirm(gpu, &journal, journal.revision(), block)?;
        Ok(Self {
            branch: self.branch,
            journal,
            root,
        })
    }

    /// Copy a historical cut into a branch with a fresh caller-assigned ID.
    ///
    /// # Errors
    /// Rejects an invalid revision, reused parent ID or failed device query.
    pub fn fork(
        &self,
        gpu: &LocalGpu,
        branch: u32,
        revision: usize,
        block: u32,
    ) -> Result<Self, Error> {
        if branch == self.branch || branch == NONE {
            return Err(Error::Scope);
        }
        let mut fork = self.cut(gpu, revision, block)?;
        fork.branch = branch;
        Ok(fork)
    }

    pub(crate) fn cut(&self, gpu: &LocalGpu, revision: usize, block: u32) -> Result<Self, Error> {
        let journal = self.journal.prefix(revision).ok_or(Error::Scope)?;
        let root = self.root.confirm(gpu, &self.journal, revision, block)?;
        Ok(Self {
            branch: self.branch,
            journal,
            root,
        })
    }

    /// Audit the named resident's historical disclosures. A receipt can retain
    /// details the resident has since forgotten. Keep this session with the
    /// trusted coordinator and use [crate::recall::Memory] for current recall.
    ///
    /// # Errors
    /// Rejects the reserved diagnostic identity.
    pub fn reader<'a>(
        &'a self,
        gpu: &'a LocalGpu,
        reader: u32,
        block: u32,
    ) -> Result<Session<'a>, Error> {
        if reader == NONE {
            return Err(Error::Scope);
        }
        Ok(Session {
            book: self,
            gpu,
            reader,
            block,
        })
    }

    /// Open a privileged view of canonical facts and causal links.
    #[must_use]
    pub fn diagnostics<'a>(&'a self, gpu: &'a LocalGpu, block: u32) -> Session<'a> {
        Session {
            book: self,
            gpu,
            reader: NONE,
            block,
        }
    }
}

impl Session<'_> {
    fn offset(&self, query: Query, after: Option<&Cursor>) -> Result<u32, Error> {
        let Some(cursor) = after else {
            return Ok(0);
        };
        let same_root = cursor.root.ptr_eq(&Arc::downgrade(&self.book.root));
        if !same_root || cursor.reader != self.reader || cursor.query != query {
            return Err(Error::Scope);
        }
        Ok(cursor.skip)
    }

    /// Read the next page without consuming a draw or updating a receipt.
    ///
    /// # Errors
    /// Rejects mismatched cursors, invalid query bounds or a failed device call.
    pub fn page(&self, query: Query, after: Option<&Cursor>) -> Result<HistoryPage, Error> {
        let skip = self.offset(query, after)?;
        let request = self.request(query, skip);
        let output = self.gpu.resolve(Program::Biography, &request, self.block)?;
        self.decode(&output, query, skip)
    }
}

#[cfg(test)]
pub(crate) fn recall_sample() -> Book {
    // Transport tests only. This journal has a pending event and one refusal.
    Book {
        branch: 1,
        journal: crate::journal::tests::fixture(),
        root: Arc::default(),
    }
}
