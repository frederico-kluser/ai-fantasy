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

/// Versioned non-executable operation id.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Rule {
    /// Civil lookup, reverse lookup, birthdays, attained age and contract deadlines.
    Calendar = 1,
    /// Addressed uniform and weighted Philox selection with a full receipt.
    Draw = 2,
    /// Full Philox4x32-10 counter block.
    Counter = 3,
    /// Allocate identities and enforce the household birth ordinal.
    Registry = 4,
    /// Resolve revisions, cancellations, causal waves and reservations of event slots.
    Agenda = 5,
    /// Integrate signed passive counters, preserve remainders and find threshold wakes.
    Advance = 6,
    /// Deduplicate and order addressed receipts with idempotent replay.
    LedgerOfDraws = 7,
    /// Compare revision sequences and derive a branch cut and draw key.
    Branch = 8,
    /// Weighted finite reconstruction under observed evidence and a search budget.
    Reconstruct = 9,
    /// Join three holder windows in both associative orders.
    Join = 10,
    /// Compute the two directions of an exact 30-day care and work bridge.
    Bridge = 11,
    /// Close conditional counts without leaving the permitted support.
    Reflection = 12,
    /// Preserve birth certainty while advancing life stages and civil birthday events.
    Lifespan = 13,
    /// Project direct facts and received news under field-specific visibility rights.
    Project = 20,
    /// Publish checked immutable revisions with request idempotency.
    Publish = 21,
    /// Seal a contiguous log and compare the visible prefix with an existing checkpoint.
    Record = 22,
    /// Legacy FNV-1a on canonical UTF-8 bytes, including chunked continuation.
    Digest = 23,
    /// Close a second of shocks, contractual transfers and competing atomic intentions.
    Settle = 30,
    /// Apply double-entry postings, reservations, loans and payments to a dated book.
    Ledger = 31,
    /// Quote, seal, sign, fund, service and amend an installment contract.
    Credit = 32,
    /// Validate places and households, move residences and project access at an instant.
    Foundation = 40,
    /// Apply title, use, possession, occupancy and notice transitions.
    Housing = 41,
    /// Validate stays and moves and derive presence, meeting windows and private copies.
    Visits = 42,
    /// Project meeting attention, cast, overflow, presence and access from checked visits.
    Gather = 141,
    /// Select contacts by presence, personal knowledge, attention and tasks.
    Contacts = 43,
    /// Compare known daily options and close time, attendance, expenses and wages.
    Routine = 44,
    /// Arbitrate neighboring exclusive intervals and carry genuine waiting time.
    Queue = 45,
    /// Confirm actual practice, novelty, leisure preferences, payments and learning.
    Leisure = 69,
    /// Admit and advance activities with conserved stock, counters, care, alarms and charges.
    Activity = 50,
    /// Accumulate exposure, resolve one exit, close commitments and route confirmed news.
    Mortality = 51,
    /// Compute an exact fixed-point exposure threshold from a 24-bit quantile.
    Threshold = 52,
    /// Reconcile residents, presence, transit and visitors including time at risk.
    Census = 53,
    /// Return a contiguous page of 24-bit exposure quantiles in integral annual units.
    Thresholds = 54,
    /// Check parent and role histories and project a resident's family and inherited variation.
    Kinship = 55,
    /// Resolve concurrent pregnancy, moves, losses, registrations and care demand.
    Births = 56,
    /// Recall personal impressions at a cut, with the loss of names and details.
    Episodes = 60,
    /// Apply corrections and review independent testimony on a private proposition.
    Claims = 61,
    /// Rank versions by independent sources and decide whether a belief is supported.
    Evidence = 62,
    /// Recover individual tracks through activity intervals and react to perceived signals.
    Emotions = 63,
    /// Age a private fairness deficit and preserve the seconds remaining in the civil day.
    Justice = 64,
    /// Replay one trait from supported lessons, habits, role models or experience.
    Formation = 65,
    /// Schedule, charge and complete private reflection against changing evidence and attention.
    Reflect = 70,
    /// Apply private evidence to price, utility, attachments and other dimensions.
    Values = 66,
    /// Group independent benefits and charge costs and broken commitments once.
    Benefits = 67,
    /// Assess residence, tenure and possession goals against the audited next day.
    Material = 68,
    /// Trace reported beliefs against private evidence and a shared expansion budget.
    Infer = 71,
    /// Forecast alternative outcomes, conserve probability and mark later surprises.
    Outlook = 72,
    /// Replay one personal calendar and price every option including waiting.
    Goals = 73,
    /// Estimate perceived risk and draw among distinct eligible effects.
    Risk = 74,
    /// Weigh canonical effects and transfer paralysis to waiting.
    Weigh = 75,
    /// Compute the overflow scale safe for a single bounded draw.
    Fallback = 76,
    /// Compare keeping and breaking a commitment, then draw once.
    Conduct = 78,
    /// Reconstruct warnings, grounded remorse and repair by receipt.
    Conscience = 77,
    /// Link known, affordable methods to current tasks and their deadlines.
    Routes = 79,
    /// Compare permitted projections to the strongest local alternative.
    Rank = 80,
    /// Book a route, verify each revision and settle or release exact holds.
    Execute = 81,
    /// Replay private skills and admissible attempts with physical resource costs.
    Skills = 82,
    /// Bind only demonstrated methods to the learner's plan.
    Learned = 83,
    /// Project lots, losses, repairs, tool shares and housing rights at a cut.
    Inventory = 84,
    /// Reserve stock, interrupt or resume work, and reconcile output, by-products and wear.
    Produce = 85,
    /// Transform the service windows of accepted contracts before posting wages.
    Contracted = 88,
    /// Validate contracts and reduce booked shifts to feasible working intervals.
    Service = 86,
    /// Pay completed minutes exactly once and retain paired wage arrears.
    Payroll = 87,
    /// Admit local traders, draw tied priorities, release holds and settle both legs.
    Auction = 89,
    /// Project the realized public price only to informed local observers.
    Quote = 90,
    /// Prove wages and goods separately and reconcile credit, principal and charges.
    Income = 91,
    /// Deduct shelter and principal in order while retaining cash reservations.
    Dues = 92,
    /// Rank every feasible subset and publish personal shares or the settled household basket.
    Basket = 93,
    /// Record the archive facts, recipients and their individual interpretations.
    Exchange = 94,
    /// Read only what a listener has received at the cut.
    Interpret = 95,
    /// Prove that a binding loan line matches a spoken proposal.
    Disburse = 96,
    /// Reconcile disputed evidence and promises with the personal record.
    Relationship = 97,
    /// Require matching time and mutual consent for direct discussion.
    Consent = 98,
    /// Allow a private hypothesis trial without teaching the discovery.
    Research = 99,
    /// Spend learning materials, choose a qualified method and mill available grain.
    Milling = 100,
    /// Replay memberships, warnings, experience, consent and observed conduct.
    Customs = 101,
    /// Project only the behavior that a named witness could observe.
    Witnessed = 102,
    /// Replay learning, corrections, planning and settlement in a single trajectory.
    Journey = 103,
    /// Compare two histories and locate their first private and public differences.
    Contrast = 104,
    /// Seed or resume the eight independent sfc32 streams and return every draw.
    Streams = 105,
    /// Resolve the day phase, light and vision for a scene tick.
    Clock = 106,
    /// Normalize UTF-16 code units and compute the two legacy FNV fingerprints.
    Text = 107,
    /// Evaluate checked fixed-point products and rates using signed truncation.
    Interpolation = 108,
    /// Check a grid template and encode its terrain, exits and roof.
    Grid = 109,
    /// Trace the open segment and compute visibility, hearing range and earshot.
    Sight = 110,
    /// Order listeners and find the nearest site for a private whisper.
    Audience = 111,
    /// Find a cheapest path, approach, retreat or exit with the original tie breaks.
    Navigate = 112,
    /// Advance all goals in ID order, including claims on just-vacated cells.
    Movement = 113,
    /// Evolve a cast in place across one or more five-second ticks, retaining the draw log.
    Pulse = 114,
    /// Track actor responses over slices, crystallize traits and rebuild their baselines.
    Personality = 115,
    /// Validate the family graph and locked drafts, generate actors and open the scene.
    Cast = 116,
    /// Generate the full opening state and generation draws.
    Create = 138,
    /// Compute opportunities, private urges, departure scores and the exact next turn.
    Floor = 117,
    /// Apply a control request and select the next route before resolving its act.
    Enter = 118,
    /// Emit a turn decision with its stream checkpoint and private trace.
    Begin = 135,
    /// Order and apply external events up to the first urgent interruption.
    Window = 142,
    /// Publish a meeting's facts and private copies at their absolute times.
    Minutes = 143,
    /// Check the ordered target list and return the first act diagnostic.
    Legality = 119,
    /// Compute individual readings, new and answered obligations and expiry.
    Hearing = 120,
    /// Preserve previously drawn responses and score requests in fact order.
    Reply = 121,
    /// Determine the lie, listeners, belief outcomes and evidence of discovery.
    Deception = 122,
    /// Resolve private readings and aggregate ordered consequences on the cast.
    Reaction = 123,
    /// Reduce concurrent deltas, clamp bonds and commit per-character changes.
    Changes = 124,
    /// Record an act with private copies, shared promises and newly revealed history.
    Remember = 125,
    /// Merge indirect reports by origin, version and independent evidence.
    Versions = 126,
    /// Age a complete campaign and retain the causal closure of its memories.
    Interlude = 127,
    /// Unify both scene groups and close a campaign without a host merge.
    Adjourn = 145,
    /// Open a new scene for a subset of the continuing cast.
    Resume = 128,
    /// Open a continuing cast and publish the framed scene with its opening draws.
    Recast = 146,
    /// Enumerate listeners and salient topics for each possible target.
    Insight = 129,
    /// Expand the targets, tones, requests and legal lie variants in a shortlist.
    Candidates = 130,
    /// Evaluate each of the fourteen terms and retain its causal references.
    Utility = 131,
    /// Rank distinct labels, adjust weights and draw one action.
    Verdict = 132,
    /// Set a walker's goal, attention and learned tendencies.
    Heading = 133,
    /// Move walkers, spend a social tick, expire debts and remove departures.
    Tick = 134,
    /// Run an atomic scene script on the device.
    Play = 136,
    /// Retain only one character's own turns, choices and perceived accounts.
    Witness = 137,
    /// Open the cast and execute the whole script without a host cut.
    Prologue = 139,
    /// Record canonical state markers, draws and events from creation or a prior cut.
    Journal = 140,
    /// Interleave a village encounter, its audience and external events.
    Confer = 144,
    /// Continue a campaign into a new scene with an independent journal.
    Series = 147,
    /// Run the historical two-household month, committing at one or two cuts.
    Month = 148,
}

