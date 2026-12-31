//! Wire tags for independent GPU rule calls. Inputs and outputs are little-endian u32 words.
use crate::batch::Mode;

/// Header is operation and actual payload length.
pub const WORDS: usize = 256;
/// No input outside the declared payload can influence a decision.
pub const MAX_INPUT: usize = WORDS - 2;
/// Absolute offset of status, count and results after the completion proof.
pub const RESULT: usize = 16 + WORDS + 2;
/// Number of values before the trailing guard.
pub const MAX_OUTPUT: usize = 512 - 16 - RESULT - 2;

// Keep sparse public tags and their routes together, including late additions.
macro_rules! declare_rules {
    ($($(#[$doc:meta])* $kind:ident = $tag:literal => $mode:ident;)+) => {
        /// Versioned non-executable operation id.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u32)]
        pub enum Rule {
            $($(#[$doc])* $kind = $tag,)+
        }

        impl Rule {
            /// All supported operations in wire order, omitting reserved tags.
            pub const ALL: &'static [Self] = &[$(Self::$kind,)+];

            /// Validate a numeric tag from the wire.
            #[must_use]
            pub const fn decode(tag: u32) -> Option<Self> {
                match tag {
                    $($tag => Some(Self::$kind),)+
                    _ => None,
                }
            }

            /// One module can process different rules in the same batch.
            #[must_use]
            pub const fn mode(self) -> Mode {
                match self { $(Self::$kind => Mode::$mode,)+ }
            }
        }
    };
}

declare_rules! {
    /// Civil lookup, reverse lookup, birthdays, attained age and contract deadlines.
    Calendar = 1 => History;
    /// Addressed uniform and weighted Philox selection with a full receipt.
    Draw = 2 => History;
    /// Full Philox4x32-10 counter block.
    Counter = 3 => History;
    /// Allocate identities and enforce the household birth ordinal.
    Registry = 4 => History;
    /// Resolve revisions, cancellations, causal waves and reservations of event slots.
    Agenda = 5 => History;
    /// Integrate signed passive counters, preserve remainders and find threshold wakes.
    Advance = 6 => History;
    /// Deduplicate and order addressed receipts with idempotent replay.
    LedgerOfDraws = 7 => History;
    /// Compare revision sequences and derive a branch cut and draw key.
    Branch = 8 => History;
    /// Weighted finite reconstruction under observed evidence and a search budget.
    Reconstruct = 9 => History;
    /// Join three holder windows in both associative orders.
    Join = 10 => History;
    /// Compute the two directions of an exact 30-day care and work bridge.
    Bridge = 11 => History;
    /// Close conditional counts without leaving the permitted support.
    Reflection = 12 => History;
    /// Preserve birth certainty while advancing life stages and civil birthday events.
    Lifespan = 13 => History;
    /// Advance a bounded event clock, resolving simultaneous exclusive requests.
    Timeline = 14 => History;
    /// Generate immutable geography or find a minimum-time directed itinerary.
    Geography = 15 => History;
    /// Advance private body and emotional tracks using only received impressions.
    Resident = 16 => History;
    /// Select a meal goal from private evidence and revise it at a locked door.
    Planning = 17 => History;
    /// Close one granted work shift, produce food and transfer its wage atomically.
    Production = 18 => History;
    /// Resolve a contested turn and separate each witness's hearing and routine.
    Encounter = 19 => History;
    /// Project direct facts and received news under field-specific visibility rights.
    Project = 20 => Archive;
    /// Publish checked immutable revisions with request idempotency.
    Publish = 21 => Archive;
    /// Seal a contiguous log and compare the visible prefix with an existing checkpoint.
    Record = 22 => Archive;
    /// Legacy FNV-1a on canonical UTF-8 bytes, including chunked continuation.
    Digest = 23 => Archive;
    /// Sell a granted portion, settle a food debt or consume a purchased portion.
    Trade = 24 => History;
    /// Close a second of shocks, contractual transfers and competing atomic intentions.
    Settle = 30 => Settlement;
    /// Apply double-entry postings, reservations, loans and payments to a dated book.
    Ledger = 31 => Settlement;
    /// Quote, seal, sign, fund, service and amend an installment contract.
    Credit = 32 => Credit;
    /// Validate places and households, move residences and project access at an instant.
    Foundation = 40 => Home;
    /// Apply title, use, possession, occupancy and notice transitions.
    Housing = 41 => Home;
    /// Validate stays and moves and derive presence, meeting windows and private copies.
    Visits = 42 => Home;
    /// Select contacts by presence, personal knowledge, attention and tasks.
    Contacts = 43 => Daily;
    /// Compare known daily options and close time, attendance, expenses and wages.
    Routine = 44 => Daily;
    /// Arbitrate neighboring exclusive intervals and carry genuine waiting time.
    Queue = 45 => Daily;
    /// Admit and advance activities with conserved stock, counters, care, alarms and charges.
    Activity = 50 => Vital;
    /// Accumulate exposure, resolve one exit, close commitments and route confirmed news.
    Mortality = 51 => Cohort;
    /// Compute an exact fixed-point exposure threshold from a 24-bit quantile.
    Threshold = 52 => Cohort;
    /// Reconcile residents, presence, transit and visitors including time at risk.
    Census = 53 => Cohort;
    /// Return a contiguous page of 24-bit exposure quantiles in integral annual units.
    Thresholds = 54 => Cohort;
    /// Check parent and role histories and project a resident's family and inherited variation.
    Kinship = 55 => Family;
    /// Resolve concurrent pregnancy, moves, losses, registrations and care demand.
    Births = 56 => Family;
    /// Recall personal impressions at a cut, with the loss of names and details.
    Episodes = 60 => Mind;
    /// Apply corrections and review independent testimony on a private proposition.
    Claims = 61 => Mind;
    /// Rank versions by independent sources and decide whether a belief is supported.
    Evidence = 62 => Mind;
    /// Recover individual tracks through activity intervals and react to perceived signals.
    Emotions = 63 => Disposition;
    /// Age a private fairness deficit and preserve the seconds remaining in the civil day.
    Justice = 64 => Disposition;
    /// Replay one trait from supported lessons, habits, role models or experience.
    Formation = 65 => Disposition;
    /// Apply private evidence to price, utility, attachments and other dimensions.
    Values = 66 => Appraisal;
    /// Group independent benefits and charge costs and broken commitments once.
    Benefits = 67 => Appraisal;
    /// Assess residence, tenure and possession goals against the audited next day.
    Material = 68 => Appraisal;
    /// Confirm actual practice, novelty, leisure preferences, payments and learning.
    Leisure = 69 => Daily;
    /// Schedule, charge and complete private reflection against changing evidence and attention.
    Reflect = 70 => Disposition;
    /// Trace reported beliefs against private evidence and a shared expansion budget.
    Infer = 71 => Reason;
    /// Forecast alternative outcomes, conserve probability and mark later surprises.
    Outlook = 72 => Reason;
    /// Replay one personal calendar and price every option including waiting.
    Goals = 73 => Goal;
    /// Estimate perceived risk and draw among distinct eligible effects.
    Risk = 74 => Risk;
    /// Weigh canonical effects and transfer paralysis to waiting.
    Weigh = 75 => Risk;
    /// Compute the overflow scale safe for a single bounded draw.
    Fallback = 76 => Risk;
    /// Reconstruct warnings, grounded remorse and repair by receipt.
    Conscience = 77 => Moral;
    /// Compare keeping and breaking a commitment, then draw once.
    Conduct = 78 => Risk;
    /// Link known, affordable methods to current tasks and their deadlines.
    Routes = 79 => Plan;
    /// Compare permitted projections to the strongest local alternative.
    Rank = 80 => Plan;
    /// Book a route, verify each revision and settle or release exact holds.
    Execute = 81 => Plan;
    /// Replay private skills and admissible attempts with physical resource costs.
    Skills = 82 => Skill;
    /// Bind only demonstrated methods to the learner's plan.
    Learned = 83 => Skill;
    /// Project lots, losses, repairs, tool shares and housing rights at a cut.
    Inventory = 84 => Inventory;
    /// Reserve stock, interrupt or resume work, and reconcile output, by-products and wear.
    Produce = 85 => Factory;
    /// Validate contracts and reduce booked shifts to feasible working intervals.
    Service = 86 => Payroll;
    /// Pay completed minutes exactly once and retain paired wage arrears.
    Payroll = 87 => Payroll;
    /// Transform the service windows of accepted contracts before posting wages.
    Contracted = 88 => Factory;
    /// Admit local traders, draw tied priorities, release holds and settle both legs.
    Auction = 89 => Market;
    /// Project the realized public price only to informed local observers.
    Quote = 90 => Market;
    /// Prove wages and goods separately and reconcile credit, principal and charges.
    Income = 91 => Finance;
    /// Deduct shelter and principal in order while retaining cash reservations.
    Dues = 92 => Finance;
    /// Rank every feasible subset and publish personal shares or the settled household basket.
    Basket = 93 => Budget;
    /// Record the archive facts, recipients and their individual interpretations.
    Exchange = 94 => Exchange;
    /// Read only what a listener has received at the cut.
    Interpret = 95 => Exchange;
    /// Prove that a binding loan line matches a spoken proposal.
    Disburse = 96 => Exchange;
    /// Reconcile disputed evidence and promises with the personal record.
    Relationship = 97 => Relation;
    /// Require matching time and mutual consent for direct discussion.
    Consent = 98 => Relation;
    /// Allow a private hypothesis trial without teaching the discovery.
    Research = 99 => Milling;
    /// Spend learning materials, choose a qualified method and mill available grain.
    Milling = 100 => Milling;
    /// Replay memberships, warnings, experience, consent and observed conduct.
    Customs = 101 => Customs;
    /// Project only the behavior that a named witness could observe.
    Witnessed = 102 => Customs;
    /// Replay learning, corrections, planning and settlement in a single trajectory.
    Journey = 103 => Journey;
    /// Compare two histories and locate their first private and public differences.
    Contrast = 104 => Journey;
    /// Seed or resume the eight independent sfc32 streams and return every draw.
    Streams = 105 => Entropy;
    /// Resolve the day phase, light and vision for a scene tick.
    Clock = 106 => Entropy;
    /// Normalize UTF-16 code units and compute the two legacy FNV fingerprints.
    Text = 107 => Entropy;
    /// Evaluate checked fixed-point products and rates using signed truncation.
    Interpolation = 108 => Entropy;
    /// Check a grid template and encode its terrain, exits and roof.
    Grid = 109 => Space;
    /// Trace the open segment and compute visibility, hearing range and earshot.
    Sight = 110 => Space;
    /// Order listeners and find the nearest site for a private whisper.
    Audience = 111 => Space;
    /// Find a cheapest path, approach, retreat or exit with the original tie breaks.
    Navigate = 112 => Space;
    /// Advance all goals in ID order, including claims on just-vacated cells.
    Movement = 113 => Space;
    /// Evolve a cast in place across one or more five-second ticks, retaining the draw log.
    Pulse = 114 => Pulse;
    /// Track actor responses over slices, crystallize traits and rebuild their baselines.
    Personality = 115 => Pulse;
    /// Validate the family graph and locked drafts, generate actors and open the scene.
    Cast = 116 => Cast;
    /// Compute opportunities, private urges, departure scores and the exact next turn.
    Floor = 117 => Floor;
    /// Apply a control request and select the next route before resolving its act.
    Enter = 118 => Floor;
    /// Check the ordered target list and return the first act diagnostic.
    Legality = 119 => Voice;
    /// Compute individual readings, new and answered obligations and expiry.
    Hearing = 120 => Voice;
    /// Preserve previously drawn responses and score requests in fact order.
    Reply = 121 => Response;
    /// Determine the lie, listeners, belief outcomes and evidence of discovery.
    Deception = 122 => Response;
    /// Resolve private readings and aggregate ordered consequences on the cast.
    Reaction = 123 => Impact;
    /// Reduce concurrent deltas, clamp bonds and commit per-character changes.
    Changes = 124 => Impact;
    /// Record an act with private copies, shared promises and newly revealed history.
    Remember = 125 => Chronicle;
    /// Merge indirect reports by origin, version and independent evidence.
    Versions = 126 => Chronicle;
    /// Age a complete campaign and retain the causal closure of its memories.
    Interlude = 127 => Interval;
    /// Open a new scene for a subset of the continuing cast.
    Resume = 128 => Reunion;
    /// Enumerate listeners and salient topics for each possible target.
    Insight = 129 => Insight;
    /// Expand the targets, tones, requests and legal lie variants in a shortlist.
    Candidates = 130 => Menu;
    /// Evaluate each of the fourteen terms and retain its causal references.
    Utility = 131 => Utility;
    /// Rank distinct labels, adjust weights and draw one action.
    Verdict = 132 => Verdict;
    /// Set a walker's goal, attention and learned tendencies.
    Heading = 133 => Direction;
    /// Move walkers, spend a social tick, expire debts and remove departures.
    Tick = 134 => March;
    /// Emit a turn decision with its stream checkpoint and private trace.
    Begin = 135 => Floor;
    /// Run an atomic scene script on the device.
    Play = 136 => Play;
    /// Retain only one character's own turns, choices and perceived accounts.
    Witness = 137 => Play;
    /// Generate the full opening state and generation draws.
    Create = 138 => Cast;
    /// Open the cast and execute the whole script without a host cut.
    Prologue = 139 => Play;
    /// Record canonical state markers, draws and events from creation or a prior cut.
    Journal = 140 => Play;
    /// Project meeting attention, cast, overflow, presence and access from checked visits.
    Gather = 141 => Home;
    /// Order and apply external events up to the first urgent interruption.
    Window = 142 => Floor;
    /// Publish a meeting's facts and private copies at their absolute times.
    Minutes = 143 => Floor;
    /// Interleave a village encounter, its audience and external events.
    Confer = 144 => Play;
    /// Unify both scene groups and close a campaign without a host merge.
    Adjourn = 145 => Interval;
    /// Open a continuing cast and publish the framed scene with its opening draws.
    Recast = 146 => Reunion;
    /// Continue a campaign into a new scene with an independent journal.
    Series = 147 => Play;
    /// Run the historical two-household month, committing at one or two cuts.
    Month = 148 => Month;
}

/// Reason for a refused rule. On refusal the row has zero published data words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Refusal {
    /// Malformed input, inconsistent field or out-of-domain code.
    Invalid = 1,
    /// Unsupported range or integer overflow.
    Range = 2,
    /// Required record or participant is absent.
    Missing = 3,
    /// Incompatible or stale records.
    Conflict = 4,
    /// Reused identity, action or receipt.
    Duplicate = 5,
    /// Permission, consent or evidence is missing.
    Denied = 6,
    /// Bound exhausted before a complete result.
    Budget = 7,
    /// Insufficient available resources.
    Funds = 8,
    /// Forbidden cycle in a causal chain.
    Cycle = 9,
    /// Invalid chronological order or expiry.
    Time = 10,
    /// Several candidate values and no disambiguating version.
    Ambiguous = 11,
    /// Operation not in the selected module.
    Unknown = 12,
    /// Rejection limit reached.
    Rejected = 13,
    /// A physical or logical capacity is exhausted.
    Capacity = 14,
}
impl Refusal {
    /// Validate a numeric tag from the wire.
    #[must_use]
    pub const fn decode(tag: u32) -> Option<Self> {
        match tag {
            1 => Some(Self::Invalid),
            2 => Some(Self::Range),
            3 => Some(Self::Missing),
            4 => Some(Self::Conflict),
            5 => Some(Self::Duplicate),
            6 => Some(Self::Denied),
            7 => Some(Self::Budget),
            8 => Some(Self::Funds),
            9 => Some(Self::Cycle),
            10 => Some(Self::Time),
            11 => Some(Self::Ambiguous),
            12 => Some(Self::Unknown),
            13 => Some(Self::Rejected),
            14 => Some(Self::Capacity),
            _ => None,
        }
    }
}
