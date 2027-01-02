//! Thirty consecutive days of one calibrated village. These cuts contain private
//! books, physical tickets and personal observations. Keep them in the trusted
//! coordinator. Export only observations authorized for the game's audience.
use super::*;
use crate::{
    bulletins::{Circuit, Window},
    households::{Divergence, Investigation},
    production::Workshop,
};
use quality::{Conditions, conversation::Assessment};

mod accounts;
pub use accounts::Account;
#[cfg(test)]
mod tests;

const PROFILE: Terms = Terms {
    hours: 3,
    calls: [200, 60, 60],
    cycles: 16,
    minimum_skill: 0,
    learned: true,
};

#[derive(Clone, Eq, PartialEq)]
struct Ledger {
    trace: Investigation,
    accounts: Vec<Account>,
}

/// Immutable midnight, including the outcomes of the latest three talk slots.
#[derive(Clone, Eq, PartialEq)]
pub struct Month {
    guild: Guild,
    terms: Terms,
    ledger: Ledger,
}

/// Common prefix before any food ticket has a physical outcome.
#[derive(Clone, Eq, PartialEq)]
pub struct Travel {
    counter: Counter,
    terms: Terms,
    ledger: Ledger,
}

/// Settled books and the original meeting, before the first opportunity to speak.
#[derive(Clone, Eq, PartialEq)]
pub struct Gathering {
    guild: Guild,
    circuit: Circuit,
    terms: Terms,
    ledger: Ledger,
}

impl fmt::Debug for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Month").finish_non_exhaustive()
    }
}

impl fmt::Debug for Travel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Travel").finish_non_exhaustive()
    }
}

impl fmt::Debug for Gathering {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gathering").finish_non_exhaustive()
    }
}

impl Month {
    /// Start at the formation midnight. Keep the same three shifts, adaptive
    /// prices, feedback, material grade and appointment terms for every day.
    ///
    /// # Errors
    /// Rejects a later origin, a partial census or non-calibrated terms.
    pub fn open(market: Market, terms: Terms) -> Result<Self> {
        if terms != PROFILE {
            return Err(Error::Reference);
        }
        let guild = Guild::open(market.clone())?;
        let ledger = Ledger {
            trace: Investigation::new(market),
            accounts: Vec::new(),
        };
        Ok(Self {
            guild,
            terms,
            ledger,
        })
    }

    /// The original authoring terms.
    #[must_use]
    pub fn terms(&self) -> Terms {
        self.terms
    }

    /// All rounds, evaluations, personal evidence and completed conversations.
    #[must_use]
    pub fn guild(&self) -> &Guild {
        &self.guild
    }

    /// Original food receipts in chronological order, before any workshop import.
    #[must_use]
    pub fn days(&self) -> &[Day] {
        self.ledger.trace.days()
    }

    /// Reconciled transfers and station use in the same order as [Self::days].
    #[must_use]
    pub fn accounts(&self) -> &[Account] {
        &self.ledger.accounts
    }

    /// Food-only closing for a zero-based day. Never resume the village from it.
    #[must_use]
    pub fn food(&self, index: usize) -> Option<&Market> {
        self.ledger.trace.food(index)
    }

    /// Midnight including practice or service. Also the following day's opening.
    #[must_use]
    pub fn closed(&self, index: usize) -> Option<&Market> {
        self.ledger.trace.after(index)
    }

    /// First difference in a separate food journal, without replay or mutation.
    #[must_use]
    pub fn first(&self, copy: &[Day]) -> Option<Divergence> {
        self.ledger.trace.first(copy)
    }

    /// Index the initial midnight and both station cuts per day for diagnosis.
    /// Keep the full history separately. This index cannot restore a village.
    ///
    /// # Errors
    /// Requires a nonzero profile and a valid archive size.
    pub fn witness(&self, profile: u64) -> Result<Vec<u8>> {
        self.ledger.trace.witness(profile).map_err(Error::Market)
    }

