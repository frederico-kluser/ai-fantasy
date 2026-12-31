//! Pending walks under game control. A receipt of arrival is not a receipt
//! of consumption. The owner retains the private [WalkOrigin] on its branch.
//! [WalkSession::reopen] verifies that origin and reproduces every command.
use crate::{
    Call, Error, LocalGpu, Rule,
    game::{ActionKey, PendingWalk, WalkError, WalkOutcome, WalkReply},
    journal::{Command, Journal, JournalError, MAX_RECORDS},
    planning::{Intent, MealPlan},
    resident::{Activity, Resident, ResidentError},
    world_map::RouteError,
};

mod storage;
#[cfg(test)]
mod tests;
mod wire;
pub(crate) use wire::valid_reply;

/// Trusted state at issue time. Supply the exact same origin on reopening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkOrigin<'a> {
    /// Branch, issuing journal revision and unique event ID.
    pub key: ActionKey,
    /// Confirmed history including the departure instant.
    pub journal: &'a Journal,
    /// Private state used to choose the meal.
    pub person: &'a Resident,
    /// The device's original decision to walk home.
    pub plan: &'a MealPlan,
}

/// First barrier encountered while advancing a pending walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pause {
    /// Reached the requested horizon before either barrier.
    Horizon,
    /// Stopped exactly at the requested interruption.
    Condition,
    /// At the estimated arrival, waiting for an explicit physical report.
    AwaitingGame,
}

/// No changes to the session are published on failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkFailure {
    /// Origin does not describe a fresh attempt at this revision.
    Origin,
    /// The action key or the reported interval does not match.
    Action(WalkError),
    /// The walk has already ended and cannot be advanced further.
    Closed,
    /// The clock could not advance or a file operation failed.
    Journal(JournalError),
    /// Resident update failed.
    Resident(ResidentError),
    /// Physical decision or meal revision failed, including conflicting replies.
    Decision(RouteError),
    /// Damaged or out-of-bounds HCW1 stream.
    Format,
    /// Replay produced a different continuation.
    Mismatch,
}

impl From<Error> for WalkFailure {
    fn from(error: Error) -> Self {
        Self::Decision(RouteError::Transport(error))
    }
}

impl From<RouteError> for WalkFailure {
    fn from(error: RouteError) -> Self {
        Self::Decision(error)
    }
}

impl From<JournalError> for WalkFailure {
    fn from(error: JournalError) -> Self {
        Self::Journal(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Advance { until: u64, stop: u64 },
    Confirm(WalkOutcome),
}

/// Private continuation for one attempt. The estimated arrival never closes
/// the attempt. The confirmed outcome binds all later replies to this key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalkSession {
    request: PendingWalk,
    journal: Journal,
    person: Resident,
    plan: MealPlan,
    result: Option<WalkOutcome>,
    source: Vec<u8>,
    steps: Vec<Step>,
}

impl WalkOrigin<'_> {
    fn request(self) -> Result<PendingWalk, WalkFailure> {
        let trip = self.plan.walk().ok_or(WalkFailure::Origin)?;
        let now = self.journal.latest().clock.now;
        if self.key.revision != self.journal.revision() as u64
            || self.person.id() != self.plan.actor()
            || self.person.at() != now
            || self.plan.at() != now
            || self.person.body().hunger != self.plan.hunger()
            || self.used()
        {
            return Err(WalkFailure::Origin);
        }
        let duration = trip.arrival.checked_sub(now).ok_or(WalkFailure::Origin)?;
        PendingWalk::new(self.key, self.person.id(), trip.to, now, duration)
            .map_err(WalkFailure::Action)
    }

    fn used(self) -> bool {
        self.journal
            .records()
            .iter()
            .flat_map(|r| &r.command.events)
            .any(|event| event.id == self.key.id)
    }
}

