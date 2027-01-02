//! Daily private books for an authored village. Keep each [Day] for audit.
//! Only a GPU can open offers or settle tickets. A [Pending] value can be
//! retained as the common prefix of two physical outcomes.
use crate::{
    LocalGpu,
    parameters::{Foundation, Values},
    production::{Worker, Workshop},
    resident::Need,
    shifts::{self, Calendar, Offer, Report, Resident, Schedule},
    society::{Program, SocietyError},
    world_map::authored::{AuthoredVillage, Home},
};
use std::fmt;

mod audit;
mod diagnosis;
mod origin;
pub use diagnosis::{Divergence, Investigation, Issue};
mod service;
pub use service::Service;
#[cfg(test)]
pub(crate) mod tests;
mod wire;

const DAY: u32 = 86400;
const HOUR: u32 = 3600;
const BAD: Error = Error::Device(SocietyError::Reply);
type Result<T> = std::result::Result<T, Error>;

/// A failed operation publishes no new cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Incompatible profile, ticket, address or chronology.
    Reference,
    /// Employment, routing, clock or production failed.
    Work(shifts::Error),
    /// Market transport, rejected input or malformed data.
    Device(SocietyError),
}

/// Terms common to a whole day. No counterparty or order amount is an input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terms {
    /// Interview delay in seconds for one to three successive authorized hours.
    pub calls: [u32; 3],
    /// Number of openings used, starting with index zero.
    pub hours: u32,
    /// Consecutive production cycles requested per successful admission.
    pub cycles: u32,
    /// Use adaptive bids instead of the posted price.
    pub learned: bool,
    /// Minimum food proficiency in points.
    pub minimum_skill: u32,
}

/// A single outstanding claim, tied to an actual delivery.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Debt {
    /// Original day origin in absolute seconds.
    pub day: u32,
    /// Resident with an equal right.
    pub creditor: u32,
    /// Whole coins on the original bill.
    pub price: u32,
    /// Unpaid principal in whole coins.
    pub amount: u32,
}

/// One paid portion still at the forecourt.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Custody {
    /// Original day origin.
    pub day: u32,
    /// Merchant holding the portion.
    pub seller: u32,
    /// Amount paid once.
    pub price: u32,
}

/// Private market records alongside the resident's employment account.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Book {
    /// Permanent resident ID.
    pub actor: u32,
    /// Held at home, excluding custody.
    pub food: u32,
    /// Wear on the issued tool, if any.
    pub wear: Option<Need>,
    /// Expectation for this local food item in centicoins.
    pub mean: u32,
    /// Amount owed to a trading partner, separate from employer debt.
    pub debt: Option<Debt>,
    /// Total rights against the other residents.
    pub rights: u32,
    /// Paid property awaiting collection.
    pub custody: Option<Custody>,
}

/// Result of screening this resident before the physical trip.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Decision {
    /// Stock already covers the daily windows or no current need.
    Supplied,
    /// The round trip cannot fit the available window.
    Unavailable,
    /// Collect an earlier purchase, with no second payment.
    Retry,
    /// A past bill still has overdue principal.
    Overdue,
    /// No reachable surplus after prior reservations.
    Empty,
    /// Limit and selling terms did not cross.
    Refused,
    /// One portion and the required cash are locked.
    Reserved,
}

/// One fully identified physical opportunity. Only the current cut accepts it.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Ticket {
    chain: u64,
    /// Absolute origin of the current day.
    pub day: u32,
    /// Buyer chosen by need, access and available resources.
    pub buyer: u32,
    /// Merchant selected from local production.
    pub seller: u32,
    /// Workshop site, also the location of the common forecourt.
    pub place: u32,
    /// Outbound travel time in seconds.
    pub outward: u32,
    /// Return travel time in seconds.
    pub returning: u32,
    /// Agreed price, zero for collection of an earlier sale.
    pub price: u32,
    /// Cash on hold before departure.
    pub reserved: u32,
}

/// The caller can answer only an already chosen physical attempt.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Response {
    /// Confirm all scheduled arrivals.
    Arrived,
    /// A blocked trip preserves prepaid ownership. Credit requires delivery.
    Blocked(Ticket),
    /// An objection before payment releases the reservation.
    Disputed(Ticket),
}

