//! Private meal goals. A quote uses only the resident's map and known terms.
//! Pass the proposed [Event] through [LocalGpu::advance_pages] alongside
//! competing requests. Only [Plan::execute] sees the physical situation.
//! The coordinator commits one branch and keeps its observations private.
use crate::{
    Error, LocalGpu, Refusal,
    appraisal::Reaction,
    clock::{Event, Resolution},
    resident::Need,
    society::{Program, SocietyError},
    world_map::{Itinerary, Route, RouteError, WorldMap},
};

mod execution;
#[cfg(test)]
mod tests;
mod wire;
type Result<T> = std::result::Result<T, SocietyError>;

/// The current unsatisfied need and the intended outcome.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Situation {
    /// Positive ID of this meal goal, unique within the shared agenda.
    pub objective: u32,
    /// Resident seeking a meal.
    pub actor: u32,
    /// Current site, including a doorstep after a refusal.
    pub place: u32,
    /// Confirmed civil second.
    pub at: u32,
    /// Recorded deficit and fractional remainder. Only consumption satisfies it.
    pub hunger: Need,
    /// Known available balance in whole currency units.
    pub funds: u32,
}

/// Different ways of pursuing the same meal goal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Method {
    /// Try to eat at home.
    Home,
    /// Try to buy a portion.
    Buy,
    /// Ask for help.
    Ask,
    /// Finish a shift to earn money.
    Work,
}

/// One opportunity as believed by the actor. New terms need a new revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Alternative {
    /// Positive offer ID, also the exclusive service resource.
    pub id: u32,
    /// Version of the terms, accessibility and other means.
    pub revision: u32,
    /// The proposed way of obtaining food or means to buy it.
    pub method: Method,
    /// Destination site.
    pub place: u32,
    /// First second when service may start.
    pub opens: u32,
    /// Latest permitted completion second, inclusive.
    pub closes: u32,
    /// Positive service duration in seconds.
    pub service: u32,
    /// Whole currency units, at most 10,000.
    pub price: u32,
    /// Benefit in utility points before accounting for hunger.
    pub benefit: u32,
    /// Additional utility of an existing commitment.
    pub commitment: u32,
    /// Effort in utility points.
    pub effort: u32,
    /// Cost of risk before applying the current caution adjustment.
    pub risk: u32,
    /// The resident has learned the method.
    pub known_method: bool,
    /// The resident knows the required means.
    pub known_means: bool,
    /// The resident believes passage is possible.
    pub access: bool,
    /// Positive ID of a required external hold, if any.
    pub reservation: Option<u32>,
}

/// Private planning context at a single cut.
#[derive(Clone, Copy)]
pub struct View<'a> {
    /// Known directed network, separate from the actual world.
    pub map: WorldMap<'a>,
    /// Increase after learning of a changed route.
    pub map_revision: u32,
    /// At most 16 opportunities with distinct IDs.
    pub alternatives: &'a [Alternative],
    /// This resident's appraisal at the same instant.
    pub reaction: &'a Reaction,
    /// Next need review, strictly after the current cut.
    pub review_at: u32,
}

/// Version-one utility in integer points. Positive utility beats waiting.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quote {
    /// Service completion if accepted.
    pub finish: u32,
    /// Time charge including travel, waiting and service.
    pub time: u32,
    /// Price charge in utility points, separate from the monetary amount.
    pub price: u32,
    /// Perceived risk after the private adjustment.
    pub risk: u32,
    /// Net utility after all costs, including effort.
    pub utility: i32,
}

/// Reason a submitted opportunity did not become a candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Exclusion {
    /// Method not learned.
    Method,
    /// Required means unknown.
    Means,
    /// Known access restriction.
    Access,
    /// This version was invalidated by an earlier attempt.
    Invalidated,
    /// No directed path in the known network.
    NoRoute,
    /// Known balance below the price.
    Funds,
    /// No current hunger.
    Satisfied,
    /// Completion would occur after closing.
    Closed,
}

/// Private decision record in the order of the submitted opportunities.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Assessment {
    /// Stable opportunity ID.
    pub id: u32,
    /// Quote or reason for exclusion.
    pub result: std::result::Result<Quote, Exclusion>,
}

/// The unmodified terms of one plan. Travel and service share this proposal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    /// Resident to whom the terms apply.
    pub actor: u32,
    /// Original goal ID.
    pub objective: u32,
    /// Revision that selected these terms.
    pub revision: u32,
    /// Version of the actor's map at departure.
    pub map_revision: u32,
    /// Includes place, offer identity and version, price, window and hold.
    pub offer: Alternative,
    /// Complete directed route, with departure and arrival.
    pub itinerary: Itinerary,
    /// One immutable assessment including the projected end.
    pub quote: Quote,
}

/// Next step submitted to the agenda.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Stage {
    /// Wait until the next need review.
    Wait,
    /// Travel to the site and check the door.
    Travel,
    /// Wait for opening and complete service.
    Service,
}

/// Actual reservation from the resource owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reservation {
    /// Nonzero reservation ID.
    pub id: u32,
    /// Resident authorized to use it.
    pub actor: u32,
    /// Bound offer ID.
    pub offer: u32,
    /// Inclusive last valid second.
    pub until: u32,
}

