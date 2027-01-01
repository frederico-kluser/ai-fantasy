//! Independent initiatives, acoustics and negotiated replies on the GPU.
//!
//! The coordinator owns [Conversation] and [TurnRecord], including proposals
//! and replay diagnostics. Give each listener only their detached [Receipt].
use crate::{
    Error, LocalGpu,
    appraisal::Reaction,
    listeners::{Acoustics, Draw, Search, Turn},
    scene::{
        Act, Volume,
        dialogue::{Hearing, Speech},
    },
    society::{
        Program,
        SocietyError::{self, Reply},
    },
};

mod commit;
#[cfg(test)]
mod tests;
mod wire;

type Checked<T> = Result<T, SocietyError>;
const NONE: u32 = u32::MAX;
const CAST: usize = 23;

/// Stable scene clock and namespace. IDs reserve `u32::MAX` for missing values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SceneV1 {
    /// Unique scene within the world's branch.
    pub id: u32,
    /// World second of local tick zero.
    pub origin: u32,
    /// Seconds per tick, one through 3600.
    pub step: u32,
    /// First local tick.
    pub tick: u32,
    /// First local fact number.
    pub fact: u32,
    /// Key for the listener draws.
    pub seed: u64,
}

/// Proposed financed purchase. Validation of mandates and balances is separate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Proposal {
    /// Proposed debtor account.
    pub account: u32,
    /// Item ID in the world catalog.
    pub good: u32,
    /// Positive number of units.
    pub quantity: u32,
    /// Total principal in minor units.
    pub amount: u32,
    /// Exclusive deadline in world seconds for accepting this version.
    pub due: u32,
}

/// Social terms recorded before any economic validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terms {
    /// Creditor's persistent ID.
    pub creditor: u32,
    /// Debtor's persistent ID.
    pub debtor: u32,
    /// Proposed debtor account.
    pub account: u32,
    /// Item ID.
    pub good: u32,
    /// Proposed number of units.
    pub quantity: u32,
    /// Proposed principal.
    pub amount: u32,
    /// Payment deadline in world seconds.
    pub due: u32,
    /// One for the original request. Each counteroffer advances the version.
    pub version: u32,
}

/// One person's goal for this instant. A pending reply competes independently.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Intention {
    /// Yield unless invited to respond.
    Wait,
    /// Ask about a member of the cast.
    Ask {
        /// Persistent ID or the whole group.
        listener: Option<u32>,
        /// Person mentioned by persistent ID.
        about: u32,
    },
    /// Make an announcement or address one listener.
    Tell {
        /// Persistent ID or the whole group.
        listener: Option<u32>,
        /// Person mentioned by persistent ID.
        about: u32,
    },
    /// Seek credit.
    Request {
        /// Prospective creditor.
        creditor: u32,
        /// Initial terms.
        proposal: Proposal,
    },
    /// Deliberately decline to speak.
    Silent,
    /// Leave this conversation.
    Leave,
}

/// Private decision inputs in basis points unless specified. The coordinator
/// supplies only knowledge available to this person at the scheduled instant.
#[derive(Clone, Copy)]
pub struct Will<'a> {
    /// Persistent ID from the cast.
    pub person: u32,
    /// Proposed initiative.
    pub intent: Intention,
    /// Priority on the attention slot.
    pub urgency: u32,
    /// Intended vocal volume.
    pub volume: Volume,
    /// Willingness to listen, independently of physical audibility.
    pub listening: bool,
    /// Personal limit in minor units.
    pub resources: u32,
    /// Pressure of existing obligations.
    pub obligation: u32,
    /// Directed trust in the interlocutor, signed.
    pub trust: i32,
    /// Accessible memory contribution, signed.
    pub recollection: i32,
    /// Pressure against participating.
    pub social_cost: u32,
    /// Optional private appraisal of this person at this instant.
    pub reaction: Option<&'a Reaction>,
}
impl Will<'_> {
    /// Neutral listener with no initiative and no available resources.
    #[must_use]
    pub fn idle(person: u32) -> Self {
        Self {
            person,
            intent: Intention::Wait,
            urgency: 0,
            volume: Volume::Normal,
            listening: true,
            resources: 0,
            obligation: 0,
            trust: 0,
            recollection: 0,
            social_cost: 0,
            reaction: None,
        }
    }
}

/// Private attention diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    /// No bid for the floor.
    Idle,
    /// This person won the floor.
    Selected,
    /// A competing proposal won.
    Outbid,
    /// The single reply slot was occupied.
    Busy,
    /// Either party already left.
    Departed,
}

/// Detached personal projection. Only direct addressees can receive terms.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Personal channel including interpreted tone when known.
    pub hearing: Hearing,
    /// Identified speaker.
    pub speaker: Option<u32>,
    /// Understood act.
    pub act: Option<Act>,
    /// Person heard as the topic.
    pub mentioned: Option<u32>,
    /// Private terms received.
    pub terms: Option<Terms>,
}

/// Immutable social evidence for the coordinator. Authorization and financial
/// settlement are independent. Retain the branch and revision alongside it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Agreement {
    origin: u64,
    proposal: u64,
    acceptance: u64,
    at: u32,
    terms: Terms,
}

impl Agreement {
    /// Original request, even across interruptions and counteroffers.
    #[must_use]
    pub fn origin(self) -> u64 {
        self.origin
    }
    /// Request or counteroffer whose terms were accepted.
    #[must_use]
    pub fn proposal(self) -> u64 {
        self.proposal
    }
    /// Later fact confirming the acceptance was heard.
    #[must_use]
    pub fn acceptance(self) -> u64 {
        self.acceptance
    }
    /// World second of acceptance.
    #[must_use]
    pub fn at(self) -> u32 {
        self.at
    }
    /// Mutually heard terms. The copy does not alter the agreement.
    #[must_use]
    pub fn terms(self) -> Terms {
        self.terms
    }
}