/// One resident's accounts and motivations at reservation.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Quote {
    /// Before today's shifts, excluding wages.
    pub opening: Book,
    /// After work and before installments.
    pub resident: Resident,
    /// Coins available after old installments, including reservations.
    pub cash: u32,
    /// Coins paid against an earlier bill.
    pub installment: u32,
    /// New portions earned in kind by this worker.
    pub produced: u32,
    /// Seconds at the food station.
    pub worked: u32,
    /// Household producer supplying new portions, if any.
    pub donor: Option<u32>,
    /// Inventory after sharing and before the market.
    pub pantry: u32,
    /// Unreserved excess expiring at closing.
    pub surplus: u32,
    /// Updated centicoin estimate at the time of bidding.
    pub mean: u32,
    /// Private limit and seller floor in whole coins.
    pub bid: u32,
    /// Minimum price including scarcity.
    pub ask: u32,
    /// Merchant considered, including rejected negotiations.
    pub merchant: Option<u32>,
    /// Decision and possible request for a physical response.
    pub decision: Decision,
    /// Bound request, present only on reservation or retry.
    pub ticket: Option<Ticket>,
}

/// Complete movements and closing record for one resident.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Receipt {
    /// Before settlement.
    pub quote: Quote,
    /// Closing record.
    pub book: Book,
    /// Cash after all payments and receipts.
    pub cash: u32,
    /// Today's down payment or full purchase amount.
    pub payment: u32,
    /// One portion actually received.
    pub delivered: bool,
    /// Unsold perishables, including released fresh reservations.
    pub lost: u32,
    /// One bit per completed meal in chronological order.
    pub meals: u32,
    /// Closing deficit with its remainder.
    pub hunger: Need,
}

/// One reproducible day of the coordinator's private journal.
#[derive(Clone, Eq, PartialEq)]
pub struct Day {
    /// Day origin in absolute seconds.
    pub start: u32,
    /// Tested policy.
    pub terms: Terms,
    /// Physical response to the pending cut.
    pub response: Response,
    /// Station before payroll.
    pub before: Workshop,
    /// All employment choices, grants and production records in time order.
    pub work: Vec<Report>,
    /// Station after handing out the fresh lots.
    pub after: Workshop,
    /// Announced price per portion.
    pub posted: u32,
    /// Total coins frozen at the intermediate cut.
    pub reserved: u32,
    /// Number of portions reserved at that cut.
    pub lots: u32,
    /// Accounts in ascending permanent ID order.
    pub receipts: Vec<Receipt>,
}

/// Current midnight cut. Employment reports move to the journal at closing.
#[derive(Clone, PartialEq, Eq)]
pub struct Market {
    // Confirmed imports for reconciliation until the following market close.
    pub(crate) services: Vec<Service>,
    chain: u64,
    schedule: Schedule,
    books: Vec<Book>,
    recipe: Values,
}

/// Cut before departure with no purchase payment applied yet.
#[derive(Clone, PartialEq, Eq)]
pub struct Pending {
    chain: u64,
    schedule: Schedule,
    terms: Terms,
    start: u32,
    recipe: Values,
    before: Workshop,
    after: Workshop,
    posted: u32,
    reserved: u32,
    lots: u32,
    quotes: Vec<Quote>,
}

impl fmt::Debug for Pending {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pending").finish_non_exhaustive()
    }
}

impl fmt::Debug for Market {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Market").finish_non_exhaustive()
    }
}

impl Market {
    /// Connect the original settlement, tool owners and directed journeys.
    /// Availability is a daily interval measured from midnight.
    ///
    /// # Errors
    /// Rejects invalid calendars, altered profiles and failed route lookups.
    pub fn open(
        gpu: &LocalGpu,
        map: &AuthoredVillage<'_>,
        base: &Foundation<'_>,
        hours: &[Calendar],
        block: u32,
    ) -> Result<Self> {
        integrity(base)?;
        let schedule = Schedule::open(gpu, map, base, hours, block).map_err(Error::Work)?;
        Self::connect(schedule, base)
    }

