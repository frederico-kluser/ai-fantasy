//! A coordinator's private employment ledger for the authored food station.
//!
//! Keep the [Foundation] and map together.
//! Only the GPU screens applicants, decides attendance, grants work and
//! settles production. Each [Schedule::step](crate::shifts::Schedule::step)
//! returns a new cut. Keep the original to compare two offers without
//! charging either branch twice. Do not publish the census.
use crate::{
    LocalGpu,
    clock::{Clock, ClockError, Event, Resolution},
    parameters::{Foundation, Opening, Values},
    production::{Production, ProductionError, Shift, WORK_PHASE, Worker, Workshop},
    resident::Need,
    routines::{Meeting, Period},
    society::{Program, SocietyError},
    world_map::{
        Itinerary, RouteError,
        authored::{AuthoredVillage, Home, Use},
    },
};
use std::{collections::BTreeMap, fmt};

mod enrollment;
pub(crate) mod origin;
mod receipt;
#[cfg(test)]
pub(crate) mod tests;

type Result<T> = std::result::Result<T, Error>;
const BAD: Error = Error::Device(SocietyError::Reply);

/// Failure publishes neither a new schedule nor a partial payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A missing or repeated participant, home, profile or opening.
    Reference,
    /// A directed path cannot be confirmed or its cost exceeds a u32.
    Route(RouteError),
    /// Opening or census rejected, or an inconsistent reply.
    Device(SocietyError),
    /// The agenda did not confirm the planned interval.
    Clock(ClockError),
    /// A granted shift could not settle in full.
    Production(ProductionError),
}

/// Private initial commitments supplied by the coordinator, one per resident.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Calendar {
    /// Existing account ID.
    pub actor: u32,
    /// Absolute availability, including both trips.
    pub free: Period,
    /// Hunger at the initial cut, with its fractional remainder.
    pub hunger: Need,
    /// Prior debt to this workshop, in currency units. Employment cannot collect it.
    pub debt: u32,
}

/// Terms of one opening. The actor is deliberately absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    /// Absolute day origin in seconds, a multiple of 86,400.
    pub day: u32,
    /// Index in the authorized station's periods.
    pub index: u32,
    /// Seconds from the opening until the one-second common interview.
    pub call_after: u32,
    /// Minimum production skill in basis points.
    pub minimum_skill: u32,
    /// Terminate the previous contract at the start of the period.
    pub release: bool,
    /// Whether the station offers work in this period.
    pub available: bool,
    /// Actual access to the interior, learned after the interview.
    pub access: bool,
}

/// One worker's latest private records.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Resident {
    /// Account including the wages already received.
    pub account: Worker,
    /// Home in its original namespace.
    pub home: Home,
    /// Origin and return site of all trips.
    pub place: u32,
    /// Food aptitude supplied by the formation program.
    pub skill: u32,
    /// The resident already holds a creator-defined position.
    pub fixed: bool,
    /// Original availability, carried debt and current hunger.
    pub calendar: Calendar,
}

/// First refusal or confirmed outcome recorded by the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The vacancy was withdrawn.
    Closed,
    /// Hunger at the start of the period took precedence.
    Hungry,
    /// A different worker still holds this contract.
    Reserved,
    /// Food aptitude below the threshold.
    Skill,
    /// Availability excludes the interview or planned end.
    Busy,
    /// Cannot reach the interview in time.
    Late,
    /// Cannot get home in the available window.
    Return,
    /// A whole cycle lacks inputs.
    Materials,
    /// The station cannot meet the whole wage.
    Funds,
    /// A fixed position prevents this assignment.
    Fixed,
    /// Applied and met the successful candidate.
    Applied,
    /// Attended and completed the work cycle.
    Worked,
    /// Was selected but could not enter.
    Denied,
}

/// A confirmed round trip, including rejected applications.
#[derive(Clone, PartialEq, Eq)]
pub struct Trip {
    /// From the resident's address to the shared forecourt.
    pub outbound: Itinerary,
    /// Back home after the interview or completed cycle.
    pub returning: Itinerary,
    /// First shared second with one other applicant, without disclosure.
    pub meeting: Option<Meeting>,
}

