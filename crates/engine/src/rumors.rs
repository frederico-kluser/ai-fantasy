//! A private history for one observer and one proposition about a promise.
//! Keep [Rumors], [Memory], [Report] and [Trace] in the trusted coordinator
//! with their branch and revision. Give a listener only their [Receipt] and
//! [Reading]. The creditor's willingness to offer credit never posts money.
use crate::{
    LocalGpu,
    loans::{Address, Change, Judgment, Notice, Opinion},
    recall::Remembered,
    scene::{Act, Topic, dialogue::Hearing},
    society::{Program, SocietyError},
    staging::Capture,
};

mod reply;
#[cfg(test)]
mod tests;
mod wire;

const HEAD: usize = 8;
const ROW: usize = 24;
const LIMIT: usize = 16;
const NONE: u32 = u32::MAX;
const BAD: SocietyError = SocietyError::Reply;
type Result<T> = std::result::Result<T, SocietyError>;

/// Local interpretation of performance at the deadline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Version {
    /// Performance by the deadline.
    Kept = 1,
    /// Late with no known justification.
    Missed,
    /// Late for a known reason.
    Explained,
}

/// Requested treatment of a remembered version. This technical annotation
/// is never available to a witness of the speech.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Style {
    /// Repeat the version with its recognized attribution, if any.
    Quote = 1,
    /// Leave out the original attribution.
    Anonymous,
    /// Omit a remembered explanation.
    Omit,
    /// Misremember an explanation as an unexplained default.
    Mistake,
    /// Deliberately portray an explained delay as unjustified.
    Lie,
    /// Withdraw the support given by the source.
    Retract,
    /// Replace the earlier statement with the remembered version.
    Correct,
}

/// Trusted direct observation already authorized by world perception.
#[derive(Clone, Copy)]
pub struct Observation {
    /// Second when this person perceived the event.
    pub at: u32,
    /// Global fact of reception or direct observation.
    pub fact: u64,
    /// Underlying incident, when known in the technical archive.
    pub occurrence: Option<u64>,
    /// Only the version known to the observer.
    pub version: Version,
    /// Precision at reception in basis points.
    pub fidelity: u32,
}

/// One confirmed episode from a private FUT-05 recall in this branch.
/// The coordinator attests the owner, cut and meaning of the remembered fact.
#[derive(Clone, Copy)]
pub struct Recalled {
    /// Private projection from the authorized memory.
    pub episode: Remembered,
    /// Immutable technical fact associated with that episode.
    pub fact: u64,
    /// Occurrence associated with the fact, if identified.
    pub occurrence: Option<u64>,
    /// Meaning the resident learned.
    pub version: Version,
}

/// Receiver's private input to the confirmation of one report.
#[derive(Clone, Copy)]
pub struct Reception {
    /// Signed trust in the identifiable immediate speaker.
    pub trust: i32,
    /// Explicit previous local receipt for a withdrawal or correction.
    pub target: Option<u32>,
}

/// Historical copy at reception, with no technical root or hidden explanation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// One-based episode number for this person and proposition.
    pub id: u32,
    /// World second at which the statement was heard or directly observed.
    pub at: u32,
    /// Identified speaker, absent for a firsthand observation.
    pub speaker: Option<u32>,
    /// Recognized origin of the assertion, when retained.
    pub source: Option<u32>,
    /// Allegation, absent in a withdrawal.
    pub version: Option<Version>,
    /// Explicit local reference to the statement being replaced.
    pub target: Option<u32>,
    /// Precision in basis points at reception.
    pub fidelity: u32,
    /// Initial strength before grouping and replacement.
    pub weight: u32,
}

/// Technical causal links. Never expose this type to listeners.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Trace {
    /// Resident holding this receipt.
    pub owner: u32,
    /// Local number of this reception.
    pub id: u32,
    /// Global fact of observation or speech.
    pub fact: u64,
    /// Time of receipt.
    pub at: u32,
    /// First observer and first fact.
    pub root: (u32, u64),
    /// Previous speaker and local receipt in the speaker's journal.
    pub previous: Option<(u32, u32)>,
    /// Underlying occurrence, if known.
    pub occurrence: Option<u64>,
    /// Technical classification, absent for observations.
    pub style: Option<Style>,
}

/// One observable revision, including the before and after credit answers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    /// Local evidence used for this revision.
    pub receipt: u32,
    /// Previous willingness to offer credit.
    pub before: Act,
    /// New willingness to offer credit.
    pub after: Act,
    /// Change in the active assessment before clipping.
    pub delta: i32,
}

/// Personal result for one authorized cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reading {
    /// Winning version, absent for uncertainty or no evidence.
    pub accepted: Option<Version>,
    /// Summed support for kept, missed and explained in that order.
    pub weights: [u32; 3],
    /// Number of contributing sources after grouping.
    pub origins: u32,
    /// Loan assessment including willingness to offer credit.
    pub judgment: Judgment,
    /// Last change in the accepted version through this cut.
    pub decision: Option<Decision>,
}

/// Owner-only episode. Its private receipt cannot be edited into a new source.
#[derive(Clone)]
pub struct Memory {
    row: [u32; ROW],
    copy: Receipt,
    trace: Trace,
}

