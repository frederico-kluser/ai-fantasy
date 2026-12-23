//! Fixed little-endian word layout for version one of the native simulation protocol.

/// Maximum number of bytes in a single guarded device allocation.
pub const LIMIT: usize = 16 * 1024 * 1024;
/// Number of words in each leading and trailing guard.
pub const FENCE: usize = 16;
/// Done marker written after the last barrier of a complete record.
pub const DONE: u32 = 0x4843_0101;
/// Repeating guard byte on both sides of each record.
pub const CANARY: u8 = 0xd3;

// Each wire assignment is also the only source of the module and symbol names.
macro_rules! declare_modes {
    ($($(#[$doc:meta])* $kind:ident = $tag:literal => $entry:literal, $image:literal;)+) => {
        /// Selects the fixed layout and compiled kernel. No user-supplied program.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u32)]
        pub enum Mode {
            $($(#[$doc])* $kind = $tag,)+
        }

        impl Mode {
            /// All supported layouts in wire order.
            pub const ALL: &'static [Self] = &[$(Self::$kind,)+];

            /// Decode the protocol tag.
            #[must_use]
            pub const fn from_tag(tag: u32) -> Option<Self> {
                match tag {
                    $($tag => Some(Self::$kind),)+
                    _ => None,
                }
            }

            /// Kernel name in the pinned module.
            #[must_use]
            pub const fn entry(self) -> &'static core::ffi::CStr {
                match self { $(Self::$kind => $entry,)+ }
            }

            /// Reviewed subdirectory. The primary image uses the empty label.
            #[must_use]
            pub const fn image(self) -> &'static str {
                match self { $(Self::$kind => $image,)+ }
            }
        }
    };
}

declare_modes! {
    /// One village year per cooperative block.
    Village = 1 => c"hc_village_v1", "";
    /// An immutable prior world followed by the same plan with a later day.
    Advance = 2 => c"hc_advance_v1", "";
    /// Time, identity, agenda, passive counters and reconstruction.
    History = 3 => c"hc_history_v1", "history";
    /// Facts, news, revision chains, checkpoint integrity and publication.
    Archive = 4 => c"hc_archive_v1", "archive";
    /// Transaction arbitration and double-entry books.
    Settlement = 5 => c"hc_settlement_v1", "settlement";
    /// Credit offers, consent, guarantees and bilateral loan servicing.
    Credit = 6 => c"hc_credit_v1", "credit";
    /// Foundations, housing rights, travel, presence and meeting attendance.
    Home = 7 => c"hc_home_v1", "home";
    /// Contacts, competing commitments, personal time, pay and exclusive queues.
    Daily = 8 => c"hc_daily_v1", "daily";
    /// Personal needs, exact interruptions, health projections and care admission.
    Vital = 9 => c"hc_vital_v1", "vital";
    /// Exposure, terminal events, estate handoff and population flows.
    Cohort = 10 => c"hc_cohort_v1", "cohort";
    /// Family roles, inherited sensitivities, births and dependent care.
    Family = 11 => c"hc_family_v1", "family";
    /// Private memory, attributed reports and belief revision.
    Mind = 12 => c"hc_mind_v1", "mind";
    /// Emotional recovery, overload, experience-dependent traits and private reflection.
    Disposition = 13 => c"hc_disposition_v1", "disposition";
    /// Personal values, benefit attribution and attainable material goals.
    Appraisal = 14 => c"hc_appraisal_v1", "appraisal";
    /// Bounded attribution and projection of uncertain outcomes.
    Reason = 15 => c"hc_reason_v1", "reason";
    /// Goal lifecycle, opportunity costs and exclusive reservations.
    Goal = 16 => c"hc_goal_v1", "goal";
    /// Learned risk, effect equivalence and final conduct.
    Risk = 17 => c"hc_risk_v1", "risk";
    /// Private testimony, responsibility, remorse and redress.
    Moral = 18 => c"hc_moral_v1", "moral";
    /// Private methods, route planning and execution against a ledger.
    Plan = 19 => c"hc_plan_v1", "plan";
    /// Exposure, instruction, independent practice and retention.
    Skill = 20 => c"hc_skill_v1", "skill";
    /// Settle physical stock and custody as a single effective journal.
    Inventory = 21 => c"hc_inventory_v1", "inventory";
    /// Allocate contested inputs and settle workshop production.
    Factory = 22 => c"hc_factory_v1", "factory";
    /// Confirm service and close payroll against physical work receipts.
    Payroll = 23 => c"hc_payroll_v1", "payroll";
    /// Reserve and settle a uniform-price grain auction.
    Market = 24 => c"hc_market_v1", "market";
    /// Reconcile income and settle mandatory household outlays.
    Finance = 25 => c"hc_finance_v1", "finance";
    /// Compare the spending choices of a household in a cooperating block.
    Budget = 26 => c"hc_budget_v1", "budget";
    /// Bind words and signatures to the listeners and prove loans separately.
    Exchange = 27 => c"hc_exchange_v1", "exchange";
    /// Replay trust, consequences and reciprocal consent at a stable cut.
    Relation = 28 => c"hc_relation_v1", "relation";
    /// Link private learning, experimentation and physical milling in a single launch.
    Milling = 29 => c"hc_milling_v1", "milling";
    /// Learned customs and private sanctions anchored in direct evidence.
    Customs = 30 => c"hc_customs_v1", "customs";
    /// Paired histories from a shared childhood, apprenticeship and workshop.
    Journey = 31 => c"hc_journey_v1", "journey";
    /// Reproducible social scene streams, clock and fixed-point primitives.
    Entropy = 32 => c"hc_entropy_v1", "entropy";
    /// Parse terrain, trace sight and sound, search weighted paths and arbitrate movement.
    Space = 33 => c"hc_space_v1", "space";
    /// Apply bodily change, arousal, private signals and personality in a scene.
    Pulse = 34 => c"hc_pulse_v1", "pulse";
    /// Generate a full cast, past events and opening in one device invocation.
    Cast = 35 => c"hc_cast_v1", "cast";
    /// Select speakers, voluntary departures and forced exits in the current scene.
    Floor = 36 => c"hc_floor_v1", "floor";
    /// Check acts, attribute attention, interpret tone and settle obligations.
    Voice = 37 => c"hc_voice_v1", "voice";
    /// Resolve requests and inspect knowledge-dependent lie outcomes.
    Response = 38 => c"hc_response_v1", "response";
    /// Evaluate the different consequences of an act for participants and witnesses.
    Impact = 39 => c"hc_impact_v1", "impact";
    /// Record a witnessed act and preserve memory, reports and commitments.
    Chronicle = 40 => c"hc_chronicle_v1", "chronicle";
    /// Age private state and preserve the history of a continuing cast.
    Interval = 41 => c"hc_interval_v1", "interval";
    /// Reopen a campaign and place its participating cast.
    Reunion = 42 => c"hc_reunion_v1", "reunion";
    /// Inspect private opportunities, intentions and eligible topics.
    Insight = 43 => c"hc_insight_v1", "insight";
    /// Generate admissible choices in stable preference order.
    Menu = 44 => c"hc_menu_v1", "menu";
    /// Compute private action scores from memories, needs, perception and commitments.
    Utility = 45 => c"hc_utility_v1", "utility";
    /// Select a distinct social act from signed utilities and log its draw.
    Verdict = 46 => c"hc_verdict_v1", "verdict";
    /// Apply movement intentions, personal learning and attention to an act.
    Direction = 47 => c"hc_direction_v1", "direction";
    /// Advance one social tick and account for every departure.
    March = 48 => c"hc_march_v1", "march";
    /// Execute up to 64 decisions within a resident scene.
    Play = 49 => c"hc_play_v1", "play";
    /// Historical two-household calendar on a resident program queue.
    Month = 50 => c"hc_month_v1", "month";
}

impl Mode {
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
}