/// One line of a private census, in stable actor order.
#[derive(Clone, PartialEq, Eq)]
pub struct Decision {
    /// Account and calendar before this opening.
    pub before: Resident,
    /// First cause of absence, or the result of applying.
    pub reason: Reason,
    /// Directed route and co-presence, if this person applied.
    pub trip: Option<Trip>,
    /// Hunger at the end, independently of any payment.
    pub hunger: Need,
}

/// The opportunity, links and every resulting choice share a single origin.
#[derive(Clone, PartialEq, Eq)]
pub struct Report {
    /// Exact external terms, for comparing continuations.
    pub offer: Offer,
    /// The authorized hour and building.
    pub opening: Opening,
    /// Employer books at opening.
    pub before: Workshop,
    /// Holder before any termination.
    pub previous: Option<u32>,
    /// Absolute second when all candidates were present outside.
    pub call: u32,
    /// Number of willing and eligible applicants who travelled.
    pub applicants: u32,
    /// Candidate chosen before the gate was tested.
    pub selected: Option<u32>,
    /// Holder after any release and admission.
    pub holder: Option<u32>,
    /// The full population, including people who stayed home.
    pub decisions: Vec<Decision>,
    /// Grant for the work itself, absent if access was denied.
    pub grant: Option<Resolution>,
    /// Exactly one payment for the granted work, or none.
    pub production: Option<Production>,
}

#[derive(Clone, PartialEq, Eq)]
struct Path {
    out: u32,
    back: u32,
    outbound: Vec<u32>,
    returning: Vec<u32>,
}

struct Receipt {
    report: Report,
    event: Option<Event>,
    until: u32,
}

/// Private cut of one employer's calendar, personal accounts and shift history.
#[derive(Clone, PartialEq, Eq)]
pub struct Schedule {
    clock: Clock,
    station: Workshop,
    values: Values,
    slots: Vec<Opening>,
    roads: BTreeMap<u32, Path>,
    people: Vec<Resident>,
    pub(crate) profiles: Vec<crate::parameters::Aptitude>,
    holder: Option<u32>,
    history: Vec<Report>,
}

impl fmt::Debug for Schedule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Schedule").finish_non_exhaustive()
    }
}

impl Schedule {
    /// Private accounts and needs, in canonical order after the first shift.
    #[must_use]
    pub fn people(&self) -> &[Resident] {
        &self.people
    }

    /// Full station balances after the last confirmed settlement.
    #[must_use]
    pub fn station(&self) -> Workshop {
        self.station
    }

    /// Current employment, independent of any creator-defined posts.
    #[must_use]
    pub fn holder(&self) -> Option<u32> {
        self.holder
    }

    /// Complete private record in chronological order.
    #[must_use]
    pub fn history(&self) -> &[Report] {
        &self.history
    }

    /// Serial clock at the last closed period.
    #[must_use]
    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    fn settle(&mut self, gpu: &LocalGpu, grant: Resolution, block: u32) -> Result<Production> {
        let employee = self
            .people
            .iter_mut()
            .find(|p| p.account.id == grant.event.actor)
            .ok_or(BAD)?;
        let shift = Shift {
            revision: self.station.revision,
            worker: employee.account,
            work: grant,
            seconds_per_portion: self.values.seconds_per_portion,
            inputs_per_portion: self.values.inputs_per_portion,
            wage_per_second: self.values.wage_per_second,
        };
        let paid = gpu
            .produce(self.station, shift, self.clock.now, block)
            .map_err(Error::Production)?;
        self.station = paid.workshop;
        employee.account = paid.worker;
        Ok(paid)
    }

