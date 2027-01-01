//! Private household and employment snapshots. Keep these with the trusted
//! coordinator. A [Meeting] only attests to overlapping visits. A reader's
//! knowledge still requires an authorized [crate::biography::Notice].
use crate::{
    LocalGpu,
    biography::{Fact, Kind},
    clock::{Clock, ClockError, Event, Resolution},
    production::{Production, ProductionError, Shift, WORK_PHASE, Worker, Workshop},
    society::{Program, SocietyError},
    trade::Sale,
    world_map::{FoodSupply, Occupation, RouteError, WorldMap},
};
use std::fmt;

#[cfg(test)]
mod tests;
mod wire;
use wire::Decision;

/// Failure of the whole operation. Keep the previous snapshot.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// Invalid shape, unknown reference or reserved ID.
    Format,
    /// Full page, or a trip outside the 32-bit time horizon.
    Capacity,
    /// Map generation, occupation or travel failure.
    Map(RouteError),
    /// Device unavailable, rejected proposal or malformed reply.
    Device(SocietyError),
    /// Clock or grant failure.
    Clock(ClockError),
    /// Refused or malformed settlement.
    Production(ProductionError),
}

/// The recipe requires one individual portion per person in [from, until).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Horizon {
    /// Food measured in portions at the indicated site.
    pub food: FoodSupply,
    /// First second of the initial allocation.
    pub from: u32,
    /// Exclusive end of this stock assessment.
    pub until: u32,
}

/// Immutable geography and the GPU's independent allocation or diagnosis.
#[derive(Clone, Eq, PartialEq)]
pub struct Households<'a> {
    map: WorldMap<'a>,
    horizon: Horizon,
    occupation: Occupation,
}

impl<'a> Households<'a> {
    /// Allocate one initial portion per founder where available.
    ///
    /// # Errors
    /// Rejects empty assessment intervals and propagates occupation failures.
    pub fn form(
        gpu: &LocalGpu,
        map: WorldMap<'a>,
        horizon: Horizon,
        block: u32,
    ) -> Result<Self, Error> {
        if horizon.from >= horizon.until {
            return Err(Error::Format);
        }
        let occupation = gpu.occupy(map, horizon.food, block).map_err(Error::Map)?;
        Ok(Self {
            map,
            horizon,
            occupation,
        })
    }

    /// Exact recipe, including its assessment period.
    #[must_use]
    pub fn horizon(&self) -> Horizon {
        self.horizon
    }

    /// Includes the reason for incompatible conditions, even on a housing shortage.
    #[must_use]
    pub fn occupation(&self) -> &Occupation {
        &self.occupation
    }

    /// Borrowed source, including generated maps.
    #[must_use]
    pub fn map(&self) -> WorldMap<'a> {
        self.map
    }
}

/// Half-open interval in whole simulated seconds.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Period {
    /// First included second.
    pub from: u32,
    /// First excluded second.
    pub until: u32,
}

/// An explicit tie, independent of employment and shared housing.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Role {
    /// Related resident ID.
    Relative(u32),
    /// Account ID with explicit authority to transact.
    Signatory(u32),
}

/// A directed relation of the worker at the indicated location.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Tie {
    /// Relationship and object in its own ID space.
    pub role: Role,
    /// Registered place on the map.
    pub place: u32,
    /// Dates of this relationship alone.
    pub period: Period,
}

/// Private initial conditions for one food producer and one serial station.
/// The employer and station are separate identities. Carry the latest balances.
#[derive(Clone, Eq, PartialEq)]
pub struct Profile {
    /// Actor and personal account.
    pub worker: Worker,
    /// Residence interval, starting at the first cut.
    pub residence: Period,
    /// Other resident who employs this actor.
    pub employer: u32,
    /// Employment interval as a food producer.
    pub employment: Period,
    /// Employer's station. Place and remaining stock must match the initial occupation.
    pub station: Workshop,
    /// Up to eight independent ties.
    pub ties: Vec<Tie>,
    /// An earlier purchase retained verbatim. Only trade may change it.
    pub purchase: Option<Sale>,
}

/// Terms for one production cycle.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Offer {
    /// Permitted arrival seconds.
    pub window: Period,
    /// Positive working time in seconds.
    pub seconds: u32,
    /// Material consumed for the single portion.
    pub inputs: u32,
    /// Whole accounting units earned per second.
    pub wage_per_second: u32,
}

/// One confirmed stay from the coordinator's local cast.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Presence {
    /// Resident ID.
    pub person: u32,
    /// Site on the same map.
    pub place: u32,
    /// Occupied time.
    pub period: Period,
}

/// A proposal for the next round trip, including the contingencies for a
/// missed or invalidated shift. The GPU decides the destination and activity.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Journey {
    /// Increasing event ID, in 1..u32::MAX.
    pub event: u32,
    /// Absolute departure second.
    pub leave: u32,
    /// Job terms if still employed. The slot length also bounds the other activities.
    pub shift: Offer,
    /// Public place for seeking work or company.
    pub square: u32,
    /// Current hunger deficit in basis points.
    pub hunger: u32,
    /// Current need for company in basis points.
    pub loneliness: u32,
    /// One other resident whose stay is already known to the coordinator.
    pub peer: Option<Presence>,
}

/// The chosen use of the slot.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Purpose {
    /// Attend to personal needs at home.
    Home,
    /// Attend the offered shift.
    Work,
    /// Look for another position, without a guaranteed hire.
    Search,
    /// Seek company, without a guaranteed meeting.
    Company,
}