    /// Match a private diagnostic index to this history.
    ///
    /// # Errors
    /// Rejects altered order, identity, framing, profile or rules.
    pub fn confirm(&self, profile: u64, bytes: &[u8]) -> Result<()> {
        self.ledger
            .trace
            .confirm(profile, bytes)
            .map_err(Error::Market)
    }

    /// Advance one day, with clear paths and all three talk slots open.
    ///
    /// # Errors
    /// Propagates any refusal without changing this cut.
    pub fn advance(&self, gpu: &LocalGpu, block: u32) -> Result<Self> {
        self.reserve(gpu, block)?
            .settle(gpu, Response::Arrived, block)?
            .finish(gpu, Window::default(), block)
    }

    /// Conduct three work periods and open the household reservations.
    ///
    /// # Errors
    /// Rejects a thirty-first day, an inconsistent history or failed dispatch.
    pub fn reserve(&self, gpu: &LocalGpu, block: u32) -> Result<Travel> {
        let days = self.days().len();
        if days >= 30 || self.ledger.trace.closed() != self.guild.market() {
            return Err(Error::Reference);
        }
        let lengths = [
            self.accounts().len(),
            self.guild.history().len(),
            self.guild.inspections().len(),
            self.guild.conversations().len(),
        ];
        if lengths != [days; 4]
            || self.guild.market().schedule().clock().now != days as u64 * u64::from(DAY)
        {
            return Err(Error::Reference);
        }
        Ok(Travel {
            counter: self.guild.reserve(gpu, self.terms, block)?,
            terms: self.terms,
            ledger: self.ledger.clone(),
        })
    }
}

impl Travel {
    /// Exact private tickets and claims at the departure boundary.
    #[must_use]
    pub fn pending(&self) -> &Pending {
        self.counter.pending()
    }

    /// Settle the original travel response once, account for the workshop,
    /// then ask the device to open the meeting. Clone before branching.
    ///
    /// # Errors
    /// Rejects foreign tickets, skipped intervals, incomplete receipts,
    /// unmatched money, work or inventory, and device failures.
    pub fn settle(mut self, gpu: &LocalGpu, response: Response, block: u32) -> Result<Gathering> {
        let (guild, day, food) =
            self.counter
                .close_with_food(gpu, response, Conditions::default(), block)?;
        if day.terms != self.terms || day.response != response {
            return Err(BAD);
        }
        let account = guild.account(gpu, &day, block)?;
        let drills = guild.drills(&food, day.start)?;
        let circuit = guild.conversation(gpu, &day, block)?.circuit().clone();
        self.ledger
            .trace
            .retain_workshop(food, guild.market(), day, &drills)
            .map_err(Error::Market)?;
        self.ledger.accounts.push(account);
        Ok(Gathering {
            guild,
            circuit,
            terms: self.terms,
            ledger: self.ledger,
        })
    }
}

impl Gathering {
    /// Settled workshop before anyone can hear a new report.
    #[must_use]
    pub fn guild(&self) -> &Guild {
        &self.guild
    }

    /// Original private source and access at the start of the meeting.
    #[must_use]
    pub fn circuit(&self) -> &Circuit {
        &self.circuit
    }

    /// Resolve the first window and the two regular opportunities that follow.
    /// A second call branches from this same pre-speech cut.
    ///
    /// # Errors
    /// Rejects invalid windows, device failures and incomplete conversations.
    pub fn finish(&self, gpu: &LocalGpu, first: Window, block: u32) -> Result<Month> {
        let talk = Assessment::resume(&self.guild, &self.circuit)
            .step(gpu, first, block)?
            .step(gpu, Window::default(), block)?
            .step(gpu, Window::default(), block)?;
        Ok(Month {
            guild: self.guild.with_assessment(&talk)?,
            terms: self.terms,
            ledger: self.ledger.clone(),
        })
    }
}
