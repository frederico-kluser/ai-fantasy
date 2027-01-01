//! Individual food purchases, repayment and consumption.
use crate::{
    Call, Decision, Error, LocalGpu, Refusal, Rule,
    clock::Resolution,
    planning::MealPlan,
    production::{Worker, Workshop},
    resident::{Need, Resident},
    world_map::FoodSupply,
};

mod credit;
#[cfg(test)]
mod tests;
pub use credit::{CreditReview, Promise};
mod wire;
pub(crate) use wire::valid_reply;

/// Exclusive clock phase and resource for a seller's single food counter.
/// Zero is an independent resource on the clock, so station zero uses a
/// separate phase. Reserve both phases 2 and 3 for sales.
#[must_use]
pub fn sale_slot(place: u32) -> (u32, u32) {
    match place {
        0 => (3, 1),
        _ => (2, place),
    }
}

/// Agreed payment terms for one portion. Both prices and balances are integral.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terms {
    /// Money changes hands with the portion.
    Cash,
    /// A single obligation for the entire price. No money moves at sale.
    Credit {
        /// Promised payment instant in absolute world seconds.
        due: u64,
    },
}

/// A single bid on the current station revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order<'a> {
    /// Station revision against which the order was made.
    pub revision: u32,
    /// Buyer's current account, possibly after a shift.
    pub buyer: Worker,
    /// Private decision to seek local food at the instant of sale.
    pub plan: &'a MealPlan,
    /// Result of the bid for this station's [sale_slot].
    pub bid: Resolution,
    /// Positive whole units for one portion.
    pub price: u32,
    /// Agreed cash or credit transaction.
    pub terms: Terms,
}

/// Immutable receipt. Carry its latest version across both payment and eating.
/// An unpaid promise has a deadline but no payment time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sale {
    event: u64,
    owner: u32,
    place: u32,
    bought_at: u64,
    last: u64,
    price: u32,
    due: Option<u64>,
    debt: u32,
    paid_at: Option<u64>,
    consumed_at: Option<u64>,
}

impl Sale {
    /// Stable winning clock event. Identifies this sale and its obligation.
    #[must_use]
    pub fn event(&self) -> u64 {
        self.event
    }

    /// Buyer, sole owner of this portion and debtor in a credit purchase.
    #[must_use]
    pub fn owner(&self) -> u32 {
        self.owner
    }

    /// Workshop place identifying this creditor.
    #[must_use]
    pub fn place(&self) -> u32 {
        self.place
    }

    /// Original transfer of ownership, even after repayment.
    #[must_use]
    pub fn bought_at(&self) -> u64 {
        self.bought_at
    }

    /// Agreed price in whole units.
    #[must_use]
    pub fn price(&self) -> u32 {
        self.price
    }

    /// Agreed credit deadline, preserved on payment. Cash has no deadline.
    #[must_use]
    pub fn due(&self) -> Option<u64> {
        self.due
    }

    /// Outstanding principal, zero only after a confirmed transfer of funds.
    #[must_use]
    pub fn debt(&self) -> u32 {
        self.debt
    }

    /// Actual transfer of funds. Compare with [Self::due] to distinguish a late payment.
    #[must_use]
    pub fn paid_at(&self) -> Option<u64> {
        self.paid_at
    }

    /// Consumption time, or none while the buyer holds the portion.
    #[must_use]
    pub fn consumed_at(&self) -> Option<u64> {
        self.consumed_at
    }
}

/// Balances and receipt published together after a sale or repayment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trade {
    /// Updated workshop stock, cash, revision and time of the operation.
    pub workshop: Workshop,
    /// Updated buyer balance in the same accounting units.
    pub buyer: Worker,
    /// Receipt for this one portion.
    pub sale: Sale,
}

/// Private result for the owner of a purchased portion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meal {
    /// Updated receipt. Eating never settles the monetary debt.
    pub sale: Sale,
    /// Resident at the same instant, with the need returned by the device.
    pub resident: Resident,
}

/// A failed transaction publishes neither funds nor food nor a new need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeError {
    /// Bad framing, wrong slot, uninitialized resident or transport failure.
    Transport(Error),
    /// Device refusal. Keep the previous authoritative state.
    Refused(Refusal),
}

impl From<Error> for TradeError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

fn result(replies: Vec<Decision>) -> Result<Vec<u32>, TradeError> {
    let [row]: [Decision; 1] = replies.try_into().map_err(|_| Error::Reply)?;
    if let Some(reason) = row.refusal {
        return Err(TradeError::Refused(reason));
    }
    Ok(row.values)
}

impl LocalGpu {
    /// Sell one portion at the cut of an actual clock resolution.
    ///
    /// Submit all simultaneous bids to the same clock. Supply the latest
    /// workshop, buyer and local meal plan from that branch. The returned
    /// receipt owns the portion. An order alone cannot change hunger.
    ///
    /// # Errors
    /// An unrelated phase or resource is [Error::Shape]. The device rejects
    /// stale revisions, lost bids, other intents, inconsistent identities,
    /// invalid timestamps, empty stock, insufficient cash or overflow.
    pub fn buy(
        &self,
        workshop: Workshop,
        order: Order<'_>,
        block: u32,
    ) -> Result<Trade, TradeError> {
        let call = order.request(workshop)?;
        let row = result(self.evaluate(&[call], block)?)?;
        Ok(Trade::read(&row, None)?)
    }

    /// Pay an outstanding credit purchase in full, even after its deadline.
    ///
    /// Use the current seller and buyer accounts and the latest receipt
    /// from the same branch. Payment may follow eating or a new shift.
    /// Keep the returned revision. Replaying an old snapshot simulates an
    /// independent continuation, just as for [Self::produce].
    ///
    /// # Errors
    /// Rejects a repeated transfer, mismatched parties, reversed time,
    /// unavailable funds, overflow or any transport failure.
    pub fn repay(&self, trade: &Trade, now: u64, block: u32) -> Result<Trade, TradeError> {
        let call = trade.payment(now)?;
        let row = result(self.evaluate(&[call], block)?)?;
        Ok(Trade::read(&row, Some(trade.sale))?)
    }

    /// Consume one purchased portion at the confirmed resident cut.
    ///
    /// Keep both returned values. Payment and ownership are independent.
    /// Advance time separately with [Self::advance_residents].
    ///
    /// # Errors
    /// Rejects another owner, repeated consumption, a stale or uninitialized
    /// resident, a malformed receipt or any transport failure.
    pub fn consume(&self, sale: &Sale, person: &Resident, block: u32) -> Result<Meal, TradeError> {
        person.pressure().ok_or(Error::Shape)?;
        let call = sale.meal(person)?;
        let row = result(self.evaluate(&[call], block)?)?;
        Ok(Meal::read(&row, *sale, person)?)
    }
}
