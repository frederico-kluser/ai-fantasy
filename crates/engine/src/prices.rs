//! Private estimates for bilateral food sales. Allocate one [Prices] for each
//! known [Key]. Only the branch coordinator can supply observations, account
//! mandates and receipts. Never disclose a seller's floor or another buyer's bid.
//! The [Ledger] remains the sole owner of stock, reservations and settlement.
use crate::{
    Error, LocalGpu, Refusal,
    pickup::{Balance, Entry, Ledger, Offer, Receipt, Status},
    society::{Program, SocietyError},
};

#[cfg(test)]
mod tests;
mod wire;

type Result<T> = std::result::Result<T, SocietyError>;
const BAD: SocietyError = SocietyError::Reply;
const WORDS: usize = 27;
const COMMAND: usize = 19;
type Command = [u32; COMMAND];

/// One observer, a kind of product and a market site.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key {
    /// Account holder authorized to observe and bid.
    pub actor: u32,
    /// Positive product ID shared by successive food lots.
    pub product: u32,
    /// Positive site ID in the local map.
    pub market: u32,
}

/// Fixed learning profile for one series of observations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rules {
    /// Weight of the next confirmed sale, in basis points.
    pub learning: u32,
    /// Minimum half-width in hundredths of a coin, up to 1,400.
    pub minimum: u32,
}

/// Posted terms known at a market. The coordinator binds each lot to one product.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Listing {
    /// Product of this lot.
    pub product: u32,
    /// Posted whole-coin price, seller, stock, site and service window.
    pub offer: Offer,
}

/// Pricing rule for one pair, before reservation and settlement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Policy {
    /// Accept the posted price within the buyer's available mandate.
    Fixed = 0,
    /// Offer the lower midpoint between compatible private limits.
    Adaptive = 1,
}

/// Private instructions from both sides. Each side supplies its own inputs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order {
    /// The lot under consideration.
    pub listing: Listing,
    /// Current buyer balance, including existing holds.
    pub buyer: Balance,
    /// Maximum authorized expense in whole coins.
    pub limit: u32,
    /// Willingness to pay extra, in basis points.
    pub urgency: u32,
    /// Expected travel duration in seconds.
    pub travel: u32,
    /// Seller's unit cost in whole coins, from 1 through 14.
    pub cost: u32,
    /// Shared closing rule.
    pub policy: Policy,
}

/// One dated observation or attempt in a single private history.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Signal<'a> {
    /// Optional initial interval in hundredths of a coin.
    Origin {
        /// Lower bound, at least 100.
        low: u32,
        /// Upper bound, at most 1,400.
        high: u32,
    },
    /// A visit to read a posted price.
    Notice(Listing),
    /// Ask the device to compute limits and check for a crossing.
    Bid(Order),
    /// Submit an exact operation from the ledger at the settlement second.
    Payment {
        /// Confirmed cut of the same branch.
        ledger: &'a Ledger,
        /// ID of the attempted payment.
        receipt: u32,
    },
    /// End any current negotiation and age the belief.
    Wait,
}

/// Result of the last private transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    /// No information on which to base an offer.
    Unknown,
    /// Prior from the observer's origin.
    Origin,
    /// A posted price was observed.
    Advertised,
    /// Visit outside the service window.
    Closed,
    /// No stock or no crossing at the permitted price.
    NoDeal,
    /// Eligible to seek a permit and reserve a portion.
    Agreed,
    /// An applied payment established a sale.
    Realized,
    /// Confidence aged without a new observation.
    Waiting,
}

/// Last observed price, posted or paid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    /// World second of receipt.
    pub at: u32,
    /// Whole coins per portion.
    pub price: u32,
}

/// Persistent reference to the last confirmed sale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sale {
    /// Settlement time and realized unit price.
    pub observation: Observation,
    /// Payment operation within this lot.
    pub receipt: u32,
    /// Offer ID identifying the lot.
    pub lot: u32,
    /// Agreed revision of the offer.
    pub revision: u32,
}

/// Immutable device result with its private input journal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Prices {
    words: [u32; WORDS],
    decision: Decision,
    journal: Vec<Command>,
}

