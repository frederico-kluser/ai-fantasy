//! Rule order controls tie-breaking and first occurrence of each delta.
pub(super) type Term = (u32, i32);
pub(super) const EM_JOY: u32 = 0;
pub(super) const EM_SADNESS: u32 = 1;
pub(super) const EM_FEAR: u32 = 2;
pub(super) const EM_ANGER: u32 = 3;
pub(super) const EM_DISGUST: u32 = 4;
pub(super) const EM_SURPRISE: u32 = 5;
pub(super) const EM_SHAME: u32 = 6;
pub(super) const EM_GUILT: u32 = 7;
pub(super) const EM_JEALOUSY: u32 = 8;
pub(super) const EM_BOREDOM: u32 = 9;
pub(super) const AX_TRUST: u32 = 10;
pub(super) const AX_AFFECTION: u32 = 11;
pub(super) const AX_RESPECT: u32 = 12;
pub(super) const AX_DEPENDENCE: u32 = 13;
pub(super) const AX_ATTRACTION: u32 = 14;
pub(super) const AX_FEAR_OF: u32 = 15;
pub(super) const AX_RESENTMENT: u32 = 16;
pub(super) const AX_CLOSENESS: u32 = 17;
pub(super) const DR_PHYSICAL_SAFETY: u32 = 19;
pub(super) const DR_MATERIAL_SECURITY: u32 = 20;
pub(super) const DR_PREDICTABILITY: u32 = 21;
pub(super) const DR_COMPANY: u32 = 22;
pub(super) const DR_INTIMACY: u32 = 23;
pub(super) const DR_DESIRE: u32 = 24;
pub(super) const DR_CARE: u32 = 25;
pub(super) const DR_RECOGNITION: u32 = 26;
pub(super) const DR_DIGNITY: u32 = 27;
pub(super) const DR_INFLUENCE: u32 = 28;
pub(super) const DR_CURIOSITY: u32 = 29;
pub(super) const DR_PURPOSE: u32 = 30;
pub(super) const DR_FUN: u32 = 31;
pub(super) const DR_JUSTICE: u32 = 32;
pub(super) const PV_PERCEIVED_THREAT: u32 = 33;
pub(super) const PV_PERCEIVED_HOSTILITY: u32 = 34;
pub(super) const PV_PERCEIVED_INTEREST: u32 = 35;
pub(super) const AMPLIFIED_FEAR: u32 = 37;
pub(super) const RECEIVER: u32 = 38;
pub(super) const GIVER: u32 = 39;
pub(super) const REQUESTED: u32 = 40;
#[derive(Clone, Copy)]
pub(super) struct Row(pub i32, pub &'static [Term]);
pub(super) const GREET: Row = Row(
    1,
    &[
        (EM_JOY, 1),
        (AX_AFFECTION, 1),
        (AX_TRUST, 1),
        (AX_CLOSENESS, 1),
        (DR_COMPANY, -2),
    ],
); // GREET
pub(super) const CHAT_INTEREST: Row = Row(
    1,
    &[
        (EM_JOY, 1),
        (AX_CLOSENESS, 1),
        (DR_COMPANY, -2),
        (DR_CURIOSITY, -1),
        (DR_INTIMACY, -1),
    ],
); // CHAT
pub(super) const CHAT_DULL: Row = Row(0, &[(DR_COMPANY, -1)]); // CHAT
pub(super) const ASK: Row = Row(0, &[]); // ASK
pub(super) const ASK_BAD: Row = Row(0, &[(EM_SHAME, 2), (EM_FEAR, 1)]); // ASK
pub(super) const TELL_NEW: Row = Row(1, &[(EM_SURPRISE, 1), (AX_TRUST, 1), (DR_CURIOSITY, -2)]); // TELL
pub(super) const TELL_SECRET: Row = Row(
    2,
    &[
        (EM_JOY, 1),
        (AX_TRUST, 2),
        (AX_CLOSENESS, 2),
        (DR_INTIMACY, -2),
    ],
); // TELL
pub(super) const TELL_BAD: Row = Row(
    -2,
    &[
        (EM_ANGER, 2),
        (EM_SHAME, 2),
        (AX_RESENTMENT, 2),
        (DR_DIGNITY, 2),
    ],
); // TELL
pub(super) const TELL_INTEREST: Row = Row(
    1,
    &[
        (EM_JOY, 1),
        (AX_CLOSENESS, 1),
        (DR_COMPANY, -2),
        (DR_CURIOSITY, -1),
        (DR_INTIMACY, -1),
    ],
); // TELL
pub(super) const TELL_DULL: Row = Row(0, &[(DR_COMPANY, -1)]); // TELL
pub(super) const PRAISE: Row = Row(
    2,
    &[
        (EM_JOY, 2),
        (AX_AFFECTION, 1),
        (AX_RESPECT, 1),
        (DR_RECOGNITION, -3),
    ],
); // PRAISE
pub(super) const TEASE_FOND: Row = Row(1, &[(EM_JOY, 2), (AX_AFFECTION, 1), (DR_FUN, -2)]); // TEASE
pub(super) const TEASE_MEAN: Row = Row(
    -1,
    &[
        (EM_ANGER, 2),
        (EM_SHAME, 1),
        (AX_RESPECT, -1),
        (AX_RESENTMENT, 2),
        (DR_DIGNITY, 2),
        (DR_JUSTICE, 1),
    ],
); // TEASE
pub(super) const ACCUSE: Row = Row(
    -2,
    &[
        (EM_ANGER, 3),
        (AX_TRUST, -2),
        (AX_RESENTMENT, 2),
        (DR_DIGNITY, 3),
        (DR_JUSTICE, 2),
    ],
); // ACCUSE
pub(super) const ACCUSE_TRUE: Row = Row(0, &[(EM_SHAME, 2), (EM_GUILT, 2)]); // ACCUSE
pub(super) const OFFER_ACCEPTED: Row = Row(2, &[(EM_JOY, 2), (AX_TRUST, 1), (AX_AFFECTION, 1)]); // OFFER
pub(super) const OFFER_DISTRUSTED: Row = Row(0, &[(AX_TRUST, -1), (DR_PREDICTABILITY, 1)]); // OFFER
pub(super) const APOLOGY: Row = Row(1, &[(EM_ANGER, -2), (EM_SADNESS, -1), (AX_RESENTMENT, -2)]); // APOLOGIZE
pub(super) const APOLOGY_DISTRUSTED: Row = Row(-1, &[(EM_ANGER, 1), (AX_RESENTMENT, 1)]); // APOLOGIZE
pub(super) const REQUEST: Row = Row(0, &[]); // REQUEST
pub(super) const THREAT: Row = Row(
    -3,
    &[
        (AMPLIFIED_FEAR, 3),
        (EM_ANGER, 2),
        (AX_FEAR_OF, 2),
        (AX_RESENTMENT, 2),
        (AX_TRUST, -3),
        (DR_PHYSICAL_SAFETY, 3),
        (DR_DIGNITY, 2),
        (DR_JUSTICE, 2),
    ],
); // THREATEN
pub(super) const ENTHUSIASTIC: Row = Row(3, &[]); // ACCEPT
pub(super) const ACCEPT: Row = Row(2, &[]); // ACCEPT
pub(super) const PARTIAL: Row = Row(1, &[]); // ACCEPT
pub(super) const REQUEST_GRANTED: Row = Row(
    0,
    &[
        (RECEIVER, -3),
        (DR_INFLUENCE, -2),
        (EM_JOY, 2),
        (AX_AFFECTION, 1),
        (AX_DEPENDENCE, 1),
    ],
); // ACCEPT
pub(super) const EXTRA_JOY: Row = Row(0, &[(EM_JOY, 1)]); // ACCEPT
pub(super) const OFFER_TAKEN: Row = Row(0, &[(GIVER, -3), (DR_PURPOSE, -2), (EM_JOY, 2)]); // ACCEPT
pub(super) const OFFER_MATERIAL: Row = Row(0, &[(DR_MATERIAL_SECURITY, 1)]); // ACCEPT
pub(super) const APOLOGY_TAKEN: Row = Row(0, &[(EM_GUILT, -2), (DR_INTIMACY, -1)]); // ACCEPT
pub(super) const THREAT_OBEYED: Row = Row(0, &[(DR_INFLUENCE, -3)]); // ACCEPT
pub(super) const REFUSE: Row = Row(
    -1,
    &[
        (DR_INFLUENCE, 2),
        (REQUESTED, 1),
        (EM_ANGER, 1),
        (EM_SADNESS, 1),
    ],
); // REFUSE
pub(super) const REFUSE_OFFER: Row = Row(0, &[(DR_PURPOSE, 1)]); // REFUSE
pub(super) const REFUSE_HARD: Row = Row(0, &[(AX_RESENTMENT, 2), (DR_DIGNITY, 1)]); // REFUSE
pub(super) const DECLINE_QUESTION: Row =
    Row(-1, &[(EM_ANGER, 1), (AX_TRUST, -1), (DR_CURIOSITY, 1)]); // REFUSE
pub(super) const DENY_ACCUSATION: Row = Row(-1, &[(EM_ANGER, 1), (AX_TRUST, -1), (DR_JUSTICE, 1)]); // REFUSE
pub(super) const FAREWELL: Row = Row(0, &[(DR_COMPANY, 1)]); // FAREWELL
pub(super) const FAREWELL_DEAR: Row = Row(0, &[(EM_SADNESS, 1)]); // FAREWELL
pub(super) const TOUCH_WARM: Row = Row(
    2,
    &[
        (EM_JOY, 2),
        (AX_AFFECTION, 1),
        (AX_CLOSENESS, 1),
        (DR_INTIMACY, -2),
    ],
); // TOUCH
pub(super) const TOUCH_COLD: Row = Row(-1, &[(EM_DISGUST, 1), (DR_DIGNITY, 1)]); // TOUCH
pub(super) const TOUCH_WANTED: Row = Row(2, &[(EM_JOY, 2), (AX_ATTRACTION, 2), (DR_DESIRE, -2)]); // TOUCH
pub(super) const TOUCH_UNWANTED: Row = Row(
    -2,
    &[
        (EM_DISGUST, 2),
        (EM_SHAME, 1),
        (AX_RESENTMENT, 1),
        (DR_DIGNITY, 2),
    ],
); // TOUCH
pub(super) const TOUCH_PLAY: Row = Row(1, &[(EM_JOY, 1), (DR_FUN, -1)]); // TOUCH
pub(super) const TOUCH_RUDE: Row = Row(-1, &[(EM_ANGER, 1), (DR_DIGNITY, 1)]); // TOUCH
pub(super) const TOUCH: Row = Row(0, &[]); // TOUCH
pub(super) const TOUCH_IRONIC: Row = Row(
    -1,
    &[
        (EM_ANGER, 1),
        (EM_SHAME, 1),
        (AX_RESPECT, -1),
        (DR_DIGNITY, 1),
    ],
); // TOUCH
pub(super) const TOUCH_AGGRESSIVE: Row = Row(
    -3,
    &[
        (EM_FEAR, 2),
        (EM_ANGER, 2),
        (AX_FEAR_OF, 2),
        (AX_RESENTMENT, 2),
        (DR_PHYSICAL_SAFETY, 2),
        (DR_DIGNITY, 2),
        (DR_JUSTICE, 2),
    ],
); // TOUCH
pub(super) const APPROACH: Row = Row(0, &[(DR_COMPANY, -1)]); // APPROACH
pub(super) const APPROACH_FOND: Row = Row(1, &[]); // APPROACH
pub(super) const APPROACH_FEARED: Row = Row(0, &[(EM_FEAR, 1)]); // APPROACH
pub(super) const APPROACH_BAD: Row = Row(-1, &[]); // APPROACH
pub(super) const WITHDRAW: Row = Row(0, &[(DR_COMPANY, 1)]); // WITHDRAW
pub(super) const MOVE: Row = Row(0, &[]); // MOVE
pub(super) const LEAVE: Row = Row(0, &[]); // LEAVE
pub(super) const WITHDRAW_DEAR: Row = Row(-1, &[(EM_SADNESS, 1)]); // WITHDRAW
pub(super) const IGNORED: Row = Row(-1, &[(EM_ANGER, 1), (AX_RESPECT, -1), (DR_RECOGNITION, 2)]); // STAY_SILENT
