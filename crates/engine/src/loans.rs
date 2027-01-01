//! One heard promise, one financed portion and its bilateral settlement.
//! The trusted coordinator authenticates a single branch, the employer's
//! payroll authorization and each observer's detached evidence. Keep the
//! book private. Only [Opinion] is intended for personal decisions.
use crate::{
    Error, LocalGpu,
    pickup::{Entry, Ledger, Offer, Receipt as PickupReceipt, Stage, Status},
    scene::Act,
    society::{Program, SocietyError},
    trade::Terms as Price,
    turns::{Agreement, Terms},
};

mod opinion;
mod reply;
#[cfg(test)]
mod tests;
mod wire;
pub use opinion::{Address, Change, Evaluation, Judgment, Notice, Opinion, Update};

const HEAD: usize = 64;
const ROW: usize = 20;
const LIMIT: usize = 64;
const BAD: SocietyError = SocietyError::Reply;
type Result<T> = std::result::Result<T, SocietyError>;

/// An opening observation. The purchase ledger retains authority until delivery.
#[derive(Clone, Copy)]
pub struct Opening<'a> {
    /// Same branch as the two-party agreement. Account IDs are person IDs.
    pub ledger: &'a Ledger,
    /// A distinct third account funding confirmed work.
    pub employer: u32,
}

/// Handoff of a financed sale. The coordinator archives the source ledger and
/// retires its settlement path on success. Retain its prior cut on failure.
pub struct Delivery {
    /// Last authoritative purchase cut, with no holds on the three accounts.
    pub ledger: Ledger,
    /// Reservation receipt ID.
    pub order: u32,
    /// Successful collection receipt ID for this reservation.
    pub collection: u32,
}

/// A single authorized operation on the current version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Manually transfer a positive part of the remaining principal.
    Pay(u32),
    /// Ask the debtor's GPU policy to settle in full at or after the deadline.
    Decide {
        /// Balance needed for other commitments.
        protected: u32,
    },
    /// Confirmed wage paid from the employer's account to the debtor.
    Wage(u32),
    /// Creditor submits a newly heard agreement for the open principal.
    Extend(Agreement),
    /// Close time and evaluate arrears without moving coins.
    Review,
}

/// One operation from the coordinator. Reuse the exact command for a retry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Command {
    /// Consecutive number in this book, starting at one.
    pub id: u32,
    /// World second, strictly after the previous financial cut.
    pub at: u32,
    /// Expected open financial revision.
    pub revision: u32,
    /// Authorized person acting on their own account.
    pub actor: u32,
    /// Proposed operation.
    pub action: Action,
}

/// What the device actually posted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Requested payment was transferred.
    Paid,
    /// Debtor chose to pay the whole principal.
    Settled,
    /// Employer paid a confirmed wage.
    Earned,
    /// Bilateral extension applied.
    Extended,
    /// Clock advanced.
    Reviewed,
    /// The debtor kept funds needed for other commitments.
    Deferred,
}

/// Private financial state at a confirmed second.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct State {
    /// World second.
    pub at: u32,
    /// Zero for the social promise, one upon delivery, then one per command.
    pub revision: u32,
    /// Last second for on-time payment under the current agreement.
    pub due: u32,
    /// Debtor's balance.
    pub debtor_cash: u32,
    /// Creditor's balance.
    pub creditor_cash: u32,
    /// Employer's balance.
    pub payroll: u32,
    /// Debtor's outstanding principal.
    pub debt: u32,
    /// Creditor's receivable in the same currency.
    pub right: u32,
    /// First second in arrears, retained through extensions and repayment.
    pub first_late: Option<u32>,
    /// Second of full payment.
    pub paid_at: Option<u32>,
    /// Actual second of physical delivery, absent before the handoff.
    pub delivered_at: Option<u32>,
    /// Whether the remaining balance is currently overdue.
    pub overdue: bool,
}

