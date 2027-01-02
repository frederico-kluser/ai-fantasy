//! A private coordinator for the household market and a local repair counter.
//! Keep each food [Day] and [Round] in the same branch. A [Counter] can be
//! cloned before a physical response. The resulting [Guild] owns the only
//! station cut to use for the following day. No private directory or bid is
//! intended for presentation to a player.
use crate::{
    LocalGpu, biography,
    households::{self, Day, Market, Pending, Response, Terms},
    practice::{self, Practice},
    recall::{Memory, MemoryError},
    resident::Need,
    society::{Program, SocietyError},
};
use std::fmt;

pub mod month;
pub mod quality;
mod school;
#[cfg(test)]
mod tests;
mod wire;

type Result<T> = std::result::Result<T, Error>;
const BAD: Error = Error::Device(SocietyError::Reply);
const DAY: u32 = 86400;

/// Failed calls never replace the previous confirmed cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Invalid period, visibility, or source census.
    Reference,
    /// Request or answer rejected by HCS1.
    Device(SocietyError),
    /// Earlier market or workshop refusal.
    Market(households::Error),
    /// A demonstration could not be confirmed.
    Lesson(biography::Error),
    /// The learner did not receive the evidence.
    Memory(MemoryError),
}

/// Local opportunities, independent of the names or abilities of residents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy {
    /// Available stalls at the station, zero through two.
    pub stalls: u32,
    /// How many of the first stalls can publish notices to the forecourt.
    pub published: u32,
    /// Outside option per job, in whole coins. Choosing it books no repair.
    pub alternative: u32,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            stalls: 2,
            published: 2,
            alternative: 0,
        }
    }
}

impl Policy {
    /// Check the authoring limits before requesting a new day.
    ///
    /// # Errors
    /// Refuses announcements without stalls and values outside the profile.
    pub fn validate(self) -> Result<()> {
        if self.published > self.stalls || self.stalls > 2 || self.alternative > 10000 {
            return Err(Error::Reference);
        }
        Ok(())
    }
}

/// First cause of a provider's availability or refusal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    /// No available stall.
    Closed,
    /// No outstanding request.
    Quiet,
    /// Other work is worth at least as much.
    Alternative,
    /// A proposal was made, possibly still private.
    Offered,
    /// Absent or unavailable.
    Away,
    /// No more material.
    Empty,
}

/// One private offer and its daily accounting.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Offer {
    /// Provider's permanent ID.
    pub provider: u32,
    /// Participation decision.
    pub decision: Decision,
    /// Expected payment per repair, zero without an evaluation.
    pub price: u32,
    /// Whether customers could know this proposal.
    pub announced: bool,
    /// Number of completed deliveries.
    pub clients: u32,
    /// Seconds of repair work.
    pub seconds: u32,
    /// Unused seconds of offered repair capacity.
    pub idle: u32,
    /// Net earnings in whole coins. The station supplies the material.
    pub income: u32,
}

/// Use of one issued tool as of the appointment window.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Use {
    /// Tool owner's ID.
    pub actor: u32,
    /// Food work today, in seconds.
    pub worked: u32,
    /// Whole coins available just before the counter opens.
    pub cash: u32,
    /// Wear after work. None if no tool was issued.
    pub wear: Option<Need>,
    /// Productive seconds since issue or the last successful delivery.
    pub seconds: u32,
    /// Request exists, even if not filled.
    pub requested: bool,
}

/// Confirmed service for a specific owner, identified by day and position.
/// Potential precision is private until a later observation is authorized.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Delivery {
    /// Absolute origin of the day in seconds.
    pub day: u32,
    /// One-based position at this station on that day.
    pub index: u32,
    /// Tool owner.
    pub customer: u32,
    /// Trained repairer.
    pub provider: u32,
    /// Workshop site.
    pub place: u32,
    /// First second of work.
    pub start: u32,
    /// First free second after work.
    pub end: u32,
    /// Seconds since appointments opened.
    pub wait: u32,
    /// Coins transferred once.
    pub price: u32,
    /// Customer and provider balances immediately after this transfer.
    pub balances: [u32; 2],
    /// Condition measured before work.
    pub wear_before: Need,
    /// Potential precision entering the repair, in points.
    pub precision: u32,
    /// Practice ledger entry recording the completed work and feedback.
    pub receipt: practice::Receipt,
}

/// Private daily evidence. Keep alongside the associated food market cut.
#[derive(Clone, Eq, PartialEq)]
pub struct Round {
    /// Day origin, in absolute seconds.
    pub day: u32,
    /// Authoring conditions for this day.
    pub policy: Policy,
    /// Tool use and unfilled needs, in census order.
    pub usage: Vec<Use>,
    /// Number of requests at opening.
    pub demand: u32,
    /// Providers and alternatives. Empty on the teaching day.
    pub offers: Vec<Offer>,
    /// Ordered settled deliveries.
    pub deliveries: Vec<Delivery>,
}

