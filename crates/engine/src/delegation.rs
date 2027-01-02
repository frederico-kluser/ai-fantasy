//! One physical trip to collect an already paid portion. The trusted world
//! coordinator owns the agenda, the ledger and branch identity. A game receives
//! a [PendingWalk] only after explicit delegation. Observing does not delegate.
use crate::{
    Error, LocalGpu, Refusal,
    clock::{Clock, Event, Resolution},
    game::{ActionKey, PendingWalk, WalkOutcome, WalkReply},
    goals::{Goal, Plan, Reservation},
    pickup::{Ledger, Receipt as Posting},
    society::{
        Program,
        SocietyError::{self, Reply},
    },
    world_map::WorldMap,
};

mod execute;
mod storage;
#[cfg(test)]
mod tests;
mod wire;

use wire::{Command, Frame};
type Checked<T> = Result<T, SocietyError>;
const FULL: SocietyError = SocietyError::Refused(Refusal::Capacity);
const LIMIT: usize = 64;

/// Physical authority is a command at issue time, independent of observation.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Control {
    /// The engine resolves the walk on the predicted arrival second.
    Engine,
    /// Only the correlated game report can complete the walk.
    Delegated,
}

/// Trusted immutable cut. Keep the same inputs for [Session::reopen].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Origin<'a> {
    /// World branch, revision at issue, and a new action ID.
    pub key: ActionKey,
    /// Reservation receipt of the paid portion in this lot.
    pub order: u32,
    /// First unused operation ID. Also reserve the following ID.
    pub operation: u32,
    /// Fresh meal review objective. Reserve its revision-one agenda ID.
    pub objective: u32,
    /// Last confirmed site of the buyer.
    pub from: u32,
    /// Effective directed network for the entire attempt.
    pub map: WorldMap<'a>,
    /// Optional separate access reservation, valid through its final second.
    pub pass: Option<Reservation>,
    /// Explicit physical authority.
    pub control: Control,
    /// Paid cut, before submitting the pending local collection event.
    pub ledger: &'a Ledger,
    /// Synchronized agenda of other activity on the same branch.
    pub clock: &'a Clock,
}

/// Earliest qualifying deadline, up to the requested horizon.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Filter {
    /// No conditional interruption.
    None,
    /// Any deadline.
    First,
    /// A particular resident's next deadline.
    Actor(u32),
    /// One named agenda entry.
    Event(u64),
}

/// Seller's proposal to restrict the door of its own counter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lock {
    /// Authenticated actor, supplied by the coordinator.
    pub by: u32,
    /// Map place containing the affected counter.
    pub place: u32,
    /// Inclusive first restricted second.
    pub from: u32,
    /// Inclusive last restricted second.
    pub through: u32,
}

/// First boundary reached by a requested advance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    /// The requested end of the interval was reached.
    Horizon,
    /// A matching deadline closed first.
    Condition,
    /// The arrival second is open for the physical report.
    Awaiting,
    /// The engine completed the attempt.
    Resolved,
}

/// Committed frontier. At a physical barrier the arrival second is still open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pause {
    /// Simulated frontier, independent of wall time.
    pub at: u32,
    /// World revision of this pause.
    pub revision: u64,
    /// Why advancement stopped.
    pub reason: Reason,
    /// Outstanding game request with its original issuing revision.
    pub pending: Option<PendingWalk>,
    /// Address of the next agenda draw.
    pub cursor: u64,
    /// Number of events still queued, excluding a pending physical report.
    pub queued: usize,
}

/// A query of confirmed occupancy for this walk. There is no intermediate pose.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    /// Current physical frontier.
    pub at: u32,
    /// Person at the selected site, absent in transit.
    pub person: Option<u32>,
}

/// Private fact learned at the physical resolution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Finding {
    /// Buyer acquired the portion.
    Collected,
    /// Path blocked en route. The buyer remains at the origin.
    Obstacle,
    /// Entry blocked at the destination.
    Door,
    /// The separate access reservation expired before arrival.
    Expired,
    /// Another contender took priority at this counter.
    Contested,
}

/// Immutable, idempotent outcome of the attempted walk.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Recorded input, or the engine's own arrival.
    pub report: WalkReply,
    /// Revision of the confirmed attempt.
    pub revision: u64,
    /// Observed physical effect after authorization and competition.
    pub finding: Finding,
    /// Last confirmed place.
    pub place: u32,
    /// Real collection operation in the ledger.
    pub collection: Posting,
    /// Separate consumption or reconsideration event.
    pub next: Event,
}

/// Private continuation of a single paid trip. Persist each branch separately.
#[derive(Clone, Eq, PartialEq)]
pub struct Session<'a> {
    map: WorldMap<'a>,
    origin: Vec<u8>,
    commands: Vec<Command>,
    frame: Frame,
    clock: Clock,
    next: [u32; 4],
    ledger: Ledger,
    resolved: Vec<Resolution>,
    receipt: Option<Receipt>,
    review: Option<Plan>,
    resumed: Option<Goal>,
}

impl std::fmt::Debug for Session<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

impl<'a> Session<'a> {
    /// Open the physical attempt on the same cut as the paid entitlement.
    ///
    /// # Errors
    /// Invalid references, origin, access reservation, route or agenda refuse
    /// the attempt. Transport and device failures propagate.
    pub fn open(gpu: &LocalGpu, origin: Origin<'a>, block: u32) -> Checked<Self> {
        Self::issue_trip(gpu, origin, block).map(|(walk, _)| walk)
    }

    pub(crate) fn issue_trip(
        gpu: &LocalGpu,
        origin: Origin<'a>,
        block: u32,
    ) -> Checked<(Self, crate::world_map::Itinerary)> {
        execute::issue(gpu, origin, block)
    }