/// First simultaneous second at a site. This carries no disclosure.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Meeting {
    /// The other resident.
    pub person: u32,
    /// First shared second.
    pub at: u32,
}

/// Private receipt of one complete round trip and any resulting production.
#[derive(Clone, Eq, PartialEq)]
pub struct Visit {
    /// Opportunity available at departure, including declined offers.
    pub offer: Option<Offer>,
    /// Purpose chosen on the device.
    pub purpose: Purpose,
    /// Addressed Philox word for the decision.
    pub word: u32,
    /// Confirmed actor, place and attendance interval.
    pub stay: Presence,
    /// Return second, including the directed trip home.
    pub home_at: u32,
    /// Shared presence, independent of the chosen activity.
    pub meeting: Option<Meeting>,
    /// Actual completion on the serial clock.
    pub resolution: Resolution,
    /// MER-01 settlement, only for completed work.
    pub production: Option<Production>,
}

impl fmt::Debug for Visit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Visit").finish_non_exhaustive()
    }
}

impl Visit {
    /// Private annotation for a separate arrival event in [crate::biography::Book].
    /// Supply that clock's unique ID and confirm it at the start of the stay.
    #[must_use]
    pub fn arrival(&self, event: u32) -> Fact {
        Fact {
            event,
            actor: self.stay.person,
            place: self.stay.place,
            kind: Kind::Stay,
            until: self.stay.period.until,
            target: None,
            organization: None,
            amount: None,
            cause: None,
        }
    }
}

/// One immutable branch. The serial clock is reserved for this worker and station.
#[derive(Clone, Eq, PartialEq)]
pub struct Routine<'a> {
    map: WorldMap<'a>,
    profile: Profile,
    building: u32,
    home: u32,
    clock: Clock,
    visits: Vec<Visit>,
}

impl fmt::Debug for Routine<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Routine").finish_non_exhaustive()
    }
}

impl<'a> Routine<'a> {
    /// Bind a food producer to an actual assigned dwelling.
    ///
    /// # Errors
    /// Refuses missing residents, invalid ties, out-of-map sites and bad pages.
    pub fn start(
        gpu: &LocalGpu,
        homes: &Households<'a>,
        profile: Profile,
        seed: u64,
        block: u32,
    ) -> Result<Self, Error> {
        let words = wire::register(homes, &profile)?;
        let reply = wire::resolve(gpu, &words, block)?;
        Self::registered(homes, profile, seed, &reply)
    }

    /// Building ID and its place ID.
    #[must_use]
    pub fn home(&self) -> (u32, u32) {
        (self.building, self.home)
    }

    /// Current private links, balances and stocks.
    #[must_use]
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// Private chronology of committed visits.
    #[must_use]
    pub fn visits(&self) -> &[Visit] {
        &self.visits
    }

    /// Confirmed clock, including seed and next cursor.
    #[must_use]
    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    /// Close only the employment interval, leaving the source branch intact.
    ///
    /// # Errors
    /// Rejects retroactive, repeated and out-of-contract termination.
    pub fn dismiss(&self, gpu: &LocalGpu, at: u32, block: u32) -> Result<Self, Error> {
        let words = self.termination(at);
        let reply = wire::resolve(gpu, &words, block)?;
        let tick = gpu
            .advance_clock(&self.clock, at.into(), block)
            .map_err(Error::Clock)?;
        self.terminated(tick.clock, &reply)
    }

    /// Resolve one round trip atomically. A successful work visit includes the
    /// settlement. All other purposes leave the station and accounts unchanged.
    ///
    /// # Errors
    /// Both alternatives must be reachable in both directions. Failures in the
    /// route, choice, clock, production or framing leave this branch unchanged.
    pub fn step(&self, gpu: &LocalGpu, day: Journey, block: u32) -> Result<Self, Error> {
        self.admit(day)?;
        let travel = self.travel(gpu, day, block)?;
        let words = self.request(day, travel);
        let reply = wire::resolve(gpu, &words, block)?;
        let choice = Decision::decode(&words, &reply)?;
        let event = choice.event(&words);
        let mut clock = self.clock.clone();
        clock.events.push(event);
        let tick = gpu
            .advance_clock(&clock, choice.home_at.into(), block)
            .map_err(Error::Clock)?;
        let [resolution] = tick.resolved.as_slice() else {
            return Err(wire::REPLY);
        };
        if resolution.event != event || !resolution.granted {
            return Err(wire::REPLY);
        }
        let mut visit = choice.visit(day, *resolution);
        if visit.purpose == Purpose::Work {
            let shift = self.shift(day.shift, *resolution);
            let paid = gpu
                .produce(self.profile.station, shift, event.due, block)
                .map_err(Error::Production)?;
            visit.production = Some(paid);
        }
        Ok(self.commit(visit, tick.clock))
    }

    fn shift(&self, offer: Offer, work: Resolution) -> Shift {
        Shift {
            revision: self.profile.station.revision,
            worker: self.profile.worker,
            work,
            seconds_per_portion: offer.seconds,
            inputs_per_portion: offer.inputs,
            wage_per_second: offer.wage_per_second,
        }
    }

    fn commit(&self, visit: Visit, clock: Clock) -> Self {
        let mut next = self.clone();
        next.clock = clock;
        if let Some(done) = visit.production {
            next.profile.station = done.workshop;
            next.profile.worker = done.worker;
        }
        next.visits.push(visit);
        next
    }
}