impl Rule {
    /// Validate a numeric tag from the wire.
    #[must_use]
    pub const fn decode(tag: u32) -> Option<Self> {
        match tag {
            1 => Some(Self::Calendar),
            2 => Some(Self::Draw),
            3 => Some(Self::Counter),
            4 => Some(Self::Registry),
            5 => Some(Self::Agenda),
            6 => Some(Self::Advance),
            7 => Some(Self::LedgerOfDraws),
            8 => Some(Self::Branch),
            9 => Some(Self::Reconstruct),
            10 => Some(Self::Join),
            11 => Some(Self::Bridge),
            12 => Some(Self::Reflection),
            13 => Some(Self::Lifespan),
            20 => Some(Self::Project),
            21 => Some(Self::Publish),
            22 => Some(Self::Record),
            23 => Some(Self::Digest),
            30 => Some(Self::Settle),
            31 => Some(Self::Ledger),
            32 => Some(Self::Credit),
            40 => Some(Self::Foundation),
            41 => Some(Self::Housing),
            42 => Some(Self::Visits),
            141 => Some(Self::Gather),
            43 => Some(Self::Contacts),
            44 => Some(Self::Routine),
            45 => Some(Self::Queue),
            69 => Some(Self::Leisure),
            50 => Some(Self::Activity),
            51 => Some(Self::Mortality),
            52 => Some(Self::Threshold),
            53 => Some(Self::Census),
            54 => Some(Self::Thresholds),
            55 => Some(Self::Kinship),
            56 => Some(Self::Births),
            60 => Some(Self::Episodes),
            61 => Some(Self::Claims),
            62 => Some(Self::Evidence),
            63 => Some(Self::Emotions),
            64 => Some(Self::Justice),
            65 => Some(Self::Formation),
            70 => Some(Self::Reflect),
            66 => Some(Self::Values),
            67 => Some(Self::Benefits),
            68 => Some(Self::Material),
            71 => Some(Self::Infer),
            72 => Some(Self::Outlook),
            73 => Some(Self::Goals),
            74 => Some(Self::Risk),
            75 => Some(Self::Weigh),
            76 => Some(Self::Fallback),
            78 => Some(Self::Conduct),
            77 => Some(Self::Conscience),
            79 => Some(Self::Routes),
            80 => Some(Self::Rank),
            81 => Some(Self::Execute),
            82 => Some(Self::Skills),
            83 => Some(Self::Learned),
            84 => Some(Self::Inventory),
            85 => Some(Self::Produce),
            88 => Some(Self::Contracted),
            86 => Some(Self::Service),
            87 => Some(Self::Payroll),
            89 => Some(Self::Auction),
            90 => Some(Self::Quote),
            91 => Some(Self::Income),
            92 => Some(Self::Dues),
            93 => Some(Self::Basket),
            94 => Some(Self::Exchange),
            95 => Some(Self::Interpret),
            96 => Some(Self::Disburse),
            97 => Some(Self::Relationship),
            98 => Some(Self::Consent),
            99 => Some(Self::Research),
            100 => Some(Self::Milling),
            101 => Some(Self::Customs),
            102 => Some(Self::Witnessed),
            103 => Some(Self::Journey),
            104 => Some(Self::Contrast),
            105 => Some(Self::Streams),
            106 => Some(Self::Clock),
            107 => Some(Self::Text),
            108 => Some(Self::Interpolation),
            109 => Some(Self::Grid),
            110 => Some(Self::Sight),
            111 => Some(Self::Audience),
            112 => Some(Self::Navigate),
            113 => Some(Self::Movement),
            114 => Some(Self::Pulse),
            115 => Some(Self::Personality),
            116 => Some(Self::Cast),
            138 => Some(Self::Create),
            117 => Some(Self::Floor),
            118 => Some(Self::Enter),
            135 => Some(Self::Begin),
            142 => Some(Self::Window),
            143 => Some(Self::Minutes),
            119 => Some(Self::Legality),
            120 => Some(Self::Hearing),
            121 => Some(Self::Reply),
            122 => Some(Self::Deception),
            123 => Some(Self::Reaction),
            124 => Some(Self::Changes),
            125 => Some(Self::Remember),
            126 => Some(Self::Versions),
            127 => Some(Self::Interlude),
            145 => Some(Self::Adjourn),
            128 => Some(Self::Resume),
            146 => Some(Self::Recast),
            129 => Some(Self::Insight),
            130 => Some(Self::Candidates),
            131 => Some(Self::Utility),
            132 => Some(Self::Verdict),
            133 => Some(Self::Heading),
            134 => Some(Self::Tick),
            136 => Some(Self::Play),
            137 => Some(Self::Witness),
            139 => Some(Self::Prologue),
            140 => Some(Self::Journal),
            144 => Some(Self::Confer),
            147 => Some(Self::Series),
            148 => Some(Self::Month),
            _ => None,
        }
    }
    /// One module can process different rules in the same batch.
    #[must_use]
    pub const fn mode(self) -> Mode {
        match self {
            Self::Calendar
            | Self::Draw
            | Self::Counter
            | Self::Registry
            | Self::Agenda
            | Self::Advance
            | Self::LedgerOfDraws
            | Self::Branch
            | Self::Reconstruct
            | Self::Join
            | Self::Bridge
            | Self::Reflection
            | Self::Lifespan => Mode::History,
            Self::Project | Self::Publish | Self::Record | Self::Digest => Mode::Archive,
            Self::Settle | Self::Ledger => Mode::Settlement,
            Self::Credit => Mode::Credit,
            Self::Foundation | Self::Housing | Self::Visits | Self::Gather => Mode::Home,
            Self::Contacts | Self::Routine | Self::Queue | Self::Leisure => Mode::Daily,
            Self::Activity => Mode::Vital,
            Self::Mortality | Self::Threshold | Self::Census | Self::Thresholds => Mode::Cohort,
            Self::Kinship | Self::Births => Mode::Family,
            Self::Episodes | Self::Claims | Self::Evidence => Mode::Mind,
            Self::Emotions | Self::Justice | Self::Formation | Self::Reflect => Mode::Disposition,
            Self::Values | Self::Benefits | Self::Material => Mode::Appraisal,
            Self::Infer | Self::Outlook => Mode::Reason,
            Self::Goals => Mode::Goal,
            Self::Risk | Self::Weigh | Self::Fallback | Self::Conduct => Mode::Risk,
            Self::Conscience => Mode::Moral,
            Self::Routes | Self::Rank | Self::Execute => Mode::Plan,
            Self::Skills | Self::Learned => Mode::Skill,
            Self::Inventory => Mode::Inventory,
            Self::Produce | Self::Contracted => Mode::Factory,
            Self::Service | Self::Payroll => Mode::Payroll,
            Self::Auction | Self::Quote => Mode::Market,
            Self::Income | Self::Dues => Mode::Finance,
            Self::Basket => Mode::Budget,
            Self::Exchange | Self::Interpret | Self::Disburse => Mode::Exchange,
            Self::Relationship | Self::Consent => Mode::Relation,
            Self::Research | Self::Milling => Mode::Milling,
            Self::Customs | Self::Witnessed => Mode::Customs,
            Self::Journey | Self::Contrast => Mode::Journey,
            Self::Streams | Self::Clock | Self::Text | Self::Interpolation => Mode::Entropy,
            Self::Grid | Self::Sight | Self::Audience | Self::Navigate | Self::Movement => {
                Mode::Space
            }
            Self::Pulse | Self::Personality => Mode::Pulse,
            Self::Cast | Self::Create => Mode::Cast,
            Self::Floor | Self::Enter | Self::Begin | Self::Window | Self::Minutes => Mode::Floor,
            Self::Legality | Self::Hearing => Mode::Voice,
            Self::Reply | Self::Deception => Mode::Response,
            Self::Reaction | Self::Changes => Mode::Impact,
            Self::Remember | Self::Versions => Mode::Chronicle,
            Self::Interlude | Self::Adjourn => Mode::Interval,
            Self::Resume | Self::Recast => Mode::Reunion,
            Self::Insight => Mode::Insight,
            Self::Candidates => Mode::Menu,
            Self::Utility => Mode::Utility,
            Self::Verdict => Mode::Verdict,
            Self::Heading => Mode::Direction,
            Self::Tick => Mode::March,
            Self::Play
            | Self::Witness
            | Self::Prologue
            | Self::Journal
            | Self::Confer
            | Self::Series => Mode::Play,
            Self::Month => Mode::Month,
        }
    }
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