    fn commit(&self, gpu: &LocalGpu, packet: Receipt, block: u32) -> Result<Self> {
        let Receipt {
            mut report,
            event,
            until,
        } = packet;
        let mut next = self.clone();
        next.clock.events.extend(event);
        let tick = gpu
            .advance_clock(&next.clock, until.into(), block)
            .map_err(Error::Clock)?;
        if !tick.clock.events.is_empty() || tick.clock.now != u64::from(until) {
            return Err(BAD);
        }
        next.clock = tick.clock;
        next.people = report
            .decisions
            .iter()
            .map(|entry| {
                let mut resident = entry.before;
                resident.calendar.hunger = entry.hunger;
                resident
            })
            .collect();
        match (event, tick.resolved.as_slice()) {
            (None, []) => {}
            (Some(request), &[grant]) if grant.granted && grant.event == request => {
                report.grant = Some(grant);
                report.production = Some(next.settle(gpu, grant, block)?);
            }
            _ => return Err(BAD),
        }
        next.holder = report.holder;
        next.history.push(report);
        Ok(next)
    }

    /// Screen the whole village for one authorized period. Keep the old cut on error.
    ///
    /// # Errors
    /// Rejects invalid openings, retroactive or overlapping periods, intervals
    /// over one day, missing travelers, a bad grant or a failed settlement.
    pub fn step(&self, gpu: &LocalGpu, offer: Offer, block: u32) -> Result<Self> {
        let request = self.request(offer)?;
        let reply = gpu
            .resolve(Program::Shifts, &request, block)
            .map_err(Error::Device)?;
        self.commit(gpu, self.decode(offer, &reply)?, block)
    }
}

impl Schedule {
    // Encode the requested block in the same one-interval screening units.
    // The selected grant still settles against the original per-portion recipe.
    fn screening(&self, cycles: u32) -> Result<Self> {
        if cycles == 0 {
            return Err(Error::Reference);
        }
        let mut book = self.clone();
        let scale = |n: u32| n.checked_mul(cycles).ok_or(Error::Reference);
        book.values.seconds_per_portion = scale(self.values.seconds_per_portion)?;
        book.values.inputs_per_portion = scale(self.values.inputs_per_portion)?;
        Ok(book)
    }

    /// Book several consecutive cycles inside one confirmed opening.
    /// The same trip, interview, attendance and clock grant cover all cycles.
    /// Screening accepts a total material commitment of at most 16 units.
    ///
    /// # Errors
    /// As for [Self::step], including insufficient time for the whole
    /// interval. Rejects zero cycles and unrepresentable aggregate terms.
    pub fn run_cycles(
        &self,
        gpu: &LocalGpu,
        offer: Offer,
        cycles: u32,
        block: u32,
    ) -> Result<Self> {
        let book = self.screening(cycles)?;
        let request = book.request(offer)?;
        let reply = gpu
            .resolve(Program::Shifts, &request, block)
            .map_err(Error::Device)?;
        self.commit(gpu, book.decode(offer, &reply)?, block)
    }

    pub(crate) fn take_reports(&mut self) -> Vec<Report> {
        std::mem::take(&mut self.history)
    }

    pub(crate) fn outbound(&self, place: u32) -> Result<&[u32]> {
        let path = self.roads.get(&place).ok_or(Error::Reference)?;
        Ok(&path.outbound)
    }

    pub(crate) fn costs(&self, place: u32) -> Result<[u32; 2]> {
        let path = self.roads.get(&place).ok_or(Error::Reference)?;
        Ok([path.out, path.back])
    }
}

impl Schedule {
    // The enclosing private market cut has checked timeliness and stock.
    pub(crate) fn service_accounts(
        &mut self,
        station: Workshop,
        customer: Worker,
        provider: Worker,
    ) -> Result<()> {
        let locate = |id| {
            self.people
                .iter()
                .position(|p| p.account.id == id)
                .ok_or(Error::Reference)
        };
        let from = locate(customer.id)?;
        let to = locate(provider.id)?;
        let debit = self.people[from].account.cash.checked_sub(customer.cash);
        let credit = provider.cash.checked_sub(self.people[to].account.cash);
        if from == to || debit.is_none() || debit != credit {
            return Err(Error::Reference);
        }
        self.people[from].account = customer;
        self.people[to].account = provider;
        self.station = station;
        Ok(())
    }
}

impl Schedule {
    pub(crate) fn after_drill(&mut self, station: Workshop) {
        self.station = station;
    }
}