/// Retrospective classification, unavailable as an input to the auction.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Label {
    /// Provider's permanent ID.
    pub provider: u32,
    /// Deliveries in this slice of the journal.
    pub count: u32,
    /// Whether the requested classification threshold is met.
    pub active: bool,
}

#[derive(Clone, Eq, PartialEq)]
struct Member {
    actor: u32,
    memory: Memory,
    practice: Practice,
    drill: practice::Receipt,
    drill_station: crate::production::Workshop,
}

#[derive(Clone, Eq, PartialEq)]
struct Class {
    before: Market,
    teacher: u32,
    members: [Member; 2],
}

/// Trusted coordinator of one market and its private repair history.
#[derive(Clone, Eq, PartialEq)]
pub struct Guild {
    market: Market,
    class: Option<Class>,
    usage: [u32; 100],
    history: Vec<Round>,
    inspections: Vec<quality::Inspection>,
    opinions: quality::Ledger,
}

/// Unsettled market, carrying the exact repair history of its branch.
#[derive(Clone, Eq, PartialEq)]
pub struct Counter {
    prior: Guild,
    pending: Pending,
}

impl fmt::Debug for Guild {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Guild").finish_non_exhaustive()
    }
}

impl Guild {
    /// Take ownership of a fresh authored market. No profession is assigned.
    ///
    /// # Errors
    /// Rejects late enrollment or an incomplete aptitude table.
    pub fn open(market: Market) -> Result<Self> {
        let schedule = market.schedule();
        if schedule.clock().now != 0
            || schedule.profiles.len() != 100
            || market.books().len() != 100
        {
            return Err(Error::Reference);
        }
        Ok(Self {
            market,
            class: None,
            usage: [0; 100],
            history: Vec::new(),
            inspections: Vec::new(),
            opinions: quality::Ledger::default(),
        })
    }

    /// Midnight balances and workshop after all teaching and delivery costs.
    #[must_use]
    pub fn market(&self) -> &Market {
        &self.market
    }

    /// Complete private daily repair journal.
    #[must_use]
    pub fn history(&self) -> &[Round] {
        &self.history
    }

    /// Original first food close, before either exercise. Use this only as
    /// evidence for the first day, never as the next operating station.
    #[must_use]
    pub fn before_training(&self) -> Option<&Market> {
        self.class.as_ref().map(|class| &class.before)
    }

    /// Demonstrator and both confirmed exercises, in chronological order.
    #[must_use]
    pub fn training(&self) -> Option<(u32, [(u32, practice::Receipt); 2])> {
        let class = self.class.as_ref()?;
        Some((
            class.teacher,
            class.members.each_ref().map(|m| (m.actor, m.drill)),
        ))
    }

    /// Open the next household market before a possible physical reply.
    ///
    /// # Errors
    /// Returns the refusal without altering the station or journal.
    pub fn reserve(&self, gpu: &LocalGpu, terms: Terms, block: u32) -> Result<Counter> {
        let pending = self
            .market
            .reserve(gpu, terms, block)
            .map_err(Error::Market)?;
        Ok(Counter {
            prior: self.clone(),
            pending,
        })
    }

    /// Classify a slice of up to 30 recorded days. Zero-based, end exclusive.
    ///
    /// # Errors
    /// Rejects missing participants, invalid ranges, or a failed projection.
    pub fn classify(
        &self,
        gpu: &LocalGpu,
        days: std::ops::Range<usize>,
        minimum: u32,
        block: u32,
    ) -> Result<[Label; 2]> {
        let slice = self.history.get(days).ok_or(Error::Reference)?;
        let pair = self.class.as_ref().ok_or(Error::Reference)?;
        let providers = pair.members.each_ref().map(|m| m.actor);
        wire::labels(gpu, providers, slice, minimum, block)
    }
}

impl Counter {
    /// Inspect the original private food offers and associated trip tickets.
    #[must_use]
    pub fn pending(&self) -> &Pending {
        &self.pending
    }

    /// Resolve food, use and service in chronological windows. On the first
    /// day the GPU selects a demonstration and two exercises instead of sales.
    ///
    /// # Errors
    /// Rejects foreign tickets, unverified costs, malformed records or failed
    /// device operations. No partial result can be obtained.
    pub fn close(
        self,
        gpu: &LocalGpu,
        response: Response,
        policy: Policy,
        block: u32,
    ) -> Result<(Guild, Day, Round)> {
        if !self.prior.inspections.is_empty() {
            return Err(Error::Reference);
        }
        policy.validate()?;
        let (market, day) = self
            .pending
            .close(gpu, response, block)
            .map_err(Error::Market)?;
        let mut next = self.prior;
        next.market = market;
        let round = next.post(gpu, &day, policy, block)?;
        next.history.push(round.clone());
        Ok((next, day, round))
    }
}
