//! A resident's private state at a cut of the event clock.
//!
//! The game keeps each returned state for the next interval. These are
//! authoritative snapshots for the owner of a simulation, not public views.
//! A perception is already resolved by the engine, never a line from a model.
use crate::{Call, Decision, Error, LocalGpu, Refusal, Rule, clock::Clock};

#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod wire;

const WINDOW: usize = 8;
const TRACKS: usize = 11;

/// Bipolar traits in signed basis points, in the range -10,000 to 10,000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traits {
    /// Reaction to danger.
    pub courage: i32,
    /// Sensitivity to others.
    pub empathy: i32,
    /// Prior expectations of strangers.
    pub trust: i32,
    /// Sensitivity to public status.
    pub pride: i32,
    /// Disposition toward anger.
    pub temper: i32,
    /// Aversion to deception.
    pub honesty: i32,
    /// Inclination to seek company.
    pub sociability: i32,
    /// Baseline disposition toward joy and sadness.
    pub humor: i32,
    /// Inhibition of outward signs.
    pub self_control: i32,
    /// Initiative in romantic encounters.
    pub romantic_boldness: i32,
}

/// Activity actually performed between cuts. Stock changes require a separate receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Activity {
    /// Rest while awake.
    Wait,
    /// Rest while asleep.
    Sleep,
    /// Work or strenuous travel.
    Work,
    /// Time spent in recreation.
    Leisure,
    /// Time spent eating.
    Meal,
    /// Time spent drinking.
    Drink,
    /// Time spent washing.
    Wash,
}

/// Emotional axes in the shared simulation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Emotion {
    /// Positive affect.
    Joy,
    /// Reaction to loss.
    Sadness,
    /// Reaction to danger.
    Fear,
    /// Reaction to an offense.
    Anger,
    /// Aversion.
    Disgust,
    /// Response to novelty.
    Surprise,
    /// Discomfort with exposure.
    Shame,
    /// Distress at one's own actions.
    Guilt,
    /// Distress at exclusion.
    Jealousy,
    /// Response to inactivity.
    Boredom,
}

/// A resolved appraisal of received evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Signal {
    /// Perceived threat.
    Threat,
    /// Perceived offense.
    Offense,
    /// Experienced loss.
    Loss,
    /// Repellent stimulus.
    Revulsion,
    /// Unwanted exposure.
    Exposure,
    /// Recognized wrongdoing.
    Remorse,
    /// Exclusion from a relationship.
    Exclusion,
    /// Perceived safety.
    Safety,
    /// Recognized repair.
    Repair,
    /// Experienced gain.
    Gain,
    /// Unexpected occurrence.
    Surprise,
    /// Lack of stimulation.
    Idle,
}

/// A private copy of an event, with recognition limited to this recipient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Perception {
    /// Receipt ID, unique for this person and instant.
    pub id: u64,
    /// Only this resident may incorporate the receipt.
    pub recipient: u32,
    /// Identified source if the person recognized one.
    pub source: Option<u32>,
    /// Subject known by this resident.
    pub subject: u32,
    /// Resolved emotional effect.
    pub signal: Signal,
    /// Relevance in basis points.
    pub importance: u32,
    /// Fidelity in basis points.
    pub fidelity: u32,
    /// Second when this resident received the information.
    pub at: u64,
}

/// Integral deficit and fractional progress toward the next point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Need {
    /// Deficit between 0 and 10,000.
    pub points: u32,
    /// Residual in units of 1/3600 of a point.
    pub remainder: u32,
}

/// Private needs. A full stock does not reduce a deficit by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    /// Need to sleep.
    pub fatigue: Need,
    /// Need for food.
    pub hunger: Need,
    /// Need for water.
    pub thirst: Need,
    /// Need to wash.
    pub hygiene: Need,
}

/// Private reading of one recovery curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feeling {
    /// Last level established by a cause.
    pub origin: u32,
    /// Half-seconds of effective recovery since that cause.
    pub age: u32,
    /// Current intensity.
    pub level: u32,
    /// Long-term level.
    pub baseline: u32,
}

