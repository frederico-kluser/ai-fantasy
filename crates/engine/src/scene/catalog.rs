//! Stable catalog IDs from the accepted scene fixture version. These
//! describe the wire format. A kernel still decides whether a given
//! combination is legal or what a character does with it.

macro_rules! catalog {
    ($kind:ident, $($name:ident => $id:literal,)+) => {
        #[doc = concat!("Native ", stringify!($kind), " identifiers in device order.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(u32)]
        pub enum $kind {
            $(#[doc = $id] $name,)+
        }
        impl $kind {
            /// All values, indexed by the integer in the native contract.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            /// Stable reference identifier, independent of label translation.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {$(Self::$name => $id,)+}
            }

            /// Decode an exported integer without accepting unknown variants.
            #[must_use]
            pub fn from_id(id:u32) -> Option<Self> {
                Self::ALL.get(id as usize).copied()
            }
        }
    }
}

catalog!(Place,
    Home => "home",
    SocialInterior => "social_interior",
    Workplace => "workplace",
    Market => "market",
    PublicSquare => "public_square",
    Wilderness => "wilderness",
    DangerousPlace => "dangerous_place",
    SolemnPlace => "solemn_place",
    Vehicle => "vehicle",
    MakeshiftShelter => "makeshift_shelter",
);

catalog!(Weather,
    Clear => "clear",
    Cloudy => "cloudy",
    Rain => "rain",
    Storm => "storm",
    Snow => "snow",
    Heat => "heat",
    Cold => "cold",
    Fog => "fog",
);

catalog!(Act,
    Greet => "GREET",
    Chat => "CHAT",
    Ask => "ASK",
    Tell => "TELL",
    Praise => "PRAISE",
    Tease => "TEASE",
    Accuse => "ACCUSE",
    Request => "REQUEST",
    Offer => "OFFER",
    Apologize => "APOLOGIZE",
    Threaten => "THREATEN",
    Accept => "ACCEPT",
    Refuse => "REFUSE",
    Farewell => "FAREWELL",
    StaySilent => "STAY_SILENT",
    Move => "MOVE",
    Approach => "APPROACH",
    Withdraw => "WITHDRAW",
    Leave => "LEAVE",
    Touch => "TOUCH",
);

catalog!(Tone,
    Warm => "WARM",
    Neutral => "NEUTRAL",
    Playful => "PLAYFUL",
    Seductive => "SEDUCTIVE",
    Ironic => "IRONIC",
    Aggressive => "AGGRESSIVE",
);

catalog!(Subject,
    Person => "PERSON",
    Thing => "THING",
    Place => "PLACE",
    Event => "EVENT",
    Secret => "SECRET",
    Rumor => "RUMOR",
    Feeling => "FEELING",
    SmallTalk => "SMALL_TALK",
    None => "NONE",
);

catalog!(Archetype,
    Caretaker => "caretaker",
    Protector => "protector",
    ProudWorker => "proud_worker",
    Merchant => "merchant",
    Adventurer => "adventurer",
    Scholar => "scholar",
    Seducer => "seducer",
    Rebel => "rebel",
    Authoritarian => "authoritarian",
    ShyObserver => "shy_observer",
    Devout => "devout",
    Trickster => "trickster",
    Elder => "elder",
    Child => "child",
    BitterLoner => "bitter_loner",
    Bohemian => "bohemian",
);

catalog!(Relation,
    ParentChild => "parent_child",
    Siblings => "siblings",
    Spouses => "spouses",
    ExPartners => "ex_partners",
    Lovers => "lovers",
    OldFriends => "old_friends",
    Rivals => "rivals",
    Enemies => "enemies",
    CreditorDebtor => "creditor_debtor",
    MentorApprentice => "mentor_apprentice",
    BossEmployee => "boss_employee",
    Colleagues => "colleagues",
    Neighbors => "neighbors",
    Acquaintances => "acquaintances",
    Strangers => "strangers",
    UnrequitedLove => "unrequited_love",
    ProtectorProtected => "protector_protected",
);

catalog!(Past,
    HelpedInCrisis => "helped_in_crisis",
    SavedLife => "saved_life",
    LentNotRepaid => "lent_not_repaid",
    BetrayedTrust => "betrayed_trust",
    PublicHumiliation => "public_humiliation",
    Abandoned => "abandoned",
    NursedWhenSick => "nursed_when_sick",
    Stole => "stole",
    LiedSeriously => "lied_seriously",
    WonCompetition => "won_competition",
    TaughtCraft => "taught_craft",
    RejectedLove => "rejected_love",
    ViolentFight => "violent_fight",
    Forgave => "forgave",
    SharedSecret => "shared_secret",
    InformedOn => "informed_on",
    SharedGrief => "shared_grief",
    ValuableGift => "valuable_gift",
    BrokenPromise => "broken_promise",
    KeptPromise => "kept_promise",
    SecretAffair => "secret_affair",
);