/// Conditions at a particular step deadline, supplied by the coordinator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observed {
    /// Actual identity, version, site, price and service window. Its
    /// preference and knowledge fields are ignored at execution.
    pub offer: Alternative,
    /// Actual permission and open passage at the door.
    pub access: bool,
    /// Current availability of the required means.
    pub available: bool,
    /// Active hold, if any.
    pub reservation: Option<Reservation>,
}

/// World state used only for execution.
#[derive(Clone, Copy)]
pub struct Evidence<'a> {
    /// Actual routes at the deadline.
    pub map: WorldMap<'a>,
    /// Conditions of the proposed action. Absent only for a wait.
    pub observed: Option<Observed>,
    /// Confirmed balance at this cut, including when a wait ends.
    pub funds: u32,
    /// A competing obligation has interrupted this step.
    pub interrupted: bool,
}

/// A perceived reason for reviewing a goal. The original need survives.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Review {
    /// The scheduled need review arrived.
    Due = 1,
    /// The planned path is no longer passable.
    Route,
    /// An interruption prevented completion.
    Interrupted,
    /// The agenda declined the event.
    Denied,
    /// The door was blocked.
    Door,
    /// The offer changed.
    Terms,
    /// A required resource disappeared.
    Unavailable,
    /// Insufficient balance at the deadline.
    Funds,
    /// Missing, expired or mismatched hold.
    Reservation,
}

/// One confirmed step, before any external ledger effect.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempt {
    /// Step submitted to the shared agenda.
    pub stage: Stage,
    /// Original immutable proposal. Absent during a wait.
    pub proposal: Option<Proposal>,
    /// Includes the clock's original grant and draw.
    pub resolution: Resolution,
    /// Elapsed seconds, including any unsuccessful trip.
    pub spent: u32,
    /// Actual site after the attempt.
    pub place: u32,
    /// Reason for replanning, if any.
    pub review: Option<Review>,
}

/// Private continuation, retaining the confirmed prefix and the open need.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Goal {
    state: Situation,
    revision: u32,
    history: Vec<Attempt>,
}

/// One proposed next step. Queries return existing terms without drawing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    goal: Goal,
    stage: Stage,
    event: Event,
    proposal: Option<Proposal>,
    assessments: Vec<Assessment>,
    path: Vec<Route>,
}

/// Confirmed service. The resource owner still has to settle the action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Permit {
    proposal: Proposal,
    resolution: Resolution,
    goal: Goal,
}

/// Only a service grant can authorize an external operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Travel succeeded. Retain the same terms through service.
    Continue(Plan),
    /// Replan from the new confirmed cut.
    Replan(Goal),
    /// Pass this receipt to the responsible domain exactly once.
    Authorized(Permit),
}

impl Goal {
    /// Establish the first revision of a meal goal.
    #[must_use]
    pub fn new(state: Situation) -> Self {
        Self {
            state,
            revision: 1,
            history: Vec::new(),
        }
    }

    /// Current site, civil time and retained deficit.
    #[must_use]
    pub fn situation(&self) -> Situation {
        self.state
    }

    /// Confirmed steps in order, including failures.
    #[must_use]
    pub fn history(&self) -> &[Attempt] {
        &self.history
    }

    /// Rank known methods using the same profile and immutable map for all.
    ///
    /// # Errors
    /// Rejects out-of-scope appraisals, missing references, invalid shapes,
    /// overflow, exhausted capacity and device errors.
    pub fn plan(&self, gpu: &LocalGpu, view: View<'_>, block: u32) -> Result<Plan> {
        self.admit(view)?;
        let routes = self.routes(gpu, view, block)?;
        let input = self.choices(view, &routes);
        let words = gpu.resolve(Program::Goals, &input, block)?;
        self.selected(view, &routes, &words)
    }
}

impl Plan {
    /// The event to include in the shared agenda, including other competitors.
    #[must_use]
    pub fn event(&self) -> Event {
        self.event
    }

    /// The current step of the plan.
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Same terms over the entire trip and subsequent service.
    #[must_use]
    pub fn proposal(&self) -> Option<&Proposal> {
        self.proposal.as_ref()
    }

    /// Private reasons for the comparison at departure.
    #[must_use]
    pub fn assessments(&self) -> &[Assessment] {
        &self.assessments
    }

    /// Apply a confirmed resolution against actual conditions at its deadline.
    ///
    /// # Errors
    /// Fails on a foreign event, mismatched evidence or transport failure.
    /// Expected changes in the world yield [Outcome::Replan].
    pub fn execute(
        &self,
        gpu: &LocalGpu,
        resolution: Resolution,
        evidence: Evidence<'_>,
        block: u32,
    ) -> Result<Outcome> {
        let input = self.check(resolution, evidence)?;
        let reply = gpu.resolve(Program::Goals, &input, block)?;
        if reply.get(7) != Some(&evidence.funds) {
            return Err(SocietyError::Reply);
        }
        self.confirm(resolution, &reply)
    }
}

impl Permit {
    /// Price, owner, place, goal, offer and deadlines for the external ledger.
    #[must_use]
    pub fn proposal(&self) -> &Proposal {
        &self.proposal
    }

    /// Service completion and operation ID, including the clock draw.
    #[must_use]
    pub fn resolution(&self) -> Resolution {
        self.resolution
    }

    /// Private history up to the authorization. Only actual consumption reduces hunger.
    #[must_use]
    pub fn goal(&self) -> &Goal {
        &self.goal
    }
}