impl std::fmt::Debug for Agreement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Agreement").finish_non_exhaustive()
    }
}

/// Coordinator's original record, including nonverbal actions.
#[derive(Clone, Eq, PartialEq)]
pub struct TurnRecord {
    /// Global fact key, scene ID in the high word and local fact in the low word.
    pub id: u64,
    /// Scheduled world second.
    pub at: u32,
    /// Occupied local ticks.
    pub duration: u32,
    /// Acting person, absent on an idle tick.
    pub speaker: Option<u32>,
    /// Individually addressed person.
    pub target: Option<u32>,
    /// Resolved act including silence or departure.
    pub act: Act,
    /// Original voice for an authorized presenter.
    pub speech: Option<Speech>,
    /// Earlier world fact answered, potentially across interruptions.
    pub in_reply_to: Option<u64>,
    /// Whether the selected initiative interrupted a pending reply.
    pub interrupted: bool,
    /// Terms attached to this turn.
    pub terms: Option<Terms>,
    agreement: Option<Agreement>,
    cast: Vec<u32>,
    reasons: Vec<Reason>,
    resume: u32,
    records: Vec<(u32, Receipt, Option<Draw>)>,
}

impl TurnRecord {
    /// Mutually heard social agreement. No transfer or obligation is booked.
    #[must_use]
    pub fn agreement(&self) -> Option<Agreement> {
        self.agreement
    }

    /// Persistent ID corresponding to a scene slot.
    #[must_use]
    pub fn person(&self, slot: u8) -> Option<u32> {
        self.cast.get(slot as usize).copied()
    }
    fn index(&self, person: u32) -> Option<usize> {
        self.cast.iter().position(|&id| id == person)
    }
    /// Coordinator-only diagnostic for a cast member.
    #[must_use]
    pub fn reason(&self, person: u32) -> Option<Reason> {
        Some(self.reasons[self.index(person)?])
    }
    /// Whether the person's agenda may resume at the next scheduled second.
    #[must_use]
    pub fn resumed(&self, person: u32) -> Option<bool> {
        Some(self.resume & (1 << self.index(person)?) != 0)
    }
    /// Personal receipt, absent for unknown IDs and nonvocal actions.
    #[must_use]
    pub fn witness(&self, person: u32) -> Option<Receipt> {
        Some(self.records.iter().find(|r| r.0 == person)?.1)
    }
    /// Technical receipt for the acoustic draw, when attempted.
    #[must_use]
    pub fn draw(&self, person: u32) -> Option<Draw> {
        self.records.iter().find(|r| r.0 == person)?.2
    }
}

impl std::fmt::Debug for TurnRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TurnRecord")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Confirmed scene continuation. Branch by cloning it before advancing.
#[derive(Clone, Eq, PartialEq)]
pub struct Conversation {
    state: Vec<u32>,
    at: u32,
}

impl std::fmt::Debug for Conversation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Conversation").finish_non_exhaustive()
    }
}

impl Conversation {
    /// Open a scene with one through eight participants in stable slot order.
    ///
    /// # Errors
    /// Rejects invalid identifiers, clocks, geometry or device replies.
    pub fn open(gpu: &LocalGpu, scene: SceneV1, cast: &[u32], block: u32) -> Checked<Self> {
        Self::validate(gpu, wire::initial(scene, cast)?, block)
    }
    fn validate(gpu: &LocalGpu, state: Vec<u32>, block: u32) -> Checked<Self> {
        let mut words = vec![0];
        words.extend_from_slice(&state);
        let result = gpu.resolve(Program::Turns, &words, block)?;
        let &[at] = result.as_slice() else {
            return Err(Reply);
        };
        Ok(Self { state, at })
    }

    /// Next world second reserved by this scene.
    #[must_use]
    pub fn next_second(&self) -> u32 {
        self.at
    }

    /// Person holding the next response, if any.
    #[must_use]
    pub fn awaiting(&self) -> Option<u32> {
        self.cast().get(self.state[11] as usize).copied()
    }

    fn cast(&self) -> &[u32] {
        &self.state[CAST..]
    }

    /// Serialize the private HCT1 continuation. Integrity requires trusted storage.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        wire::seal(&self.state)
    }

    /// Reopen a saved continuation and validate its clock and bindings on device.
    ///
    /// # Errors
    /// Refuses corruption, invalid state or transport and device failures.
    pub fn restore(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Checked<Self> {
        Self::validate(gpu, wire::unseal(bytes)?, block)
    }

    /// Submit one private will per cast slot and one acoustic snapshot.
    /// Publish only after confirmed arbitration, hearing and scheduling.
    ///
    /// # Errors
    /// All shape, device, transport and decoding failures preserve the old state.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        scene: Acoustics<'_>,
        wills: &[Will<'_>],
        block: u32,
    ) -> Checked<TurnRecord> {
        let mut input = wire::request(self, wills)?;
        let draft = gpu.resolve(Program::Turns, &input, block)?;
        let record = wire::decode(self, &draft)?;
        let channels = if let Some(speech) = record.speech {
            let turn = Turn {
                speech,
                cast: self.cast(),
                seed: wire::pair(self.state[7], self.state[6]),
                search: Search::Indexed,
                page_size: 16,
            };
            let audience = gpu.listeners(scene, turn, block)?;
            wire::channels(&audience, scene.people)?
        } else {
            Vec::new()
        };
        wire::confirm(&mut input, &channels);
        let reply = gpu.resolve(Program::Turns, &input, block)?;
        let (state, record) = commit::finish(self, record, &draft, &channels, &reply)?;
        *self = state;
        Ok(record)
    }
}