/// Possible outward cue. Visibility must still be resolved by the observer's scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tension {
    /// No sign.
    None,
    /// Visible tension.
    Tense,
    /// Marked overload.
    Marked,
}

/// Authoritative private continuation of one resident.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    id: u32,
    at: u64,
    traits: Traits,
    body: Body,
    feelings: Option<[Feeling; TRACKS]>,
    tension: Option<Tension>,
    memories: Vec<Perception>,
}

/// A borrowed continuation and its actual activity during this interval.
#[derive(Clone, Copy, Debug)]
pub struct Interval<'a> {
    person: &'a Resident,
    activity: Activity,
}

/// Transport failure or the first refused row in a requested batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidentError {
    /// No complete set of verified replies.
    Transport(Error),
    /// The device refused this row. No partial batch is returned.
    Refused(usize, Refusal),
}

impl From<Error> for ResidentError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

impl Resident {
    /// Prepare an opening request. The first advance calculates all baselines on the GPU.
    #[must_use]
    pub fn new(id: u32, at: u64, traits: Traits) -> Self {
        Self {
            id,
            at,
            traits,
            body: Body::default(),
            feelings: None,
            tension: None,
            memories: Vec::new(),
        }
    }

    /// Stable identity of this resident.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Second of this state.
    #[must_use]
    pub fn at(&self) -> u64 {
        self.at
    }

    /// Persistent disposition.
    #[must_use]
    pub fn traits(&self) -> Traits {
        self.traits
    }

    // Install only the confirmed need returned by the consumption receipt.
    pub(crate) fn with_hunger(&self, hunger: Need) -> Self {
        let mut next = self.clone();
        next.body.hunger = hunger;
        next
    }

    /// Deficits and fractional progress.
    #[must_use]
    pub fn body(&self) -> Body {
        self.body
    }

    /// One emotional track after initialization.
    #[must_use]
    pub fn feeling(&self, axis: Emotion) -> Option<Feeling> {
        self.feelings.as_ref().map(|tracks| tracks[axis as usize])
    }

    /// Stress track after initialization.
    #[must_use]
    pub fn pressure(&self) -> Option<Feeling> {
        self.feelings.as_ref().map(|tracks| tracks[10])
    }

    /// Possible outward cue, separate from the private cause.
    #[must_use]
    pub fn tension(&self) -> Option<Tension> {
        self.tension
    }

    /// Last eight received impressions, oldest first. Keep the complete log separately.
    #[must_use]
    pub fn memories(&self) -> &[Perception] {
        &self.memories
    }

    /// Specify the activity actually carried out before the next cut.
    #[must_use]
    pub fn during(&self, activity: Activity) -> Interval<'_> {
        Interval {
            person: self,
            activity,
        }
    }
}

impl LocalGpu {
    /// Advance up to 1,025 independent residents through a confirmed clock cut.
    ///
    /// Pass all perceptions at the cut together, in stable receipt order.
    /// Use one interval per change of activity. Neither a clock preview nor a
    /// model output is a perception. This call consumes no random draws.
    ///
    /// # Errors
    /// Fails atomically on invalid geometry, more than eight input receipts,
    /// device refusal, malformed reply, or failure of the supervisor.
    pub fn advance_residents(
        &self,
        intervals: &[Interval<'_>],
        cut: &Clock,
        perceptions: &[Perception],
        block: u32,
    ) -> Result<Vec<Resident>, ResidentError> {
        if !(1..=1025).contains(&intervals.len()) {
            return Err(Error::Shape.into());
        }
        let requests = intervals
            .iter()
            .map(|r| r.request(cut.now, perceptions))
            .collect::<Result<Vec<_>, _>>()?;
        let replies = self.evaluate(&requests, block)?;
        wire::unpack(intervals, &replies, perceptions)
    }
}
