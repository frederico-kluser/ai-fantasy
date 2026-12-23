//! Fixed little-endian word layout for version one of the native simulation protocol.

/// Maximum number of bytes in a single guarded device allocation.
pub const LIMIT: usize = 16 * 1024 * 1024;
/// Number of words in each leading and trailing guard.
pub const FENCE: usize = 16;
/// Done marker written after the last barrier of a complete record.
pub const DONE: u32 = 0x4843_0101;
/// Repeating guard byte on both sides of each record.
pub const CANARY: u8 = 0xd3;

/// Selects the fixed layout and compiled kernel. No user-supplied program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Mode {
    /// One village year per cooperative block.
    Village = 1,
    /// An immutable prior world followed by the same plan with a later day.
    Advance = 2,
    /// Time, identity, agenda, passive counters and reconstruction.
    History = 3,
    /// Facts, news, revision chains, checkpoint integrity and publication.
    Archive = 4,
    /// Transaction arbitration and double-entry books.
    Settlement = 5,
    /// Credit offers, consent, guarantees and bilateral loan servicing.
    Credit = 6,
    /// Foundations, housing rights, travel, presence and meeting attendance.
    Home = 7,
    /// Contacts, competing commitments, personal time, pay and exclusive queues.
    Daily = 8,
    /// Personal needs, exact interruptions, health projections and care admission.
    Vital = 9,
    /// Exposure, terminal events, estate handoff and population flows.
    Cohort = 10,
    /// Family roles, inherited sensitivities, births and dependent care.
    Family = 11,
    /// Private memory, attributed reports and belief revision.
    Mind = 12,
    /// Emotional recovery, overload, experience-dependent traits and private reflection.
    Disposition = 13,
    /// Personal values, benefit attribution and attainable material goals.
    Appraisal = 14,
    /// Bounded attribution and projection of uncertain outcomes.
    Reason = 15,
    /// Goal lifecycle, opportunity costs and exclusive reservations.
    Goal = 16,
    /// Learned risk, effect equivalence and final conduct.
    Risk = 17,
    /// Private testimony, responsibility, remorse and redress.
    Moral = 18,
    /// Private methods, route planning and execution against a ledger.
    Plan = 19,
    /// Exposure, instruction, independent practice and retention.
    Skill = 20,
    /// Settle physical stock and custody as a single effective journal.
    Inventory = 21,
    /// Allocate contested inputs and settle workshop production.
    Factory = 22,
    /// Confirm service and close payroll against physical work receipts.
    Payroll = 23,
    /// Reserve and settle a uniform-price grain auction.
    Market = 24,
    /// Reconcile income and settle mandatory household outlays.
    Finance = 25,
    /// Compare the spending choices of a household in a cooperating block.
    Budget = 26,
    /// Bind words and signatures to the listeners and prove loans separately.
    Exchange = 27,
    /// Replay trust, consequences and reciprocal consent at a stable cut.
    Relation = 28,
    /// Link private learning, experimentation and physical milling in a single launch.
    Milling = 29,
    /// Learned customs and private sanctions anchored in direct evidence.
    Customs = 30,
    /// Paired histories from a shared childhood, apprenticeship and workshop.
    Journey = 31,
    /// Reproducible social scene streams, clock and fixed-point primitives.
    Entropy = 32,
    /// Parse terrain, trace sight and sound, search weighted paths and arbitrate movement.
    Space = 33,
    /// Apply bodily change, arousal, private signals and personality in a scene.
    Pulse = 34,
    /// Generate a full cast, past events and opening in one device invocation.
    Cast = 35,
    /// Select speakers, voluntary departures and forced exits in the current scene.
    Floor = 36,
    /// Check acts, attribute attention, interpret tone and settle obligations.
    Voice = 37,
    /// Resolve requests and inspect knowledge-dependent lie outcomes.
    Response = 38,
    /// Evaluate the different consequences of an act for participants and witnesses.
    Impact = 39,
    /// Record a witnessed act and preserve memory, reports and commitments.
    Chronicle = 40,
    /// Age private state and preserve the history of a continuing cast.
    Interval = 41,
    /// Reopen a campaign and place its participating cast.
    Reunion = 42,
    /// Inspect private opportunities, intentions and eligible topics.
    Insight = 43,
    /// Generate admissible choices in stable preference order.
    Menu = 44,
    /// Compute private action scores from memories, needs, perception and commitments.
    Utility = 45,
    /// Select a distinct social act from signed utilities and log its draw.
    Verdict = 46,
    /// Apply movement intentions, personal learning and attention to an act.
    Direction = 47,
    /// Advance one social tick and account for every departure.
    March = 48,
    /// Execute up to 64 decisions within a resident scene.
    Play = 49,
    /// Historical two-household calendar on a resident program queue.
    Month = 50,
}

