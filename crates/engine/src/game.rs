//! Physical actions exchanged with a game in integer seconds of simulated time.
//!
//! Correlation checks the envelope of a report. Only the simulation can decide
//! whether a walk is possible, commit its effects or replace a blocked plan.
//!
//! ```
//! use hermeneutic_core::game::{ActionKey, PendingWalk, WalkOutcome, WalkReply};
//!
//! let key = ActionKey { branch: 2, revision: 17, id: 41 };
//! let walk = PendingWalk::new(key, 43, 9, 600, 90)?;
//! let reply = WalkReply { key, outcome: WalkOutcome::Blocked { at: 615 } };
//! assert_eq!(walk.correlate(reply)?, WalkOutcome::Blocked { at: 615 });
//! # Ok::<(), hermeneutic_core::game::WalkError>(())
//! ```

/// Identity copied unchanged from the pending action into the game's reply.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionKey {
    /// Branch in which the action was issued.
    pub branch: u64,
    /// World revision at issue time.
    pub revision: u64,
    /// Action identifier within that branch and revision.
    pub id: u64,
}

/// A request for the game to attempt a walk. Its estimated end must fit the clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PendingWalk {
    key: ActionKey,
    actor: u32,
    destination: u32,
    departure: u64,
    expected_arrival: u64,
}

/// What the game observed, pending validation by the simulation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WalkOutcome {
    /// The game reports reaching the requested destination.
    Arrived {
        /// Simulated second of arrival.
        at: u64,
    },
    /// The game reports an obstacle on the way. The destination is unconfirmed.
    Blocked {
        /// Simulated second when the obstacle was encountered.
        at: u64,
    },
    /// The game reached the requested doorstep but could not enter.
    DoorLocked {
        /// Simulated second at the door.
        at: u64,
    },
}

/// The game returns the action identity and its observation together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WalkReply {
    /// Key of the attempted walk.
    pub key: ActionKey,
    /// Reported physical result.
    pub outcome: WalkOutcome,
}

/// A malformed interval or a reply that cannot refer to the pending walk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WalkError {
    /// A walk needs a positive duration.
    ZeroDuration,
    /// The estimated end would wrap the clock.
    TimeOverflow,
    /// The reply belongs to another branch.
    WrongBranch,
    /// The reply names another issuing revision.
    WrongRevision,
    /// The reply names another action.
    WrongAction,
    /// The reported event predates the walk.
    BeforeDeparture,
}

impl PendingWalk {
    /// Package the requested walk using the actor and map identifiers as supplied.
    ///
    /// # Errors
    /// Rejects an empty interval or an estimated arrival outside the clock.
    pub fn new(
        key: ActionKey,
        actor: u32,
        destination: u32,
        departure: u64,
        expected_duration: u64,
    ) -> Result<Self, WalkError> {
        if expected_duration == 0 {
            return Err(WalkError::ZeroDuration);
        }
        let expected_arrival = departure
            .checked_add(expected_duration)
            .ok_or(WalkError::TimeOverflow)?;
        Ok(Self {
            key,
            actor,
            destination,
            departure,
            expected_arrival,
        })
    }

    /// Identity to echo in the reply.
    #[must_use]
    pub fn key(&self) -> ActionKey {
        self.key
    }

    /// Resident attempting the walk.
    #[must_use]
    pub fn actor(&self) -> u32 {
        self.actor
    }

    /// Identifier of the destination on the map.
    #[must_use]
    pub fn destination(&self) -> u32 {
        self.destination
    }

    /// Scheduled departure in simulated seconds since the epoch.
    #[must_use]
    pub fn departure(&self) -> u64 {
        self.departure
    }

    /// Predicted travel time in simulated seconds.
    #[must_use]
    pub fn expected_duration(&self) -> u64 {
        self.expected_arrival - self.departure
    }

    /// Predicted arrival in simulated seconds since the epoch.
    #[must_use]
    pub fn expected_arrival(&self) -> u64 {
        self.expected_arrival
    }

    /// Match a report without consuming the request or changing the world.
    /// The predicted arrival is an estimate. The simulation handles delays.
    ///
    /// # Errors
    /// Returns the first identity mismatch or an observation before departure.
    pub fn correlate(&self, reply: WalkReply) -> Result<WalkOutcome, WalkError> {
        if reply.key.branch != self.key.branch {
            return Err(WalkError::WrongBranch);
        }
        if reply.key.revision != self.key.revision {
            return Err(WalkError::WrongRevision);
        }
        if reply.key.id != self.key.id {
            return Err(WalkError::WrongAction);
        }
        let (WalkOutcome::Arrived { at }
        | WalkOutcome::Blocked { at }
        | WalkOutcome::DoorLocked { at }) = reply.outcome;
        if at < self.departure {
            return Err(WalkError::BeforeDeparture);
        }
        Ok(reply.outcome)
    }
}

/// A live local session, separate from world ownership and presentation.
pub mod session;
