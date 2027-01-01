//! External presentation of a committed turn, with one GPU-filtered packet per
//! authorization. The world coordinator owns the [Capture] and [PresentationLog].
//! Send a game consumer only its detached [Packet] and validated [Entry].
//! There is no path from a presentation response to a simulation command.
use crate::{
    LocalGpu,
    listeners::Acoustics,
    scene::dialogue::{Hearing, Speech},
    society::{
        Program,
        SocietyError::{self, Reply},
    },
    turns::{Conversation, TurnRecord, Will},
};

#[cfg(test)]
mod tests;
mod wire;

/// Trusted world binding, assigned once at the time of the turn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    /// Branch in the world journal.
    pub branch: u64,
    /// Revision that owns this event.
    pub revision: u64,
}

/// One submission. Accepted player input is a typed will in the cast order.
pub struct Input<'a> {
    /// World coordinates committed by the coordinator.
    pub scope: Scope,
    /// Presence and sound at this instant.
    pub scene: Acoustics<'a>,
    /// Typed proposals for the entire cast.
    pub wills: &'a [Will<'a>],
}

/// Immutable owner-side record. It may be captured without ever rendering it.
#[derive(Clone, Eq, PartialEq)]
pub struct Capture {
    scope: Scope,
    turn: TurnRecord,
}

impl Capture {
    /// Resolve the turn once. There is no constructor from editable display data.
    ///
    /// # Errors
    /// Propagates turn refusals, transport and reply errors.
    pub fn advance(
        gpu: &LocalGpu,
        conversation: &mut Conversation,
        input: Input<'_>,
        block: u32,
    ) -> Result<Self, SocietyError> {
        let turn = conversation.advance(gpu, input.scene, input.wills, block)?;
        Ok(Self {
            scope: input.scope,
            turn,
        })
    }

    /// Owner-only underlying fact and independent social agreement.
    #[must_use]
    pub fn turn(&self) -> &TurnRecord {
        &self.turn
    }

    /// Project one trusted authorization. Nonvocal actions, absence and unknown
    /// witnesses have no available line.
    ///
    /// # Errors
    /// Rejects invalid view keys, device failures and inconsistent packets.
    pub fn project(
        &self,
        gpu: &LocalGpu,
        view: View,
        block: u32,
    ) -> Result<Option<Packet>, SocietyError> {
        let request = wire::Projection::new(&self.turn, self.scope, view)?;
        let words = gpu.resolve(Program::Staging, &request.encode(), block)?;
        request.receive(&words)
    }
}

/// Authorization selected by the trusted game coordinator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Viewer {
    /// A renderer permitted to see the utterance and commercial wording.
    Presenter,
    /// A single witness, identified by persistent ID.
    Witness(u32),
}

/// Language of a finite catalog of approved templates.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    /// Brazilian Portuguese.
    PtBr,
    /// English.
    En,
}

/// Requested delivery register.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Style {
    /// Formal.
    Formal,
    /// Conversational.
    Casual,
}

/// One authorization with its independent logical presentation deadline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View {
    /// Authorized role or listener.
    pub viewer: Viewer,
    /// Positive perspective revision.
    pub version: u32,
    /// Language of the presentation.
    pub language: Language,
    /// Register of the presentation.
    pub style: Style,
    /// Inclusive deadline on the caller's presentation clock.
    pub deadline: u32,
}

/// Entire cache binding. Replay keeps all fields, including the observer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key {
    /// Originating branch and revision.
    pub scope: Scope,
    /// Global world fact.
    pub fact: u64,
    /// Exact presentation scope.
    pub view: View,
}

/// Read-only data slots available for an authorized commercial utterance.
/// The account and internal agreement evidence do not enter the packet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Values {
    /// Amount in minor units.
    pub amount: u32,
    /// Number of units.
    pub quantity: u32,
    /// Deadline in civil seconds.
    pub due: u32,
    /// Version of this proposal.
    pub version: u32,
}

/// Controlled slots for a spoken act. Resolve names by stable ID in this
/// revision. Format amounts and dates from their numeric values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Line {
    /// Resolved utterance with local scene references.
    pub speech: Speech,
    /// Global speaker ID.
    pub speaker: u32,
    /// Individual audience ID. None denotes the group.
    pub target: Option<u32>,
    /// Global ID of a person named as the topic.
    pub mentioned: Option<u32>,
    /// Commercial terms only if authorized.
    pub values: Option<Values>,
}

/// A witness receives a channel, never an original line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Content {
    /// Authorized rendering data.
    Line(Line),
    /// One personal auditory channel.
    Heard(Hearing),
}

/// Detached result of the device projection. Construction is private.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Packet {
    key: Key,
    content: Content,
}