catalog!(Day,
    Rested => "rested",
    Tired => "tired",
    Hungry => "hungry",
    Hungover => "hungover",
    NeedsBathroom => "needs_bathroom",
    Cheerful => "cheerful",
    Shaken => "shaken",
);

catalog!(Drive,
    PhysicalRelief => "physical_relief",
    PhysicalSafety => "physical_safety",
    MaterialSecurity => "material_security",
    Predictability => "predictability",
    Company => "company",
    Intimacy => "intimacy",
    Desire => "desire",
    Care => "care",
    Recognition => "recognition",
    Dignity => "dignity",
    Influence => "influence",
    Curiosity => "curiosity",
    Purpose => "purpose",
    Fun => "fun",
    Justice => "justice",
);

catalog!(Tag,
    Forest => "forest",
    Water => "water",
    Dark => "dark",
    Heights => "heights",
    Crowd => "crowd",
    Enclosed => "enclosed",
    Storm => "storm",
    Fire => "fire",
    Animals => "animals",
    Sacred => "sacred",
);

catalog!(Object,
    Help => "HELP",
    Information => "INFORMATION",
    Item => "ITEM",
    Money => "MONEY",
    Company => "COMPANY",
    Favor => "FAVOR",
    Promise => "PROMISE",
    Secrecy => "SECRECY",
    Date => "DATE",
);

catalog!(Emotion,
    Joy => "joy",
    Sadness => "sadness",
    Fear => "fear",
    Anger => "anger",
    Disgust => "disgust",
    Surprise => "surprise",
    Shame => "shame",
    Guilt => "guilt",
    Jealousy => "jealousy",
    Boredom => "boredom",
);

catalog!(Axis,
    Trust => "trust",
    Affection => "affection",
    Respect => "respect",
    Dependence => "dependence",
    Attraction => "attraction",
    FearOf => "fearOf",
    Resentment => "resentment",
    Closeness => "closeness",
);

catalog!(Trait,
    Courage => "courage",
    TrustInOthers => "trustInOthers",
    Temper => "temper",
    Sociability => "sociability",
    SelfControl => "selfControl",
    Empathy => "empathy",
    Pride => "pride",
    Honesty => "honesty",
    Humor => "humor",
    RomanticBoldness => "romanticBoldness",
);

catalog!(Aptitude,
    Perceptiveness => "perceptiveness",
    Eloquence => "eloquence",
    Memory => "memory",
);

catalog!(Volume,
    Whisper => "WHISPER",
    Normal => "NORMAL",
    Shout => "SHOUT",
);

catalog!(Purpose,
    SignalEmit => "SIGNAL_EMIT",
    SignalNotice => "SIGNAL_NOTICE",
    SignalInterpret => "SIGNAL_INTERPRET",
    ToneMisread => "TONE_MISREAD",
    ToneConfusion => "TONE_CONFUSION",
    HearFragment => "HEAR_FRAGMENT",
    LieBelief => "LIE_BELIEF",
    LieDetect => "LIE_DETECT",
    RequestBand => "REQUEST_BAND",
    LeaveDecision => "LEAVE_DECISION",
    ActChoice => "ACT_CHOICE",
    TurnActor => "TURN_ACTOR",
    Trait => "TRAIT",
    Aptitude => "APTITUDE",
    DriveWeight => "DRIVE_WEIGHT",
    DriveDeficit => "DRIVE_DEFICIT",
    AssociationCount => "ASSOCIATION_COUNT",
    AssociationTag => "ASSOCIATION_TAG",
    AssociationFear => "ASSOCIATION_FEAR",
    AssociationValence => "ASSOCIATION_VALENCE",
    BondAxis => "BOND_AXIS",
    HistorySecret => "HISTORY_SECRET",
    TensionAuthor => "TENSION_AUTHOR",
    TensionEvent => "TENSION_EVENT",
    DayStateBody => "DAY_STATE_BODY",
    DayStateEmotion => "DAY_STATE_EMOTION",
    StartCell => "START_CELL",
);

// Public cue IDs in pulse/signal.rs order. The encoded causes are private.
catalog!(ApparentSignal,
    Tremor => "tremor",
    ShakyVoice => "shakyVoice",
    AvertedGaze => "avertedGaze",
    StepBack => "stepBack",
    ClenchedFists => "clenchedFists",
    RaisedVoice => "raisedVoice",
    Blush => "blush",
    FixedStare => "fixedStare",
    LowGaze => "lowGaze",
    NervousLaugh => "nervousLaugh",
    Smile => "smile",
    Laugh => "laugh",
    QuietVoice => "quietVoice",
    Tears => "tears",
    Grimace => "grimace",
    Yawn => "yawn",
    Slump => "slump",
    SlurredSpeech => "slurredSpeech",
);
