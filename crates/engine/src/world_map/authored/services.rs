//! One resident's private round trip from a fixed home to a staffed counter.
//! The trusted coordinator supplies a synchronized agenda and lot on one branch.
//! Give the game only [Passage] for a resident it may observe. Keep [Delivery]
//! private, including the encounter, purchase, exact itinerary and agenda.
use super::{AuthoredVillage, Premise, Use};
use crate::{
    LocalGpu, Refusal,
    clock::{Clock, Tick},
    pickup::{Claim, Ledger},
    society::{Program, SocietyError},
    world_map::{Itinerary, RouteError},
};

mod purchase;
#[cfg(test)]
mod tests;
mod wire;
use wire::read;

type Result<T> = std::result::Result<T, SocietyError>;
const BAD: SocietyError = SocietyError::Reply;
const MISSING: SocietyError = SocietyError::Refused(Refusal::Missing);
const RANGE: SocietyError = SocietyError::Refused(Refusal::Range);

/// One temporary access restriction on a directed road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Closure {
    /// Existing directed edge ID.
    pub route: u32,
    /// First closed second.
    pub from: u32,
    /// Last closed second, inclusive.
    pub through: u32,
}

/// Instruction to visit a particular counter. Visibility never delegates movement.
#[derive(Clone, Copy)]
pub struct Visit<'a> {
    /// Fixed resident on the original map.
    pub actor: u32,
    /// Staffed position at the market or workshop.
    pub post: u32,
    /// New goal and reservation ID. Reserve this and the next two ledger IDs.
    pub order: u32,
    /// Positive duration of the in-person service before payment.
    pub seconds: u32,
    /// Actual admission at the counter.
    pub access: bool,
    /// Whether the game represents the counter.
    pub shown: bool,
    /// Restriction discovered on entering a selected edge.
    pub closure: Option<Closure>,
    /// Quiet branch-local agenda at departure.
    pub clock: &'a Clock,
    /// Authoritative private lot with the current seller and buyer accounts.
    pub ledger: &'a Ledger,
}

/// The only projection intended for a game authorized to follow this resident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Passage {
    /// Actor crossing the home boundary.
    pub actor: u32,
    /// Valid home location for both departure and return.
    pub point: u32,
    /// Departure second.
    pub exit: u32,
    /// Return second.
    pub back: u32,
    /// Site of the counter, only if represented.
    pub counter: Option<u32>,
}

/// Wait on a closed edge before crossing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    /// Site reached at the start of the affected edge.
    pub place: u32,
    /// First second spent waiting.
    pub at: u32,
    /// Number of closed seconds at the site.
    pub seconds: u32,
}

/// Encounter with the assigned provider, before paying and collecting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meeting {
    /// Confirmed holder of the post.
    pub seller: u32,
    /// Service site.
    pub place: u32,
    /// Start after any opening wait.
    pub start: u32,
    /// Service completion, also the reservation second.
    pub end: u32,
}

/// Device-confirmed schedule independent of representation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Journey {
    /// From home to the service, including any wait on the road.
    pub outbound: Itinerary,
    /// Return with the portion after collection.
    pub inbound: Itinerary,
    /// Orthogonal street lengths for the outward and return paths.
    pub distance_cm: [u32; 2],
    /// Time away from home, including waiting and service.
    pub absence: u32,
    /// Cash paid once for the portion.
    pub expense: u32,
    /// Seconds spent waiting for opening after arrival.
    pub counter_wait: u32,
    /// Physical stop, if an edge was closed on entry.
    pub stop: Option<Stop>,
    /// Actual contact during service.
    pub meeting: Meeting,
    /// Second the seller took custody of the paid portion.
    pub payment: u32,
}

/// Coordinator's result. Only this successor should continue the branch.
#[derive(PartialEq, Eq)]
pub struct Delivery {
    /// Confirmed movement and encounter.
    pub journey: Journey,
    /// Arrival, service, collection and return cuts, in that order.
    pub agenda: [Tick; 4],
    /// Intermediate evidence after payment, before pickup.
    pub custody: Claim,
    /// Closed at the return second, with one portion in inventory.
    pub ledger: Ledger,
}

/// Atomic result of a private trip and its authorized projection.
#[derive(PartialEq, Eq)]
pub struct Trip {
    /// Private accounting and agenda.
    pub delivery: Delivery,
    /// What an authorized game can show.
    pub display: Passage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Link {
    home: u32,
    counter: Premise,
    seller: u32,
}

fn route_error(error: RouteError) -> SocietyError {
    match error {
        RouteError::UnknownPlace(_) => MISSING,
        RouteError::Refused(reason) => SocietyError::Refused(reason),
        RouteError::Transport(error) => error.into(),
    }
}

impl AuthoredVillage<'_> {
    /// Go to a staffed market or workshop, buy one prepared portion and return.
    /// The order and its two successors must be unused. Use a new order for each visit.
    ///
    /// # Errors
    /// Missing references or paths, denied admission, time or distance overflow,
    /// unavailable service, conflicting records and device failures publish nothing.
    pub fn visit(&self, gpu: &LocalGpu, visit: Visit<'_>, block: u32) -> Result<Trip> {
        let link = self.bind(visit)?;
        let a = link.home;
        let b = link.counter.place;
        let map = self.map();
        let outbound = gpu
            .route(map, [a, b], visit.clock.now, block)
            .map_err(route_error)?;
        let inbound = gpu.route(map, [b, a], 0, block).map_err(route_error)?;
        let paths = [outbound, inbound];
        let input = self.frame(visit, link, &paths)?;
        let response = gpu.resolve(Program::Services, &input, block)?;
        let (journey, display) = read(&input, &response, paths)?;
        let delivery = purchase::Run { gpu, block, map }.complete(visit, journey)?;
        Ok(Trip { delivery, display })
    }
}
