//! A contested turn on the event clock. [Encounter] is the private record for
//! the simulation owner. Give a character only their detached [Witness].
//! Dialogue never requires a text model.

use crate::{
    Call, Error, LocalGpu, Refusal, Rule,
    clock::Tick,
    planning::{Intent, MealPlan},
    resident::{Emotion, Perception, Resident, Signal},
    scene::{
        Act, Object, Tone, Topic, Volume,
        dialogue::{Hearing, Speech},
    },
};

#[cfg(test)]
pub(crate) mod tests;
mod wire;
pub(crate) use wire::valid_reply;

/// Local scene coordinates and the clock phases reserved for this encounter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meeting {
    /// World second corresponding to local tick zero.
    pub origin: u64,
    /// Local fact ID for this turn. Reserve a distinct ID for each spoken act.
    pub fact: u32,
    /// Place at which this conversation can be heard.
    pub place: u32,
    /// Local thing ID naming food in this scene.
    pub food: u32,
    /// Clock phase carrying bids to speak.
    pub speech_phase: u32,
    /// Distinct clock phase for interruptions of this conversation.
    pub interrupt_phase: u32,
}

/// One cast slot with the resident's confirmed state and meal intention.
#[derive(Clone, Copy)]
pub struct Participant<'a> {
    /// Private emotional state at the turn.
    pub person: &'a Resident,
    /// Decision of that same resident at that instant. Includes their place.
    pub plan: &'a MealPlan,
    /// Position in whole metres along the shared local axis of this place.
    pub position: u32,
}

/// Authoritative occurrence. The layout of [Speech] uses local cast indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No bid resulted in speech.
    Quiet,
    /// One granted clock event resulted in a spoken act.
    Spoken {
        /// World event ID of the successful bid.
        event: u64,
        /// Authorized presentation of the act.
        speech: Speech,
    },
    /// A granted interruption returned the cast to their own routines.
    Interrupted {
        /// World event ID of the interruption.
        event: u64,
    },
}

/// One person's detached view. A fragment has only a local fact and tick.
/// No view links back to the cast, to other views or to the actual speech.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Witness {
    /// Hearing channel and the listener's interpretation, if available.
    pub hearing: Hearing,
    /// Only a direct listener receives a copy for [LocalGpu::advance_residents].
    pub perception: Option<Perception>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Member {
    id: u32,
    view: Witness,
    resume: Option<Intent>,
}

/// Retain this complete record in the trusted world history.
#[derive(Clone, PartialEq, Eq)]
pub struct Encounter {
    pub(crate) place: u32,
    at: u64,
    outcome: Outcome,
    cast: Vec<Member>,
}

impl std::fmt::Debug for Participant<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Participant").finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Encounter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Encounter").finish_non_exhaustive()
    }
}

impl Encounter {
    /// World time of this turn, independent of the scene's local tick.
    #[must_use]
    pub fn at(&self) -> u64 {
        self.at
    }

    /// Original occurrence for an authorized presenter or archive.
    #[must_use]
    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    /// Resolve a local [Speech] author or target bit to a global resident ID.
    #[must_use]
    pub fn person(&self, slot: u8) -> Option<u32> {
        self.cast.get(usize::from(slot)).map(|member| member.id)
    }

    /// Detached hearing for a global ID. An unknown resident has no view.
    #[must_use]
    pub fn witness(&self, id: u32) -> Option<Witness> {
        self.cast.iter().find(|m| m.id == id).map(|m| m.view)
    }

    /// Private intention returned to the scheduler when this person is free.
    /// Keep the original meal plan for any associated route.
    #[must_use]
    pub fn resume(&self, id: u32) -> Option<Intent> {
        self.cast.iter().find(|m| m.id == id)?.resume
    }
}

/// Failure before publishing an occurrence or any personal view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterError {
    /// Unsupported shape, unconfirmed resident, stale snapshot or damaged reply.
    Transport(Error),
    /// Rejection of the whole turn by the GPU.
    Refused(Refusal),
}

impl From<Error> for EncounterError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

impl LocalGpu {
    /// Resolve a turn without consuming food or applying personal memories.
    /// The cast's order defines stable scene slots 0 through 7. Reserve distinct
    /// phases for bids and interrupts. Bring the clock to the exact instant
    /// of these events and pass the resulting [Tick] once for this turn.
    ///
    /// # Errors
    /// The person must match the plan's complete input snapshot. Accepts 1 to 8
    /// distinct participants, up to 16 resolutions and blocks of 64, 128 or
    /// 256 threads. Unknown phases are ignored. An invalid relevant event,
    /// time, local ID, transport or reply aborts the entire turn.
    pub fn encounter(
        &self,
        tick: &Tick,
        meeting: Meeting,
        cast: &[Participant<'_>],
        block: u32,
    ) -> Result<Encounter, EncounterError> {
        let call = meeting.request(tick, cast)?;
        let replies = self.evaluate(&[call], block)?;
        let [reply] = replies.as_slice() else {
            return Err(Error::Reply.into());
        };
        if let Some(reason) = reply.refusal {
            return Err(EncounterError::Refused(reason));
        }
        Ok(Encounter::decode(meeting.place, &reply.values)?)
    }
}