impl Mode {
    /// Decode the protocol tag.
    #[must_use]
    pub const fn from_tag(tag: u32) -> Option<Self> {
        match tag {
            1 => Some(Self::Village),
            2 => Some(Self::Advance),
            3 => Some(Self::History),
            4 => Some(Self::Archive),
            5 => Some(Self::Settlement),
            6 => Some(Self::Credit),
            7 => Some(Self::Home),
            8 => Some(Self::Daily),
            9 => Some(Self::Vital),
            10 => Some(Self::Cohort),
            11 => Some(Self::Family),
            12 => Some(Self::Mind),
            13 => Some(Self::Disposition),
            14 => Some(Self::Appraisal),
            15 => Some(Self::Reason),
            16 => Some(Self::Goal),
            17 => Some(Self::Risk),
            18 => Some(Self::Moral),
            19 => Some(Self::Plan),
            20 => Some(Self::Skill),
            21 => Some(Self::Inventory),
            22 => Some(Self::Factory),
            23 => Some(Self::Payroll),
            24 => Some(Self::Market),
            25 => Some(Self::Finance),
            26 => Some(Self::Budget),
            27 => Some(Self::Exchange),
            28 => Some(Self::Relation),
            29 => Some(Self::Milling),
            30 => Some(Self::Customs),
            31 => Some(Self::Journey),
            32 => Some(Self::Entropy),
            33 => Some(Self::Space),
            34 => Some(Self::Pulse),
            35 => Some(Self::Cast),
            36 => Some(Self::Floor),
            37 => Some(Self::Voice),
            38 => Some(Self::Response),
            39 => Some(Self::Impact),
            40 => Some(Self::Chronicle),
            41 => Some(Self::Interval),
            42 => Some(Self::Reunion),
            43 => Some(Self::Insight),
            44 => Some(Self::Menu),
            45 => Some(Self::Utility),
            46 => Some(Self::Verdict),
            47 => Some(Self::Direction),
            48 => Some(Self::March),
            49 => Some(Self::Play),
            50 => Some(Self::Month),
            _ => None,
        }
    }
    /// Number of read-only input words per record.
    #[must_use]
    pub const fn inputs(self) -> usize {
        match self {
            Self::Village => 24,
            Self::Advance => 65_536 + 24,
            Self::Milling => 1_024,
            Self::Customs => 1_024,
            Self::Journey => 1_024,
            Self::Space => 1_024,
            Self::Pulse => 4_096,
            Self::Cast => 4_096,
            Self::Floor => 32_768,
            Self::Voice => 32_768,
            Self::Response => 32_768,
            Self::Impact => 32_768,
            Self::Chronicle => 32_768,
            Self::Interval => 32_768,
            Self::Reunion => 32_768,
            Self::Insight => 32_768,
            Self::Menu => 32_768,
            Self::Utility => 32_768,
            Self::Verdict => 32_768,
            Self::Direction => 32_768,
            Self::March => 32_768,
            Self::Play | Self::Month => 65_536,
            _ => 256,
        }
    }
    /// Total number of words per record, including guards, input and status.
    #[must_use]
    pub const fn stride(self) -> usize {
        match self {
            Self::Village => 65_536,
            Self::Advance => 131_072,
            Self::Budget => 32_768,
            Self::Milling => 2_048,
            Self::Customs => 2_048,
            Self::Journey => 2_048,
            Self::Space => 16_384,
            Self::Pulse => 65_536,
            Self::Cast => 32_768,
            Self::Floor => 131_072,
            Self::Voice => 131_072,
            Self::Response => 131_072,
            Self::Impact => 131_072,
            Self::Chronicle => 131_072,
            Self::Interval => 131_072,
            Self::Reunion => 131_072,
            Self::Insight => 131_072,
            Self::Menu => 131_072,
            Self::Utility => 131_072,
            Self::Verdict => 131_072,
            Self::Direction => 131_072,
            Self::March => 131_072,
            Self::Play | Self::Month => 524_288,
            _ => 512,
        }
    }
    /// Index of the completion word. The second word identifies the physical owner.
    #[must_use]
    pub const fn header(self) -> usize {
        FENCE + self.inputs()
    }
    /// Absolute status word of a rule, after its two-word ownership receipt.
    #[must_use]
    pub const fn status(self) -> usize {
        self.header() + 2
    }
    /// Start of the private workspace. Any scratch lies before the trailing guard.
    #[must_use]
    pub const fn workspace(self) -> usize {
        match self {
            Self::Budget => 512,
            Self::Space => 4096,
            Self::Pulse => 57_344,
            Self::Cast => 24_576,
            Self::Floor => 65_536,
            Self::Voice => 65_536,
            Self::Response => 65_536,
            Self::Impact => 65_536,
            Self::Chronicle => 65_536,
            Self::Interval => 65_536,
            Self::Reunion => 65_536,
            Self::Insight => 65_536,
            Self::Menu => 65_536,
            Self::Utility => 65_536,
            Self::Verdict => 65_536,
            Self::Direction => 65_536,
            Self::March => 65_536,
            Self::Play | Self::Month => 196_608,
            _ => self.stride() - FENCE,
        }
    }
    /// Domain capacity in result words. No scratch area, status or guard is included.
    #[must_use]
    pub const fn values(self) -> usize {
        match self {
            Self::Village | Self::Advance => 0,
            Self::Budget => crate::rule::MAX_OUTPUT,
            _ => self.workspace() - self.status() - 2,
        }
    }
    /// Kernel name in the pinned module.
    #[must_use]
    pub const fn entry(self) -> &'static core::ffi::CStr {
        match self {
            Self::Village => c"hc_village_v1",
            Self::Advance => c"hc_advance_v1",
            Self::History => c"hc_history_v1",
            Self::Archive => c"hc_archive_v1",
            Self::Settlement => c"hc_settlement_v1",
            Self::Credit => c"hc_credit_v1",
            Self::Home => c"hc_home_v1",
            Self::Daily => c"hc_daily_v1",
            Self::Vital => c"hc_vital_v1",
            Self::Cohort => c"hc_cohort_v1",
            Self::Family => c"hc_family_v1",
            Self::Mind => c"hc_mind_v1",
            Self::Disposition => c"hc_disposition_v1",
            Self::Appraisal => c"hc_appraisal_v1",
            Self::Reason => c"hc_reason_v1",
            Self::Goal => c"hc_goal_v1",
            Self::Risk => c"hc_risk_v1",
            Self::Moral => c"hc_moral_v1",
            Self::Plan => c"hc_plan_v1",
            Self::Skill => c"hc_skill_v1",
            Self::Inventory => c"hc_inventory_v1",
            Self::Factory => c"hc_factory_v1",
            Self::Payroll => c"hc_payroll_v1",
            Self::Market => c"hc_market_v1",
            Self::Finance => c"hc_finance_v1",
            Self::Budget => c"hc_budget_v1",
            Self::Exchange => c"hc_exchange_v1",
            Self::Relation => c"hc_relation_v1",
            Self::Milling => c"hc_milling_v1",
            Self::Customs => c"hc_customs_v1",
            Self::Journey => c"hc_journey_v1",
            Self::Entropy => c"hc_entropy_v1",
            Self::Space => c"hc_space_v1",
            Self::Pulse => c"hc_pulse_v1",
            Self::Cast => c"hc_cast_v1",
            Self::Floor => c"hc_floor_v1",
            Self::Voice => c"hc_voice_v1",
            Self::Response => c"hc_response_v1",
            Self::Impact => c"hc_impact_v1",
            Self::Chronicle => c"hc_chronicle_v1",
            Self::Interval => c"hc_interval_v1",
            Self::Reunion => c"hc_reunion_v1",
            Self::Insight => c"hc_insight_v1",
            Self::Menu => c"hc_menu_v1",
            Self::Utility => c"hc_utility_v1",
            Self::Verdict => c"hc_verdict_v1",
            Self::Direction => c"hc_direction_v1",
            Self::March => c"hc_march_v1",
            Self::Play => c"hc_play_v1",
            Self::Month => c"hc_month_v1",
        }
    }
    /// Maximum records under both the transfer budget and the dispatch deadline.
    #[must_use]
    pub const fn limit(self) -> u32 {
        // The combined training and manufacturing pass is time-bound on SM 8.9.
        match self {
            Self::Milling => 512,
            _ => (LIMIT / (4 * self.stride())) as u32,
        }
    }
    /// Whether the kernel needs one block per instance instead of one thread.
    #[must_use]
    pub const fn cooperative(self) -> bool {
        matches!(
            self,
            Self::Village
                | Self::Advance
                | Self::Budget
                | Self::Space
                | Self::Pulse
                | Self::Cast
                | Self::Floor
                | Self::Voice
                | Self::Response
                | Self::Impact
                | Self::Chronicle
                | Self::Interval
                | Self::Reunion
                | Self::Insight
                | Self::Menu
                | Self::Utility
                | Self::Verdict
                | Self::Direction
                | Self::March
                | Self::Play
                | Self::Month
        )
    }
    /// Reviewed subdirectory inside a release. The empty label is the primary image.
    #[must_use]
    pub const fn image(self) -> &'static str {
        match self {
            Self::Village | Self::Advance => "",
            Self::History => "history",
            Self::Archive => "archive",
            Self::Settlement => "settlement",
            Self::Credit => "credit",
            Self::Home => "home",
            Self::Daily => "daily",
            Self::Vital => "vital",
            Self::Cohort => "cohort",
            Self::Family => "family",
            Self::Mind => "mind",
            Self::Disposition => "disposition",
            Self::Appraisal => "appraisal",
            Self::Reason => "reason",
            Self::Goal => "goal",
            Self::Risk => "risk",
            Self::Moral => "moral",
            Self::Plan => "plan",
            Self::Skill => "skill",
            Self::Inventory => "inventory",
            Self::Factory => "factory",
            Self::Payroll => "payroll",
            Self::Market => "market",
            Self::Finance => "finance",
            Self::Budget => "budget",
            Self::Exchange => "exchange",
            Self::Relation => "relation",
            Self::Milling => "milling",
            Self::Customs => "customs",
            Self::Journey => "journey",
            Self::Entropy => "entropy",
            Self::Space => "space",
            Self::Pulse => "pulse",
            Self::Cast => "cast",
            Self::Floor => "floor",
            Self::Voice => "voice",
            Self::Response => "response",
            Self::Impact => "impact",
            Self::Chronicle => "chronicle",
            Self::Interval => "interval",
            Self::Reunion => "reunion",
            Self::Insight => "insight",
            Self::Menu => "menu",
            Self::Utility => "utility",
            Self::Verdict => "verdict",
            Self::Direction => "direction",
            Self::March => "march",
            Self::Play => "play",
            Self::Month => "month",
        }
    }
}