    /// The game request while outstanding. Engine-controlled trips have none.
    #[must_use]
    pub fn pending(&self) -> Option<PendingWalk> {
        self.frame.pending()
    }
    /// Immediate parent key for a pending attempt reissued on a child branch.
    #[must_use]
    pub fn parent(&self) -> Option<ActionKey> {
        self.frame.parent()
    }
    pub(crate) fn frontier(&self) -> u32 {
        self.frame.at()
    }
    /// Current branch-local revision, including ownership changes.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.frame.revision()
    }
    /// Closed agenda and remaining events. A physical barrier keeps its second open.
    #[must_use]
    pub fn clock(&self) -> &Clock {
        &self.clock
    }
    /// Next draw without consuming it.
    #[must_use]
    pub fn next_draw(&self) -> [u32; 4] {
        self.next
    }
    /// Every decision since issue, including other residents' events.
    #[must_use]
    pub fn resolutions(&self) -> &[Resolution] {
        &self.resolved
    }
    /// Current private ledger. Hand off the resulting branch only once.
    #[must_use]
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
    /// Original receipt even after consumption or retry.
    #[must_use]
    pub fn receipt(&self) -> Option<Receipt> {
        self.receipt
    }
    /// Reconsideration after blocked access. Keeping it does not retry the walk.
    #[must_use]
    pub fn review(&self) -> Option<&Plan> {
        self.review.as_ref()
    }

    /// Confirmed goal and wait history after [Self::follow] on an obstruction.
    /// The pending local pickup stays on the original order in [Self::ledger].
    #[must_use]
    pub fn resumed(&self) -> Option<&Goal> {
        self.resumed.as_ref()
    }

    /// Observe this attempt at one map site without changing control or time.
    ///
    /// # Errors
    /// Invalid site, device or malformed reply.
    pub fn observe(&self, gpu: &LocalGpu, place: u32, block: u32) -> Checked<Observation> {
        if !self.map.places().contains(&place) {
            return Err(Error::Shape.into());
        }
        let query = wire::command(7, &[place]);
        self.frame.observe(gpu, &self.clock, query, block)
    }

    /// Advance up to the first matching deadline, horizon or arrival barrier.
    ///
    /// # Errors
    /// Rejects time reversal, a completed walk or failure in any component.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        until: u32,
        filter: Filter,
        block: u32,
    ) -> Checked<Pause> {
        let reason = self.submit(gpu, wire::advance(until, filter), block)?;
        Ok(Pause {
            at: self.frame.at(),
            revision: self.revision(),
            reason,
            pending: self.pending(),
            cursor: self.clock.cursor,
            queued: self.clock.events.len(),
        })
    }

    /// Apply a temporary overlay on the counter. Map geography stays unchanged.
    ///
    /// # Errors
    /// Rejects a foreign actor, site, invalid interval or conflicting overlay.
    pub fn lock(&mut self, gpu: &LocalGpu, gate: Lock, block: u32) -> Checked<()> {
        let input = wire::command(3, &[gate.by, gate.place, gate.from, gate.through]);
        self.submit(gpu, input, block)?;
        Ok(())
    }

    /// Fork an outstanding attempt onto an unused world branch.
    ///
    /// # Errors
    /// Rejects completed attempts, current or parent IDs and failed submissions.
    pub fn fork(&self, gpu: &LocalGpu, branch: u64, block: u32) -> Checked<Self> {
        let mut child = self.clone();
        child.submit(gpu, wire::command(4, &wire::split(branch)), block)?;
        Ok(child)
    }

    /// Publish the first accepted report or return its original receipt.
    ///
    /// # Errors
    /// Conflicting, stale and unauthorized replies leave the session untouched.
    pub fn reply(&mut self, gpu: &LocalGpu, reply: WalkReply, block: u32) -> Checked<Receipt> {
        self.submit(gpu, wire::report(reply), block)?;
        self.receipt.ok_or(Reply)
    }

    /// Resolve the scheduled follow-up once. A failed pickup requests a fresh
    /// local event. A successful pickup consumes the carried portion.
    ///
    /// # Errors
    /// Missing grants, invalid phase or any component failure are atomic.
    pub fn follow(&mut self, gpu: &LocalGpu, block: u32) -> Checked<Posting> {
        self.submit(gpu, wire::command(5, &[]), block)?;
        self.ledger.receipts().last().copied().ok_or(Reply)
    }

    /// Save the private HCD1 command stream bound to its trusted origin.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        storage::pack(&self.origin, &self.commands)
    }

    /// Validate the origin and replay the accepted commands on the GPU.
    ///
    /// # Errors
    /// Corruption, wrong origin, divergent replay or device failure aborts reopening.
    pub fn reopen(gpu: &LocalGpu, origin: Origin<'a>, bytes: &[u8], block: u32) -> Checked<Self> {
        let commands = storage::parse(&storage::origin(origin)?, bytes)?;
        let mut restored = Self::open(gpu, origin, block)?;
        for command in &commands {
            restored.submit(gpu, *command, block)?;
        }
        if restored.commands != commands {
            return Err(Reply);
        }
        Ok(restored)
    }
}

// Include the device-confirmed decision, active branch, scheduled work,
// grants and draw preview alongside HCD1 in a whole-world checkpoint.
impl Session<'_> {
    pub(crate) fn confirmed(&self) -> Vec<u8> {
        let mut words = self.frame.0.to_vec();
        words.extend(self.clock.words(self.clock.now));
        words.extend(self.next);
        words.push(self.resolved.len() as u32);
        for grant in &self.resolved {
            words.extend(grant.event.words());
            words.extend([grant.granted.into(), grant.draw]);
        }
        let mut bytes: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        bytes.extend(self.ledger.save());
        bytes
    }
}
