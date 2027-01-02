//! One food lot, its accounts and the claims against its stock. Feed confirmed
//! [Permit]s and agenda resolutions from the same world branch. Only the trusted
//! coordinator may submit authorizations, payment terms or physical observations.
//! The returned ledger is private to the coordinator, including rejected bids.
use crate::{
    Error, LocalGpu, Refusal,
    clock::{Event, Resolution},
    goals::Permit,
    resident::Need,
    society::{Program, SocietyError},
    trade::Terms,
};

mod input;
mod reply;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::{paid, stocked};

type Result<T> = std::result::Result<T, SocietyError>;
const BAD: SocietyError = SocietyError::Reply;
const HEADER: usize = 12;
const OP: usize = 20;
const LIMIT: usize = 64;

/// Immutable terms of one revision and its opening stock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offer {
    /// Positive service resource ID from the meal proposal.
    pub id: u32,
    /// Positive version of the terms, shared by all operations.
    pub revision: u32,
    /// Counter for payment and local pickup.
    pub place: u32,
    /// Account holding the opening stock.
    pub seller: u32,
    /// Price per portion in whole coins, 1 through 10,000.
    pub price: u32,
    /// Earliest service second.
    pub opens: u32,
    /// Latest inclusive second for an unpaid hold.
    pub closes: u32,
    /// Opening number of portions in this lot.
    pub stock: u32,
}

/// Opening or confirmed account. Hunger here records meal effects only.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Account {
    /// Unique account holder in this ledger.
    pub actor: u32,
    /// Whole coins including any frozen for payment.
    pub cash: u32,
    /// Food deficit with fractional progress.
    pub hunger: Need,
}

/// A confirmed account including any pending holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Balance {
    /// Whole account at this cut.
    pub account: Account,
    /// Part of cash unavailable for spending.
    pub frozen: u32,
}

/// Disjoint quantities published by the device.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lot {
    /// Available at the seller.
    pub free: u32,
    /// Held pending settlement.
    pub reserved: u32,
    /// Paid or financed, still at the counter.
    pub custody: u32,
    /// Picked up, now in the respective buyers' inventories.
    pub carried: u32,
    /// Removed from inventories for consumption.
    pub consumed: u32,
}

/// One command at the batch instant. Every follow-up identifies its reservation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action<'a> {
    /// Request one portion under agreed terms from a completed service.
    Reserve {
        /// Authorization from the goal owner's branch.
        permit: &'a Permit,
        /// Last possible payment second, strictly after this batch.
        until: u32,
        /// Cash or one promise due after the hold.
        terms: Terms,
    },
    /// Settle the hold and issue a local pickup event.
    Pay(u32),
    /// Report the world observed at or after the issued event.
    Collect {
        /// Reservation ID.
        order: u32,
        /// Resolution of the current local pickup event.
        grant: Resolution,
        /// Actual site of the buyer.
        place: u32,
        /// Whether the counter is accessible.
        access: bool,
    },
    /// Ask for a new attempt after an obstruction.
    Retry(u32),
    /// Return the unit and reverse settlement atomically.
    Cancel {
        /// Reservation ID.
        order: u32,
        /// Seller's consent to reverse this purchase.
        authorized: bool,
    },
    /// Consume one collected portion.
    Eat(u32),
    /// Repay the entire outstanding promise after pickup.
    Repay(u32),
    /// An authorized expense between two accounts on this same ledger.
    Send {
        /// Recipient of the coins.
        to: u32,
        /// Positive amount.
        amount: u32,
    },
}

/// Trusted actor's intent. The offer revision and operation ID are mandatory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Operation<'a> {
    /// Positive unique ID, also the order ID for a reservation.
    pub id: u32,
    /// Acting account.
    pub actor: u32,
    /// Expected offer version.
    pub revision: u32,
    /// Single proposed change.
    pub action: Action<'a>,
}

/// Immutable operation result. Failed attempts have no financial effects.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// Posted.
    Applied,
    /// No free portion.
    Stock,
    /// Insufficient liquid coins.
    Funds,
    /// No eligible order in this phase.
    Closed,
    /// Wrong holder, authorization or pickup event.
    Denied,
    /// Offer terms or version do not match.
    Stale,
    /// Lost access, location or grant. Replan the pickup.
    Obstructed,
    /// Seller cannot yet reverse the payment.
    RefundFunds,
}

/// Current condition of the unique portion assigned by a successful hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    /// Stock held. The amount is frozen cash, zero for agreed credit.
    Reserved,
    /// Waiting for local pickup.
    Paid,
    /// Still in custody after a failed attempt.
    Blocked,
    /// Available in the buyer's inventory.
    Taken,
    /// Consumed by the owner.
    Eaten,
    /// Released without settlement.
    Expired,
    /// Reversed with the corresponding refund or debt cancellation.
    Cancelled,
}

/// Current entitlement on the original reservation receipt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Claim {
    /// Current location or terminal disposition.
    pub stage: Stage,
    /// Last change of stage in world seconds.
    pub changed_at: u32,
    /// Frozen coins while reserved. After settlement, outstanding principal.
    pub amount: u32,
    /// Resolve this event on the shared agenda before reporting collection.
    pub pending: Option<Event>,
}

/// Durable reference to an attempted operation. The resource and seller
/// come from [Ledger::offer]. Each reservation refers to one portion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Entry {
    /// A proposal to acquire one unit.
    Reserve {
        /// Meal goal identifier.
        objective: u32,
        /// Revision of the goal that selected the proposal.
        plan: u32,
        /// Offer selected by the buyer.
        offer: u32,
        /// Version selected by the buyer.
        revision: u32,
        /// Quoted amount before settlement.
        price: u32,
        /// Last payment second.
        until: u32,
        /// Payment agreement.
        terms: Terms,
    },
    /// Settle the referenced reservation.
    Pay(u32),
    /// Report pickup of the referenced portion.
    Collect(u32),
    /// Schedule another pickup.
    Retry(u32),
    /// Request a compensating operation.
    Cancel(u32),
    /// Transfer to the consumption sink.
    Eat(u32),
    /// Attempt full repayment.
    Repay(u32),
    /// Request a cash transfer.
    Send {
        /// Destination account.
        to: u32,
        /// Requested amount.
        amount: u32,
    },
}

