//! Read-only recognition of documented patterns in one confirmed branch.
//!
//! The coordinator owns the [Sources], [Reply] and bound [Session]. Only
//! detached [Finding]s for the authorized perspective go to the consumer.
//! These describe an existing history. A query creates no event or mission.
use crate::{
    LocalGpu,
    biography::{self, Book, Filter, Role},
    loans::Contract,
    routines::Routine,
    rumors::{Rumors, Version},
    society::{Program, SocietyError},
};
mod answer;
mod projection;
#[cfg(test)]
mod tests;
mod wire;
pub use answer::{Opportunity, Reply};

const NONE: u32 = u32::MAX;
const SIZE: usize = 42;
const LIMIT: usize = 32;
type Checked<T> = Result<T, Error>;

/// Discovery failure. No partial projection is returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Invalid authorization or inconsistent reference.
    Scope,
    /// More evidence than the fixed profile supports.
    Capacity,
    /// Failure in the indexed historical read.
    History(biography::Error),
    /// Failure while resolving an act or querying the device.
    Device(SocietyError),
    /// Malformed or insufficiently redacted projection.
    Reply,
}
impl From<SocietyError> for Error {
    fn from(value: SocietyError) -> Self {
        Self::Device(value)
    }
}
impl From<biography::Error> for Error {
    fn from(value: biography::Error) -> Self {
        Self::History(value)
    }
}

/// Supported predicates. Each has a distinct evidentiary requirement.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// A funded debt, including a settlement in the requested window.
    Debt = 1,
    /// An outstanding balance strictly beyond its current deadline.
    Breach,
    /// A later refusal caused by the cited private assessment.
    Refusal,
    /// Incompatible accounts delivered to the same person.
    Contested,
}

/// Inclusive window. Events entering the result must be known by the cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Query {
    /// Earliest included second. Outstanding debts may have begun earlier.
    pub from: u32,
    /// Latest included second on the confirmed biography clock.
    pub as_of: u32,
    /// First pattern in the returned ordering.
    pub prefer: Kind,
}

/// Independently corroborated employment, never by itself a cause of refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Employment {
    /// Identified employer.
    pub employer: u32,
    /// Workplace from the hiring fact.
    pub place: u32,
    /// Beginning of the relationship.
    pub hired_at: u32,
    /// Technical event identifier, absent for personal readers.
    pub event: Option<u32>,
}

/// Technical references to the financed sale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Financing {
    /// First request in the agreement.
    pub request: u64,
    /// Operation that confirmed delivery.
    pub collection: u32,
}

/// Technical report links, omitted entirely for personal readers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lineage {
    /// Global event of this perception.
    pub fact: u64,
    /// First observer and technical fact.
    pub root: (u32, u64),
    /// Local receipt number in the identified speaker's journal.
    pub previous: Option<u32>,
    /// Underlying event, if known to the archive.
    pub occurrence: Option<u64>,
}

/// A particular allegation. Receipt proves exposure to a version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Claim {
    /// Observer's local receipt.
    pub receipt: u32,
    /// Reception second.
    pub at: u32,
    /// Identified speaker, absent for a direct observation.
    pub speaker: Option<u32>,
    /// Source recognized by the listener.
    pub source: Option<u32>,
    /// What the listener heard or observed.
    pub version: Version,
    /// Local reference explicitly corrected.
    pub target: Option<u32>,
    /// Restricted technical provenance.
    pub diagnostics: Option<Lineage>,
}

/// The evidence sequence and status of one result at the requested cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Evidence {
    /// Confirmed financing. A remaining amount of zero records settlement.
    Balance {
        /// Outstanding minor units at this cut.
        remaining: u32,
        /// Inclusive deadline after applicable amendments.
        due: u32,
        /// Restricted identifiers for linking the request and delivery.
        origin: Option<Financing>,
    },
    /// The cited assessment crossed the personal lending threshold.
    Refusal {
        /// Perceived harm used by the decision.
        cause: Claim,
        /// Actual change in assessment before clipping.
        delta: i32,
        /// Global reply fact, for technical callers only.
        reply: Option<u64>,
    },
    /// Two incompatible assertions. The query adjudicates neither.
    Contested {
        /// Earlier receipt.
        left: Claim,
        /// Later receipt.
        right: Claim,
    },
}

/// One fully authorized result. There are no global positions or omitted counts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Finding {
    /// Predicate that matched.
    pub kind: Kind,
    /// Start of the evidence interval.
    pub from: u32,
    /// Inclusive end, clipped to the knowledge cut.
    pub through: u32,
    /// Debtor or evaluated person.
    pub subject: u32,
    /// Creditor for a balance, private evaluator for a social result.
    pub observer: u32,
    /// Employment known to this reader and confirmed at the start.
    pub context: Option<Employment>,
    /// Causal evidence separate from contextual associations.
    pub evidence: Evidence,
}

/// Immutable coordinator inputs for one contract and one perceived proposition.
/// Bind these to the same branch before opening any sessions. A contract in
/// an ancestor may remain in a child after a biography fork.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    /// Indexed event genealogy and the maximum knowledge cut.
    pub history: &'a Book,
    /// Financial journal, including all amendments and payments so far.
    pub contract: &'a Contract,
    /// The proposition key is the initial request of this contract.
    pub news: &'a Rumors,
    /// Optional corroborating employment of the evaluated worker.
    pub routine: Option<&'a Routine<'a>>,
    /// Up to eight captured decisions to examine, in any order.
    pub replies: &'a [Reply],
}

/// Fixed authorization on one immutable collection of historical inputs.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    sources: Sources<'a>,
    viewer: u32,
}

impl<'a> Sources<'a> {
    /// Open one historical perspective. Only the coordinator assigns it.
    ///
    /// # Errors
    /// Rejects the reserved technical identity.
    pub fn reader(self, viewer: u32) -> Checked<Session<'a>> {
        if viewer == NONE {
            return Err(Error::Scope);
        }
        Ok(Session {
            sources: self,
            viewer,
        })
    }

    /// Open a technical session for an explicitly authorized diagnostic.
    #[must_use]
    pub fn diagnostics(self) -> Session<'a> {
        Session {
            sources: self,
            viewer: NONE,
        }
    }
}

impl Session<'_> {
    fn index(&self, gpu: &LocalGpu, query: Query, block: u32) -> Checked<Vec<biography::Row>> {
        let book = self.sources.history;
        let reader = if self.viewer == NONE {
            book.diagnostics(gpu, block)
        } else {
            book.reader(gpu, self.viewer, block)?
        };
        let filter = Filter::Role(Role::Actor, self.sources.contract.terms().debtor);
        let lookup = biography::Query {
            filter,
            from: query.from,
            until: query.as_of.checked_add(1).ok_or(Error::Scope)?,
            as_of: query.as_of,
            limit: 64,
        };
        let page = reader.page(lookup, None)?;
        if page.next.is_some() {
            return Err(Error::Capacity);
        }
        Ok(page.rows)
    }

    /// Resolve authorized balances, evidence, duplicate elimination and
    /// presentation order on the device using the biography actor index.
    ///
    /// # Errors
    /// Rejects future cuts, inverted intervals, excess capacity, invalid
    /// projections and transport errors. The branch stays unchanged.
    pub fn find(&self, gpu: &LocalGpu, query: Query, block: u32) -> Checked<Vec<Finding>> {
        if self.sources.replies.len() > 8 {
            return Err(Error::Capacity);
        }
        let history = self.index(gpu, query, block)?;
        let input = wire::request(*self, query, &history)?;
        let output = gpu.resolve(Program::Stories, &input, block)?;
        projection::read(&input, &output)
    }
}
