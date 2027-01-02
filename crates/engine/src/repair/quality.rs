//! One shared appointment per day. Keep this coordinator's books private.
//! The lifetime of an individual repair is tested after each production day.
use super::*;

pub mod conversation;
mod receipt;
#[cfg(test)]
mod tests;

/// Limits and opportunities, common to everyone in the village.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conditions {
    /// Feedback in points for the two initial exercises, used on day one only.
    pub training: u32,
    /// Grade in points of the single unit consumed on delivery.
    pub material: u32,
    /// Maximum expenditure per customer, also limited by actual holdings.
    pub budget: u32,
    /// Additional seconds before an experienced provider can start.
    pub wait: u32,
}

impl Default for Conditions {
    fn default() -> Self {
        Self {
            training: 8000,
            material: 5000,
            budget: 100000,
            wait: 0,
        }
    }
}

impl Conditions {
    /// Check the authoring range before requesting the food close.
    ///
    /// # Errors
    /// Rejects unbounded costs, feedback, material grades or waiting times.
    pub fn validate(self) -> Result<()> {
        if self.training > 10000 || self.material > 10000 || self.budget > 100000 || self.wait > 600
        {
            return Err(Error::Reference);
        }
        Ok(())
    }
}

/// Coordinator link to one person's receipt in an earlier conversation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Opinion {
    /// Recipient of this specific information.
    pub actor: u32,
    /// Subject of this account.
    pub provider: u32,
    /// Midnight of the original repair.
    pub day: u32,
    /// One-based position within that day.
    pub index: u32,
    /// Customer who witnessed the event.
    pub witness: u32,
    /// One for direct experience, two for hearsay, three for a correction.
    pub version: u32,
    /// Local memory receipt.
    pub receipt: u32,
    /// Evidentiary weight in points.
    pub weight: u32,
    /// Absolute second of learning.
    pub at: u32,
    /// Signed impact as evaluated by the recipient.
    pub effect: i32,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(in crate::repair) struct Ledger {
    pub(in crate::repair) entries: Vec<Opinion>,
    pub(in crate::repair) conversations: Vec<crate::bulletins::Circuit>,
}

/// First binding consideration in the comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// A proposal or both proposals exceeded the client's budget.
    Budget,
    /// Only one proposal or none was available.
    Unavailable,
    /// Best price, stable order in a tie.
    Price,
    /// A supported reputation outweighed a price difference.
    Trust,
    /// Waiting reversed the ordering before delay.
    Wait,
}

/// Private record of a candidate. The client's assessment uses the announced
/// terms and personal trust. The number of previous receipts is for audit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Bid {
    /// Trained provider.
    pub provider: u32,
    /// Confirmed deliveries completed before this day.
    pub completed: u32,
    /// Quoted coins.
    pub price: u32,
    /// Additional delay in seconds.
    pub wait: u32,
    /// Client's own assessment of this provider, or zero without evidence.
    pub trust: i32,
    /// Prior expectation of quality in points.
    pub expected: u32,
    /// Lower is preferable among affordable available proposals.
    pub score: i32,
    /// Material, availability and travel permit service today.
    pub available: bool,
}

/// Private comparison for the highest priority request able to attend.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// Requesting actor.
    pub actor: u32,
    /// Effective expenditure limit in coins.
    pub budget: u32,
    /// Candidates in stable workshop order.
    pub bids: [Bid; 2],
    /// Confirmed provider, absent on refusal.
    pub provider: Option<u32>,
    /// Cause of the choice or refusal.
    pub reason: Reason,
}

/// First inspection finding a failure after productive use.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Failure {
    /// Original delivery's midnight.
    pub day: u32,
    /// Original delivery's one-based index.
    pub index: u32,
    /// Owner of the tool.
    pub customer: u32,
    /// Repairer responsible for the original delivery.
    pub provider: u32,
    /// Total productive seconds at the inspection that found the defect.
    pub usage: u32,
    /// Rated productive seconds before failure.
    pub durability: u32,
}

/// Service with both a payment receipt and the customer's evaluation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Work {
    /// The actual repair. Its price and duration also apply to rework.
    pub delivery: Delivery,
    /// Grade of the one unit consumed.
    pub material: u32,
    /// Quality actually produced.
    pub produced: u32,
    /// Points visible to this customer on delivery.
    pub observed: u32,
    /// Points the same customer expected before service.
    pub expected: u32,
    /// Lifetime in productive seconds until a defect.
    pub durability: u32,
    /// Earlier defect addressed by this payment, if any.
    pub rework: Option<Failure>,
}

/// Daily evidence, including failures still waiting for their turn.
#[derive(Clone, PartialEq, Eq)]
pub struct Inspection {
    /// Absolute day origin in seconds.
    pub day: u32,
    /// Inputs for this assessment.
    pub conditions: Conditions,
    /// Individual decision if any customer could attend.
    pub choice: Option<Choice>,
    /// One settled service, absent when nobody hired.
    pub work: Option<Work>,
    /// Newly detected failures only.
    pub failures: Vec<Failure>,
}

impl Inspection {
    fn new(day: u32, conditions: Conditions) -> Self {
        Self {
            day,
            conditions,
            choice: None,
            work: None,
            failures: Vec::new(),
        }
    }
}

impl Guild {
    /// Latest private daily assessment in the one-appointment profile.
    #[must_use]
    pub fn inspection(&self) -> Option<&Inspection> {
        self.inspections.last()
    }

    /// Chronological journal, including days with no service.
    #[must_use]
    pub fn inspections(&self) -> &[Inspection] {
        &self.inspections
    }

    /// Latest supported view of this provider held by this resident.
    #[must_use]
    pub fn opinion(&self, actor: u32, provider: u32) -> Option<Opinion> {
        self.opinions
            .entries
            .iter()
            .rev()
            .find(|o| o.actor == actor && o.provider == provider)
            .copied()
    }
}

impl Counter {
    /// Resolve food, hourly use and at most one quality-tracked repair.
    /// Begin on the first day and continue with this profile throughout.
    ///
    /// # Errors
    /// Refuses a different profile, unknown terms, a stale receipt, an
    /// inaccessible device or any partial settlement.
    pub fn close_quality(
        self,
        gpu: &LocalGpu,
        response: Response,
        conditions: Conditions,
        block: u32,
    ) -> Result<(Guild, Day, Round)> {
        let (guild, day, _) = self.close_with_food(gpu, response, conditions, block)?;
        let round = guild.history.last().ok_or(BAD)?.clone();
        Ok((guild, day, round))
    }

    pub(super) fn close_with_food(
        self,
        gpu: &LocalGpu,
        response: Response,
        conditions: Conditions,
        block: u32,
    ) -> Result<(Guild, Day, Market)> {
        conditions.validate()?;
        let mut next = self.prior;
        if next.history.len() != next.inspections.len() {
            return Err(Error::Reference);
        }
        let (market, day) = self
            .pending
            .close(gpu, response, block)
            .map_err(Error::Market)?;
        next.market = market.clone();
        let policy = Policy {
            stalls: 0,
            published: 0,
            alternative: 0,
        };
        let request = next.request(&day, policy)?;
        let mut round = next.dispatch(gpu, &request, conditions.training, block)?;
        let mut inspection = Inspection::new(day.start, conditions);
        if day.start > 0 {
            let mut session = receipt::Session {
                guild: &mut next,
                round: &mut round,
                inspection: &mut inspection,
            };
            session.resolve(gpu, &request, block)?;
        }
        next.inspections.push(inspection);
        next.history.push(round);
        Ok((next, day, market))
    }
}