    fn connect(schedule: Schedule, base: &Foundation<'_>) -> Result<Self> {
        let mut books = Vec::new();
        for person in schedule.people() {
            let actor = person.account.id;
            let free = person.calendar.free;
            if free.from > free.until || free.until > DAY {
                return Err(Error::Reference);
            }
            let settler = base
                .settlement
                .people
                .iter()
                .find(|s| s.account.id == actor)
                .ok_or(Error::Reference)?;
            let profile = base
                .profiles
                .iter()
                .find(|s| s.actor == actor)
                .ok_or(Error::Reference)?;
            books.push(Book {
                actor,
                food: settler.allocated.into(),
                wear: profile.tool,
                mean: 700,
                debt: None,
                rights: 0,
                custody: None,
            });
        }
        books.sort_by_key(|book| book.actor);
        Ok(Self {
            schedule,
            books,
            recipe: base.forecast.values,
            chain: base.seed,
            services: Vec::new(),
        })
    }

    /// Latest clock, station, resident balances, homes and calendars.
    #[must_use]
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Market books in ascending actor order.
    #[must_use]
    pub fn books(&self) -> &[Book] {
        &self.books
    }

    /// Submit up to three authorized shifts and open a counter before travel.
    /// A new competition starts in each period. A rejected worker gets no wages.
    ///
    /// # Errors
    /// Rejects invalid hours, unavailable slots, overflows and failed receipts.
    pub fn reserve(&self, gpu: &LocalGpu, terms: Terms, block: u32) -> Result<Pending> {
        let start = u32::try_from(self.schedule.clock().now).map_err(|_| Error::Reference)?;
        if !(1..=3).contains(&terms.hours) || start.checked_add(2 * DAY).is_none() {
            return Err(Error::Reference);
        }
        let mut schedule = self.schedule.clone();
        for index in 0..terms.hours {
            let offer = Offer {
                day: start,
                index,
                call_after: terms.calls[index as usize],
                minimum_skill: terms.minimum_skill,
                release: schedule.holder().is_some(),
                available: true,
                access: true,
            };
            schedule = schedule
                .run_cycles(gpu, offer, terms.cycles, block)
                .map_err(Error::Work)?;
        }
        let request = self.encode(&schedule, terms, start)?;
        let reply = gpu
            .resolve(Program::Households, &request, block)
            .map_err(Error::Device)?;
        let chain = wire::bind(wire::terms_key(self.chain, terms), &request, &reply);
        self.read(schedule, terms, chain, &reply)
    }
}

impl Pending {
    /// Private decisions, accessible before paying or resolving a trip.
    #[must_use]
    pub fn quotes(&self) -> &[Quote] {
        &self.quotes
    }

    /// Completed work and location of the forecourt.
    #[must_use]
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Spend a reservation exactly once in this branch. Retain a clone to
    /// compare alternative outcomes from the identical pre-arrival cut.
    ///
    /// # Errors
    /// Rejects an unrelated attempt, malformed data or inconsistent accounts.
    pub fn close(self, gpu: &LocalGpu, response: Response, block: u32) -> Result<(Market, Day)> {
        let request = self.encode(response)?;
        let reply = gpu
            .resolve(Program::Households, &request, block)
            .map_err(Error::Device)?;
        let chain = wire::bind(self.chain, &request, &reply);
        self.read(response, chain, &reply)
    }
}

fn valid_need(n: Need) -> bool {
    n.points <= 10000 && n.remainder < HOUR && (n.points < 10000 || n.remainder == 0)
}

fn allocation(count: u32, distributed: u32, remaining: u32, shortage: u32, total: u32) -> bool {
    count == distributed
        && distributed.checked_add(remaining) == Some(total)
        && distributed.checked_add(shortage) == Some(100)
}

fn integrity(base: &Foundation<'_>) -> Result<()> {
    let v = &base.settlement;
    let count = v.people.iter().filter(|s| s.allocated).count();
    if !allocation(
        count as u32,
        v.distributed,
        v.remaining,
        v.shortage,
        base.forecast.values.portions,
    ) {
        return Err(Error::Reference);
    }
    if !base.profiles.iter().all(|p| p.tool.is_none_or(valid_need)) {
        return Err(Error::Reference);
    }
    for p in &v.people {
        let founder = v
            .initial
            .people
            .iter()
            .find(|f| f.account.id == p.account.id);
        if p.account.cash != founder.map_or(0, |f| f.account.cash) {
            return Err(Error::Reference);
        }
    }
    Ok(())
}