impl WalkSession {
    /// Package the selected itinerary as a [PendingWalk] for the game.
    /// Keep the journal unmodified at departure. The physical report will
    /// supply the time of the independent completion event.
    ///
    /// # Errors
    /// Rejects an unconfirmed resident, a non-walking plan, an inconsistent
    /// departure, a reused event ID, or a full journal.
    pub fn issue(origin: WalkOrigin<'_>) -> Result<Self, WalkFailure> {
        if origin.journal.revision() == MAX_RECORDS {
            return Err(JournalError::Full.into());
        }
        Ok(Self {
            request: origin.request()?,
            journal: origin.journal.clone(),
            person: origin.person.clone(),
            plan: origin.plan.clone(),
            result: None,
            source: storage::source(origin)?,
            steps: vec![],
        })
    }

    /// Original request, retained even after confirmation for correlation.
    #[must_use]
    pub fn request(&self) -> PendingWalk {
        self.request
    }

    /// Confirmed clock history, including any unrelated events.
    #[must_use]
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    /// Latest confirmed private body, feelings and memories.
    #[must_use]
    pub fn person(&self) -> &Resident {
        &self.person
    }

    /// Original walking intention while pending, revised intention after a reply.
    #[must_use]
    pub fn plan(&self) -> &MealPlan {
        &self.plan
    }

    /// Confirmed physical fact, or no fact while waiting.
    #[must_use]
    pub fn outcome(&self) -> Option<WalkOutcome> {
        self.result
    }

    fn progress(
        &self,
        gpu: &LocalGpu,
        command: Command,
        block: u32,
    ) -> Result<(Journal, Resident), WalkFailure> {
        let mut journal = self.journal.clone();
        let cut = journal.advance(gpu, command, block)?;
        let interval = self.person.during(Activity::Work);
        let person = gpu
            .advance_residents(&[interval], &cut.clock, &[], block)
            .map_err(WalkFailure::Resident)?
            .pop()
            .ok_or(Error::Reply)?;
        Ok((journal, person))
    }

    /// Advance through at most `until`, stopping at the requested absolute
    /// second `stop` or at the physical barrier, whichever comes first.
    /// Use `u64::MAX` for no earlier interruption. Repeated waits cost nothing.
    ///
    /// # Errors
    /// Rejects backwards requests, completed attempts, transport errors or
    /// cuts that would leave no journal slot for the final report.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        until: u64,
        stop: u64,
        block: u32,
    ) -> Result<Pause, WalkFailure> {
        if self.result.is_some() {
            return Err(WalkFailure::Closed);
        }
        let input = self.pause_request(until, stop)?;
        let words = gpu.planning(input, block)?;
        let (pause, until_cut, changed) = wire::cut(&words)?;
        if changed {
            if self.journal.revision() + 1 >= MAX_RECORDS {
                return Err(JournalError::Full.into());
            }
            let command = Command {
                until: until_cut,
                events: vec![],
            };
            (self.journal, self.person) = self.progress(gpu, command, block)?;
            self.steps.push(Step::Advance { until, stop });
        }
        Ok(pause)
    }

    /// Resolve an arrival, an obstacle on the road, or a locked door.
    /// A first reply confirms one event and accounts for travel through the
    /// reported second. An identical reply returns the same intention.
    ///
    /// # Errors
    /// Rejects mismatched keys, conflicting observations, stale reports,
    /// impossible arrival times or any failed component of the transition.
    pub fn confirm(
        &mut self,
        gpu: &LocalGpu,
        reply: WalkReply,
        block: u32,
    ) -> Result<&MealPlan, WalkFailure> {
        let outcome = self.request.correlate(reply).map_err(WalkFailure::Action)?;
        let words = gpu.planning(self.report_request(outcome)?, block)?;
        let (until, repeated) = wire::confirmation(&words)?;
        if !repeated {
            let trip = self.plan.walk().ok_or(Error::Reply)?;
            let mut event = trip.event(self.request.key().id, self.request.actor());
            event.due = until;
            let command = Command {
                until,
                events: vec![event],
            };
            let (journal, person) = self.progress(gpu, command, block)?;
            let revised = gpu.after_walk(&self.plan, &person, outcome, block)?;
            (self.journal, self.person, self.plan) = (journal, person, revised);
            self.result = Some(outcome);
            self.steps.push(Step::Confirm(outcome));
        }
        Ok(&self.plan)
    }
}