/// Operation history and any entitlement it originated.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Stable operation ID.
    pub id: u32,
    /// Account that made the request.
    pub actor: u32,
    /// World second of the attempt.
    pub at: u32,
    /// Requested action and its references.
    pub entry: Entry,
    /// Immutable result at submission.
    pub status: Status,
    /// Current state, present only on a successful reservation.
    pub claim: Option<Claim>,
}

/// Confirmed, branch-local accounting. Retain only the successor selected
/// by the coordinator. Never combine two copies of the same balances.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ledger {
    words: Vec<u32>,
    lot: Lot,
    balances: Vec<Balance>,
    receipts: Vec<Receipt>,
}

impl Ledger {
    /// Validate an opening lot and two to sixteen distinct accounts at second zero.
    ///
    /// # Errors
    /// Returns device refusals, malformed replies or transport errors.
    pub fn open(gpu: &LocalGpu, offer: Offer, people: &[Account], block: u32) -> Result<Self> {
        Self::resolve(gpu, input::initial(offer, people)?, block)
    }

    /// Close one later second. Submit all simultaneous operations together.
    /// An empty batch can expire unpaid holds. The entire journal fits 64 operations.
    ///
    /// # Errors
    /// Duplicate IDs, time or integrity failures reject the whole batch.
    /// A valid loser gets a receipt. The previous ledger stays available.
    pub fn advance(
        &self,
        gpu: &LocalGpu,
        at: u32,
        batch: &[Operation<'_>],
        block: u32,
    ) -> Result<Self> {
        Self::resolve(gpu, input::append(&self.words, at, batch)?, block)
    }

    fn resolve(gpu: &LocalGpu, words: Vec<u32>, block: u32) -> Result<Self> {
        let reply = gpu.resolve(Program::Pickup, &words, block)?;
        reply::decode(&words, &reply)
    }

    /// Replay a private HCP1 input journal in one dispatch.
    ///
    /// # Errors
    /// Rejects bad framing, damaged journals, device refusals and transport failures.
    pub fn reopen(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Result<Self> {
        Self::resolve(gpu, input::parse(bytes)?, block)
    }

    /// Save canonical inputs, with a checksum against accidental damage.
    /// The coordinator must protect authenticity and branch identity separately.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        input::pack(&self.words)
    }

    /// Immutable opening terms, including price, seller and place.
    #[must_use]
    pub fn offer(&self) -> Offer {
        let w = &self.words;
        Offer {
            id: w[1],
            revision: w[2],
            place: w[3],
            price: w[4],
            opens: w[5],
            closes: w[6],
            stock: w[7],
            seller: w[8],
        }
    }

    /// Last closed second.
    #[must_use]
    pub fn at(&self) -> u32 {
        self.words[9]
    }

    /// Current distribution of the opening stock.
    #[must_use]
    pub fn lot(&self) -> Lot {
        self.lot
    }

    /// Confirmed account by exact identity.
    #[must_use]
    pub fn balance(&self, actor: u32) -> Option<&Balance> {
        self.balances.iter().find(|a| a.account.actor == actor)
    }

    /// All operations in device order, including refused requests.
    #[must_use]
    pub fn receipts(&self) -> &[Receipt] {
        &self.receipts
    }

    /// Exact receipt, for inspecting an earlier operation without resubmitting.
    #[must_use]
    pub fn receipt(&self, id: u32) -> Option<&Receipt> {
        self.receipts.iter().find(|r| r.id == id)
    }
}

/// Exact rows from one confirmed private cut for a successor credit owner.
/// This carries evidence only. The receiving device must verify the two
/// statuses, IDs, buyer, credit terms, delivery and full outstanding principal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Voucher {
    offer: Offer,
    order: Receipt,
    collection: Receipt,
    at: u32,
}

impl Ledger {
    /// Copy two receipts by exact ID for the receiving device. A transfer
    /// retires this ledger's PoC repayment path for the corresponding sale.
    ///
    /// # Errors
    /// Returns a shape error for unknown references.
    pub fn voucher(&self, order: u32, collection: u32) -> Result<Voucher> {
        Ok(Voucher {
            offer: self.offer(),
            order: *self.receipt(order).ok_or(Error::Shape)?,
            collection: *self.receipt(collection).ok_or(Error::Shape)?,
            at: self.at(),
        })
    }
}

impl Voucher {
    /// Offer, price and seller account.
    #[must_use]
    pub fn offer(&self) -> Offer {
        self.offer
    }
    /// First requested row. A reservation carries terms, owner and principal.
    #[must_use]
    pub fn order(&self) -> Receipt {
        self.order
    }
    /// Second requested row. A pickup carries the order and delivery second.
    #[must_use]
    pub fn collection(&self) -> Receipt {
        self.collection
    }
    /// Last confirmed second of the originating ledger.
    #[must_use]
    pub fn at(&self) -> u32 {
        self.at
    }
}

impl Ledger {
    // Check the opening rows against the census before joining their histories.
    pub(crate) fn began_with(&self, people: &[Account]) -> bool {
        let Ok(expected) = input::initial(self.offer(), people) else {
            return false;
        };
        self.words[0] == expected[0]
            && self.words.get(HEADER..expected.len()) == Some(&expected[HEADER..])
    }
}
