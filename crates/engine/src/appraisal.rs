//! Private, civil-time reactions to a resident's own perceptions.
//!
//! The world owner keeps the inputs, [Mind], and [Reaction] secret. A listener
//! may receive only the detached [Cue] for their own confirmed encounter.
//! Assign a fresh receipt number in one stable namespace per mind. Retain it
//! on replay. When using [crate::recall::Memory] alone, use its episode IDs.
use crate::{
    LocalGpu, Refusal,
    encounter::{Encounter, Outcome},
    resident::Perception,
    scene::{Act, dialogue::Hearing},
    society::{Program, SocietyError},
};
#[cfg(test)]
mod tests;
mod wire;

type Result<T> = std::result::Result<T, SocietyError>;

/// One interpretation known at delivery, without any hidden author ID.
/// Ratings use basis points. The coordinator supplies the channel and
/// exercise number from the confirmed event on this resident's branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Local receipt, including the recognized source if known.
    pub receipt: Perception,
    /// Act as understood by the recipient.
    pub act: Act,
    /// Signed effect on the person's goal.
    pub impact: i32,
    /// Share of perceived responsibility assigned to oneself.
    pub own: u32,
    /// Share assigned to others. The two shares sum to at most 10,000.
    pub external: u32,
    /// Perceived public exposure.
    pub exposure: u32,
    /// Departure from expectation.
    pub novelty: u32,
    /// Confidence in this interpretation.
    pub confidence: u32,
    /// Future threat as assessed by the recipient.
    pub risk: u32,
    /// Unique local practice ID. Zero for an ordinary perception.
    pub exercise: u32,
    /// Signed self-control signal, ±5,000 or ±10,000. Zero without exercise.
    pub practice: i32,
    /// Firsthand experience, as opposed to a report.
    pub direct: bool,
}

/// Private decomposition before simultaneous summation and saturation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    /// Original receipt number.
    pub id: u64,
    /// Magnitude after fidelity and interpretive confidence.
    pub strength: u32,
    /// Signed entries in [crate::resident::Emotion] order.
    pub contribution: [i32; 10],
}

/// Private diagnosis and bounded input to subsequent choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    /// Resident whose diary was replayed.
    pub resident: u32,
    /// Civil second of the inclusive cut.
    pub at: u32,
    /// Current levels in [crate::resident::Emotion] order.
    pub levels: [u32; 10],
    /// Lasting self-control.
    pub stable: i32,
    /// Current tendency before weighting.
    pub trend: i32,
    /// Effective self-control.
    pub effective: i32,
    /// Aligned samples in the open window.
    pub qualifying: u32,
    /// V1 adjustment to caution, in −1,000..=1,000.
    pub goal: i32,
    /// V1 adjustment to hostility, in −1,000..=1,000.
    pub tone: i32,
    /// Each perception's contributions, in receipt order.
    pub causes: Vec<Cause>,
}

/// The entire public projection, with no diagnosis or numerical level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// No noticeable tension.
    Calm,
    /// The speaker sounded tense.
    Tense,
}

/// Private input journal. Replay preserves the original recovery curves.
#[derive(Clone, PartialEq, Eq)]
pub struct Mind {
    words: Vec<u32>,
}

impl std::fmt::Debug for Mind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mind").finish_non_exhaustive()
    }
}

impl Mind {
    /// Prepare a neutral disposition with ten baselines in 0..=3,000.
    /// The first submission checks the configured levels on the device.
    #[must_use]
    pub fn new(resident: u32, baseline: [u32; 10]) -> Self {
        let mut words = vec![1, resident, 0, 0, 0];
        words.extend(baseline);
        words.push(0);
        Self { words }
    }

    /// Append in increasing (second, receipt) order and close through `at`.
    /// An empty batch just advances recovery. Never backdate a delivery.
    ///
    /// # Errors
    /// Refuses invalid, repeated or excessive inputs and transport failure.
    /// Only a complete validated response replaces the previous state.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        at: u32,
        batch: &[Reading],
        block: u32,
    ) -> Result<Reaction> {
        let next = self.append(at, batch)?;
        let (reaction, _) = next.replay(gpu, block)?;
        *self = next;
        Ok(reaction)
    }

    /// Read the cue heard by `listener` in this branch's confirmed turn.
    /// The device projects the channel recorded in the encounter.
    ///
    /// # Errors
    /// Refuses a different speaker or second, device failure or damaged reply.
    pub fn observe(
        &self,
        gpu: &LocalGpu,
        turn: &Encounter,
        listener: u32,
        block: u32,
    ) -> Result<Option<Cue>> {
        let denied = SocietyError::Refused(Refusal::Denied);
        let Outcome::Spoken { speech, .. } = turn.outcome() else {
            return Err(denied);
        };
        if turn.person(speech.author) != Some(self.words[1])
            || turn.at() != u64::from(self.words[2])
        {
            return Err(denied);
        }
        let mut request = self.clone();
        request.words[4] = channel(turn.witness(listener).map(|w| w.hearing));
        Ok(request.replay(gpu, block)?.1)
    }

    fn replay(&self, gpu: &LocalGpu, block: u32) -> Result<(Reaction, Option<Cue>)> {
        let reply = gpu.resolve(Program::Appraisal, &self.words, block)?;
        self.decode(&reply)
    }
}

fn channel(hearing: Option<Hearing>) -> u32 {
    match hearing {
        Some(Hearing::Direct { tone: Some(_), .. }) => 1,
        Some(Hearing::Direct { tone: None, .. }) => 2,
        Some(Hearing::Fragment { .. }) => 3,
        Some(Hearing::Seen { .. }) => 4,
        Some(Hearing::Told { .. } | Hearing::Absent) | None => 0,
    }
}