/// Single sealed statement, shared by all potential listeners of this turn.
pub struct Report {
    capture: Capture,
    body: [u32; 18],
}

impl Report {
    /// Bind a statement to the selected speaker's remembered episode and a
    /// committed TELL about the evaluated person. No hearing is inferred here.
    ///
    /// # Errors
    /// Returns a refusal for lost details, a stale or alien memory, an
    /// unsupported edit or an incompatible turn. Propagates device failures.
    pub fn speak(
        gpu: &LocalGpu,
        capture: &Capture,
        memory: &Memory,
        style: Style,
        block: u32,
    ) -> Result<Self> {
        let input = wire::speak(capture, memory, style);
        let out = gpu.resolve(Program::Rumors, &input, block)?;
        let body = reply::message(&input, &out)?;
        Ok(Self {
            capture: capture.clone(),
            body,
        })
    }
}

/// A coordinator-owned private journal with no access to another person's
/// receipts or to settlement. Clone it to compare continuations.
#[derive(Clone)]
pub struct Rumors {
    words: Vec<u32>,
    memories: Vec<Memory>,
    state: Reading,
}

impl Rumors {
    /// Open an empty proposition with directed stable trust in basis points.
    ///
    /// # Errors
    /// Rejects invalid bindings, out-of-range trust and device failures.
    pub fn open(
        gpu: &LocalGpu,
        address: Address,
        creditor: u32,
        stable: i32,
        block: u32,
    ) -> Result<Self> {
        Self::resolve(gpu, wire::start(address, creditor, stable), block)
    }

    fn resolve(gpu: &LocalGpu, words: Vec<u32>, block: u32) -> Result<Self> {
        let out = gpu.resolve(Program::Rumors, &words, block)?;
        let report = reply::journal(&words, &out)?;
        let state = report.assess(gpu, &words, block)?;
        Ok(Self {
            words,
            state,
            memories: report.memories,
        })
    }

    fn append(&mut self, gpu: &LocalGpu, row: [u32; ROW], block: u32) -> Result<u32> {
        let mut words = self.words.clone();
        words.extend(row);
        let next = Self::resolve(gpu, words, block)?;
        let id = next.memories.last().ok_or(BAD)?.copy.id;
        *self = next;
        Ok(id)
    }

    /// Record a confirmed direct perception in chronological order.
    ///
    /// # Errors
    /// Rejects duplicate facts, lost details, order violations and device errors.
    pub fn observe(&mut self, gpu: &LocalGpu, event: Observation, block: u32) -> Result<u32> {
        self.append(gpu, wire::own(self.address(), event, 512), block)
    }

    /// Bind a private recall of a direct debt or promise to its known meaning.
    ///
    /// # Errors
    /// Rejects reports passed as observations, other topics, unavailable details
    /// and any error of [Self::observe].
    pub fn remember(&mut self, gpu: &LocalGpu, recall: Recalled, block: u32) -> Result<u32> {
        self.append(gpu, wire::recalled(self.address(), recall), block)
    }

    /// Submit this person's actual hearing and receive the local receipt ID.
    /// Partial, absent or foreign hearings create no claim.
    ///
    /// # Errors
    /// Rejects inaccessible content, invalid references and device failures.
    pub fn hear(
        &mut self,
        gpu: &LocalGpu,
        report: &Report,
        how: Reception,
        block: u32,
    ) -> Result<u32> {
        let view = report.capture.turn().witness(self.address().observer);
        let row = wire::heard(&report.body, view, how)?;
        self.append(gpu, row, block)
    }

    /// Authorized history at the inclusive second. No reinforcement or posting.
    ///
    /// # Errors
    /// Propagates device and decoding failures.
    pub fn at(&self, gpu: &LocalGpu, second: u32, block: u32) -> Result<Reading> {
        let mut words = self.words.clone();
        words[1] = second;
        Self::resolve(gpu, words, block).map(|r| r.state)
    }

    /// Identity of the private journal.
    #[must_use]
    pub fn address(&self) -> Address {
        wire::address(&self.words)
    }

    /// Latest personal assessment.
    #[must_use]
    pub fn state(&self) -> Reading {
        self.state
    }

    /// Owner-only immutable input for a speech attempt.
    #[must_use]
    pub fn memory(&self, id: u32) -> Option<&Memory> {
        self.memories.get(id.checked_sub(1)? as usize)
    }

    /// Private historical receipt as perceived at the original instant.
    #[must_use]
    pub fn copy(&self, id: u32) -> Option<Receipt> {
        self.memory(id).map(|m| m.copy)
    }

    /// Technical cause for the coordinator, independent of acceptance.
    #[must_use]
    pub fn trace(&self, id: u32) -> Option<Trace> {
        self.memory(id).map(|m| m.trace)
    }

    /// Archive confirmed inputs in a private HCR1 section.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        wire::save(&self.words)
    }

    /// Check and replay a private section from trusted authenticated storage.
    ///
    /// # Errors
    /// Rejects corrupt framing, invalid histories and device failures.
    pub fn reopen(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Result<Self> {
        Self::resolve(gpu, wire::parse(bytes)?, block)
    }
}
