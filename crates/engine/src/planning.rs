//! Private meal intentions at a confirmed cut. A plan schedules no event
//! and never consumes a portion. Keep the original plan for replay and use
//! the itinerary of a walk to schedule its arrival on the event clock.
use crate::{
    Call, Error, LocalGpu, Rule,
    game::WalkOutcome,
    resident::{Emotion, Need, Perception, Resident},
    world_map::{Itinerary, Occupation, RouteError, WorldMap},
};
use std::{fmt, sync::Arc};

#[cfg(test)]
pub(crate) mod tests;
mod wire;
pub(crate) use wire::valid_reply;

/// Source map, initial occupation of that map and the actor's actual location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MealContext<'a> {
    /// Immutable map supplied to [LocalGpu::occupy].
    pub map: WorldMap<'a>,
    /// Ready occupation, including an intentional shortage.
    pub occupation: &'a Occupation,
    /// Stable ID of the current place.
    pub place: u32,
}

/// Next intention, before any interaction, movement or stock transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    /// No meal is sought at this cut.
    Wait,
    /// Follow [MealPlan::walk] to the assigned home.
    WalkHome,
    /// Request the assigned portion here.
    EatAtHome,
    /// Seek help based on a private recollection of a gain.
    AskForFood {
        /// Recognized source of that gain, possibly resident zero.
        person: u32,
    },
    /// Look for food locally, with no known helper to approach.
    SeekFood,
}

// Share only the fields this decision can use. A resident must have a
// confirmed emotional state before the first dispatch.
struct Snapshot<'a> {
    actor: u32,
    at: u64,
    hunger: Need,
    sociability: i32,
    fear: u32,
    memories: &'a [Perception],
}

impl<'a> Snapshot<'a> {
    fn capture(person: &'a Resident) -> Result<Self, Error> {
        let fear = person.feeling(Emotion::Fear).ok_or(Error::Shape)?;
        Ok(Self {
            actor: person.id(),
            at: person.at(),
            hunger: person.body().hunger,
            sociability: person.traits().sociability,
            fear: fear.level,
            memories: person.memories(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Home {
    building: u32,
    place: u32,
    portion: bool,
}

/// An immutable device decision with the actor's private observations.
/// Equality includes the original snapshot. Keep plans private to the owner.
#[derive(Clone, PartialEq, Eq)]
pub struct MealPlan {
    origin: Arc<Resident>,
    place: u32,
    home: Home,
    locked: bool,
    intent: Intent,
    walk: Option<Itinerary>,
}

impl fmt::Debug for MealPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MealPlan").finish_non_exhaustive()
    }
}

impl MealPlan {
    pub(crate) fn initial_trust(&self) -> i32 {
        self.origin.traits().trust
    }

    pub(crate) fn belongs_to(&self, resident: &Resident) -> bool {
        self.origin.as_ref() == resident
    }

    /// Stable ID of the resident who made this decision.
    #[must_use]
    pub fn actor(&self) -> u32 {
        self.origin.id()
    }

    /// Simulated second of the decision.
    #[must_use]
    pub fn at(&self) -> u64 {
        self.origin.at()
    }

    /// Current deficit with its exact remainder, unchanged by the intention.
    #[must_use]
    pub fn hunger(&self) -> Need {
        self.origin.body().hunger
    }

    /// Current place, including the doorstep after discovering a lock.
    #[must_use]
    pub fn place(&self) -> u32 {
        self.place
    }

    /// Assigned building ID.
    #[must_use]
    pub fn building(&self) -> u32 {
        self.home.building
    }

    /// Destination place ID of the assigned home.
    #[must_use]
    pub fn home(&self) -> u32 {
        self.home.place
    }

    /// Whether this resident received a portion at occupation, regardless of access.
    #[must_use]
    pub fn has_portion(&self) -> bool {
        self.home.portion
    }

    /// Whether this resident has just observed the lock.
    #[must_use]
    pub fn locked(&self) -> bool {
        self.locked
    }

    /// Selected next action, without applying its effects.
    #[must_use]
    pub fn intent(&self) -> Intent {
        self.intent
    }

    /// The chosen trip, only for [Intent::WalkHome].
    #[must_use]
    pub fn walk(&self) -> Option<&Itinerary> {
        self.walk.as_ref()
    }
}

enum Observation<'a> {
    Initial,
    Door(&'a MealPlan),
    Road(&'a MealPlan),
}

impl LocalGpu {
    pub(crate) fn planning(&self, request: Call, block: u32) -> Result<Vec<u32>, RouteError> {
        let row = self
            .evaluate(&[request], block)?
            .pop()
            .ok_or(Error::Reply)?;
        if let Some(reason) = row.refusal {
            return Err(RouteError::Refused(reason));
        }
        Ok(row.values)
    }

    /// Choose a meal goal for a resident advanced by [LocalGpu::advance_residents].
    /// The device identifies the home, prices a trip via [LocalGpu::route],
    /// and compares the option with the resident's own alternatives. This is
    /// an initial plan before observing the door.
    ///
    /// # Errors
    /// Requires a confirmed resident and a ready occupation of this map.
    /// Preserves [RouteError] for missing residents, unknown places, impossible
    /// trips, time overflow or failed transport. Blocks are 64, 128 or 256.
    pub fn plan_meal(
        &self,
        person: &Resident,
        context: MealContext<'_>,
        block: u32,
    ) -> Result<MealPlan, RouteError> {
        let snapshot = Snapshot::capture(person)?;
        let request = context.homes(snapshot.actor)?;
        let home = Home::read(&self.planning(request, block)?)?;
        let trip = self.route(context.map, [context.place, home.place], snapshot.at, block)?;
        let request = home.request(snapshot, context.place, trip.arrival, Observation::Initial)?;
        let reply = self.planning(request, block)?;
        Ok(MealPlan::read(&reply, Some(trip), person)?)
    }

    /// Record a locked door at the confirmed end of a walk or when trying
    /// to eat at home. Give the resident's current state at the door, including
    /// hunger accumulated in transit. Only this resident learns of the lock.
    ///
    /// # Errors
    /// The GPU rejects another actor, a mismatched arrival time, or a prior
    /// intent without a home attempt. Invalid state or transport fails atomically.
    pub fn discover_locked(
        &self,
        prior: &MealPlan,
        at_door: &Resident,
        block: u32,
    ) -> Result<MealPlan, RouteError> {
        let snapshot = Snapshot::capture(at_door)?;
        let due = prior.walk().map_or(prior.at(), |trip| trip.arrival);
        let request = prior
            .home
            .request(snapshot, prior.place(), due, Observation::Door(prior))?;
        let reply = self.planning(request, block)?;
        Ok(MealPlan::read(&reply, None, at_door)?)
    }

    // The walk kernel has checked this physical instant, including any delay.
    pub(crate) fn after_walk(
        &self,
        prior: &MealPlan,
        person: &Resident,
        outcome: WalkOutcome,
        block: u32,
    ) -> Result<MealPlan, RouteError> {
        let (site, observation) = match outcome {
            WalkOutcome::Arrived { .. } => (prior.home(), Observation::Initial),
            WalkOutcome::DoorLocked { .. } => (prior.place(), Observation::Door(prior)),
            WalkOutcome::Blocked { .. } => (prior.place(), Observation::Road(prior)),
        };
        let snapshot = Snapshot::capture(person)?;
        let request = prior
            .home
            .request(snapshot, site, person.at(), observation)?;
        let reply = self.planning(request, block)?;
        Ok(MealPlan::read(&reply, None, person)?)
    }
}