/// Original response, including balances immediately after this command.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    /// Local operation number.
    pub id: u32,
    /// Acting account.
    pub actor: u32,
    /// Device decision.
    pub outcome: Outcome,
    /// Resulting cut, independent of later entries.
    pub state: State,
    /// Accepted amendment fact, for an extension only.
    pub amendment: Option<u64>,
}

/// An immutable origin and its private financial continuation. Clones represent
/// alternative branches, never independently spendable copies in one branch.
#[derive(Clone, Eq, PartialEq)]
pub struct Contract {
    words: Vec<u32>,
    state: State,
    receipts: Vec<Receipt>,
}

impl std::fmt::Debug for Contract {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Contract").finish_non_exhaustive()
    }
}

impl Contract {
    /// Validate mutually heard social terms against the opening lot.
    /// Cash and inventory still belong to the purchase ledger.
    ///
    /// # Errors
    /// Returns missing references, device refusal or transport failure.
    pub fn promise(
        gpu: &LocalGpu,
        agreement: Agreement,
        opening: Opening<'_>,
        block: u32,
    ) -> Result<Self> {
        Self::resolve(gpu, wire::promise(agreement, opening)?, block).map(|pair| pair.0)
    }

    /// Transfer settlement authority, including all three cash accounts,
    /// from a confirmed [crate::pickup::Voucher]. Only one open debt can be taken over.
    ///
    /// # Errors
    /// Wrong references, divergent terms, collection or balances preserve this cut.
    pub fn deliver(&mut self, gpu: &LocalGpu, delivery: Delivery, block: u32) -> Result<State> {
        let mut words = self.words.clone();
        wire::handoff(&mut words, delivery)?;
        let (next, _) = Self::resolve(gpu, words, block)?;
        *self = next;
        Ok(self.state)
    }

    /// Append a new command or retrieve the original receipt by exact replay.
    ///
    /// # Errors
    /// Rejects stale revisions, altered replays, capacity and device failures.
    pub fn post(&mut self, gpu: &LocalGpu, command: Command, block: u32) -> Result<Receipt> {
        let words = wire::append(&self.words, wire::command(command));
        let (next, selected) = Self::resolve(gpu, words, block)?;
        let receipt = selected.ok_or(BAD)?;
        *self = next;
        Ok(receipt)
    }

    fn resolve(gpu: &LocalGpu, words: Vec<u32>, block: u32) -> Result<(Self, Option<Receipt>)> {
        let out = gpu.resolve(Program::Loans, &words, block)?;
        reply::book(words, &out)
    }

    /// Private canonical journal for a trusted branch.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        wire::pack(&self.words)
    }

    /// Validate framing and reconstruct all financial receipts on the GPU.
    ///
    /// # Errors
    /// Reports corrupted data, refusals and transport failures.
    pub fn reopen(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Result<Self> {
        Self::resolve(gpu, wire::parse(bytes, 0)?, block).map(|pair| pair.0)
    }

    /// Financial cut, for the coordinator only.
    #[must_use]
    pub fn state(&self) -> State {
        self.state
    }

    /// All accepted operations in order.
    #[must_use]
    pub fn receipts(&self) -> &[Receipt] {
        &self.receipts
    }

    /// Identity of the original spoken request.
    #[must_use]
    pub fn origin(&self) -> u64 {
        wire::wide(&self.words, 19)
    }

    /// Identity of the heard acceptance.
    #[must_use]
    pub fn acceptance(&self) -> u64 {
        wire::wide(&self.words, 23)
    }

    /// Mutually accepted original terms. See [State] for the current deadline.
    #[must_use]
    pub fn terms(&self) -> Terms {
        let w = &self.words;
        Terms {
            creditor: w[10],
            debtor: w[11],
            account: w[12],
            good: w[13],
            quantity: w[14],
            amount: w[15],
            due: w[16],
            version: w[17],
        }
    }

    /// Reservation and collection operation numbers, after a handoff.
    #[must_use]
    pub fn sale(&self) -> Option<(u32, u32)> {
        self.state
            .delivered_at
            .map(|_| (self.words[45], self.words[56]))
    }
}