impl Packet {
    /// Context to return unchanged.
    #[must_use]
    pub fn key(&self) -> Key {
        self.key
    }
    /// Copy the permitted data only.
    #[must_use]
    pub fn content(&self) -> Content {
        self.content
    }
    /// Supply a catalog label for the presentation validator.
    #[must_use]
    pub fn candidate<'a>(&self, label: &'a str) -> Candidate<'a> {
        Candidate {
            key: self.key,
            content: self.content,
            label,
        }
    }
}

/// Untrusted response. Every field must match the original envelope.
/// Only exact single-byte labels A and B select an approved template.
#[derive(Clone, Copy)]
pub struct Candidate<'a> {
    /// Echo of the request binding.
    pub key: Key,
    /// Echo of all controlled slots.
    pub content: Content,
    /// Opaque data, never presented or executed as text.
    pub label: &'a str,
}

/// One presentation event independent of the world's time.
#[derive(Clone, Copy)]
pub struct Delivery<'a> {
    /// External response, missing on failure.
    pub candidate: Option<Candidate<'a>>,
    /// Trusted logical time of delivery.
    pub received: u32,
}

/// Template to expand in the authorized game's catalog.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phrase {
    /// Built-in line for the committed act.
    Ready,
    /// First approved formulation.
    First,
    /// Second approved formulation.
    Second,
    /// Partial representation with no original words.
    Murmur,
}

/// Recorded presentation outcome.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cause {
    /// Approved label for the exact request.
    Approved,
    /// No response.
    Missing,
    /// Empty response.
    Empty,
    /// Malformed or unsupported label.
    Invalid,
    /// Arrived after the inclusive deadline.
    Late,
    /// Context or controlled fields differ.
    Crossed,
    /// Witness-only representation.
    Partial,
}

/// Bound output. Only slots from the original packet are available for display.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    packet: Packet,
    phrase: Phrase,
    cause: Cause,
    reused: bool,
}

impl Entry {
    /// The authorized packet.
    #[must_use]
    pub fn packet(&self) -> Packet {
        self.packet
    }
    /// Approved template, fallback, or partial rendering.
    #[must_use]
    pub fn phrase(&self) -> Phrase {
        self.phrase
    }
    /// Reason for the first stored decision.
    #[must_use]
    pub fn cause(&self) -> Cause {
        self.cause
    }
    /// Whether this request returned an earlier decision.
    #[must_use]
    pub fn reused(&self) -> bool {
        self.reused
    }
}

/// Private technical record of a single submission and its returned entry.
/// It may contain a rejected context. Never send it to the presentation consumer.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Attempt {
    input: [u32; 36],
    entry: Entry,
}

impl Attempt {
    /// Candidate envelope, receipt time, presence, length class and first byte.
    /// The full body of an overlong label is never retained.
    #[must_use]
    pub fn input(&self) -> &[u32; 36] {
        &self.input
    }
    /// Bound response for that submission, including the cache indicator.
    #[must_use]
    pub fn entry(&self) -> Entry {
        self.entry
    }
}

/// Owner's append-only page of up to 32 unique presentations.
/// Export pending attempts periodically with [Self::take_attempts].
#[derive(Default)]
pub struct PresentationLog {
    entries: Vec<Entry>,
    attempts: Vec<Attempt>,
}

impl PresentationLog {
    /// Number of committed presentations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// Whether no entry is recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Read a committed entry for owner-side replay.
    #[must_use]
    pub fn entry(&self, index: usize) -> Option<Entry> {
        self.entries.get(index).copied()
    }

    /// Export presentation-only receipts, including retries. The cache stays intact.
    #[must_use]
    pub fn take_attempts(&mut self) -> Vec<Attempt> {
        std::mem::take(&mut self.attempts)
    }

    fn publish(
        &mut self,
        p: &Packet,
        request: &[u32],
        reply: &[u32],
    ) -> Result<Entry, SocietyError> {
        let input = request
            .get(33..69)
            .ok_or(Reply)?
            .try_into()
            .map_err(|_| Reply)?;
        self.attempts
            .try_reserve(1)
            .map_err(|_| crate::Error::Shape)?;
        let entry = wire::commit(p, &mut self.entries, request, reply)?;
        self.attempts.push(Attempt { input, entry });
        Ok(entry)
    }

    /// Validate a reply or obtain the existing decision under the same key.
    /// A later attempt cannot replace the original entry.
    ///
    /// # Errors
    /// A full page on a cache miss, conflicting recordings, a transport failure
    /// or a damaged reply leaves the page unmodified.
    pub fn display(
        &mut self,
        gpu: &LocalGpu,
        p: &Packet,
        d: Delivery<'_>,
        block: u32,
    ) -> Result<Entry, SocietyError> {
        let words = wire::request(p, d, &self.entries);
        let result = gpu.resolve(Program::Staging, &words, block)?;
        self.publish(p, &words, &result)
    }
}