impl Prices {
    /// An empty, unknown belief. The device checks all inputs on first use.
    #[must_use]
    pub fn new(key: Key, rules: Rules) -> Self {
        let mut words = [0; WORDS];
        words[..5].copy_from_slice(&[
            key.actor,
            key.product,
            key.market,
            rules.learning,
            rules.minimum,
        ]);
        Self {
            words,
            decision: Decision::Unknown,
            journal: Vec::new(),
        }
    }

    /// Submit one signal at a strictly later second. A payment must immediately
    /// follow its agreement in this history. Ledger operations run independently.
    ///
    /// # Errors
    /// Returns framing or transport failures, device refusals and journal capacity.
    pub fn advance(&self, gpu: &LocalGpu, at: u32, event: Signal<'_>, block: u32) -> Result<Self> {
        self.clone().append(gpu, wire::encode(at, event)?, block)
    }

    fn append(mut self, gpu: &LocalGpu, command: Command, block: u32) -> Result<Self> {
        if self.journal.len() >= wire::LIMIT {
            return Err(SocietyError::Refused(Refusal::Capacity));
        }
        let mut request = self.words.to_vec();
        request.extend(command);
        let reply = gpu.resolve(Program::Prices, &request, block)?;
        self.accept(command, &reply)?;
        Ok(self)
    }

    /// Canonical HCE1 input journal. Protect branch identity and authenticity
    /// separately. The checksum detects accidental damage only.
    #[must_use]
    pub fn save(&self) -> Vec<u8> {
        wire::pack(self)
    }

    /// Rebuild every private transition on the GPU from the original signals.
    ///
    /// # Errors
    /// Returns errors for corrupt input, device refusals or transport failures.
    pub fn reopen(gpu: &LocalGpu, bytes: &[u8], block: u32) -> Result<Self> {
        let (mut state, journal) = wire::parse(bytes)?;
        for command in journal {
            state = state.append(gpu, command, block)?;
        }
        Ok(state)
    }

    /// Owner and market of this private record.
    #[must_use]
    pub fn key(&self) -> Key {
        Key {
            actor: self.words[0],
            product: self.words[1],
            market: self.words[2],
        }
    }

    /// Last closed world second.
    #[must_use]
    pub fn at(&self) -> u32 {
        self.words[5]
    }

    /// Expected unit price in hundredths of a coin, when known.
    #[must_use]
    pub fn estimate(&self) -> Option<u32> {
        (self.words[6] != 0).then_some(self.words[6])
    }

    /// Current half-width in hundredths of a coin.
    #[must_use]
    pub fn uncertainty(&self) -> u32 {
        self.words[7]
    }

    /// Weight of confidence, in basis points.
    #[must_use]
    pub fn confidence(&self) -> u32 {
        self.words[8]
    }

    /// Last perceived price. A failed visit preserves an earlier observation.
    #[must_use]
    pub fn observation(&self) -> Option<Observation> {
        (self.words[9] != 0).then_some(Observation {
            at: self.words[9],
            price: self.words[10],
        })
    }

    /// Last realized price with its payment reference.
    #[must_use]
    pub fn sale(&self) -> Option<Sale> {
        let w = &self.words;
        (w[11] != 0).then_some(Sale {
            observation: Observation {
                at: w[11],
                price: w[12],
            },
            receipt: w[13],
            lot: w[14],
            revision: w[15],
        })
    }

    /// Outcome emitted at this cut.
    #[must_use]
    pub fn decision(&self) -> Decision {
        self.decision
    }

    /// Buyer's whole-coin limit. Zero also represents no bid.
    #[must_use]
    pub fn bid(&self) -> u32 {
        self.words[17]
    }

    /// Seller's whole-coin floor. Zero when no pair was priced.
    #[must_use]
    pub fn ask(&self) -> u32 {
        self.words[18]
    }

    /// Matched terms to give the meal goal and [Ledger::open].
    /// Reservations, possession and consumption still require their own receipts.
    #[must_use]
    pub fn agreement(&self) -> Option<Offer> {
        let w = &self.words;
        (self.decision == Decision::Agreed).then_some(Offer {
            id: w[19],
            revision: w[20],
            place: w[21],
            price: w[22],
            opens: w[23],
            closes: w[24],
            stock: w[25],
            seller: w[26],
        })
    }
}
