//! Fixed codec vectors. Arbitration and acoustic outcomes are exercised on M1.
use super::*;
use crate::scene::Topic;

const S: SceneV1 = SceneV1 {
    id: 12,
    origin: 400,
    step: 2,
    tick: 24,
    fact: 76,
    seed: 0xfabc_1257_0000_0001,
};
const IDS: [u32; 3] = [17, 0, 99];
const TERMS: [u32; 8] = [0, 17, 31, 3, 1, 90, 1200, 1];
const REQUEST: [u32; 21] = [
    0, 1, 7, NONE, 1, 7200, 1, NONE, 2, 0, 0, 17, 31, 3, 1, 90, 1200, 1, 1, 0, 0,
];
const CHANNELS: [(u32, u32, Option<Draw>); 3] = [
    (17, 0, None),
    (0, 1, None),
    (
        99,
        2,
        Some(Draw {
            attempts: 1,
            word: 1933661086,
        }),
    ),
];

fn root() -> Conversation {
    Conversation {
        state: wire::initial(S, &IDS).unwrap(),
        at: 448,
    }
}

fn saved() -> Conversation {
    let mut state = vec![1, 12, 400, 2, 26, 77, 1, 0xfabc_1257, 3, 0, 0, 1, 76, NONE];
    state.extend(TERMS);
    state.push(76);
    state.extend(IDS);
    Conversation { state, at: 452 }
}

fn reply() -> Vec<u32> {
    let mut words = REQUEST.to_vec();
    words.extend(saved().state);
    words.extend([452, 4, 0]);
    words.extend([17, 0]);
    words.extend([NONE; 12]);
    words.extend([0, 1, 1, 7, NONE, 17]);
    words.extend(TERMS);
    words.extend([99, 2]);
    words.extend([NONE; 12]);
    words
}

fn read(words: &[u32]) -> Checked<(Conversation, TurnRecord)> {
    let before = root();
    let draft = wire::decode(&before, &REQUEST)?;
    commit::finish(&before, draft, &REQUEST, &CHANNELS, words)
}

#[test]
fn given_open_reply_when_round_tripped_then_slot_and_namespace_survive() {
    let c = saved();
    let data = c.save();
    assert_eq!(wire::unseal(&data), Ok(c.state.clone()));
    assert_eq!(c.awaiting(), Some(0));
    assert_eq!(c.next_second(), 452);
    assert_eq!(format!("{c:?}"), "Conversation { .. }");
    assert_eq!(wire::initial(S, &[]), Err(Error::Shape.into()));
    assert_eq!(wire::initial(S, &[1; 9]), Err(Error::Shape.into()));
}

#[test]
fn given_malformed_envelopes_when_restored_then_no_state_escapes() {
    let mut c = saved();
    let mut data = c.save();
    data[5] ^= 1;
    assert_eq!(wire::unseal(&data), Err(Reply));
    assert_eq!(wire::unseal(&data[1..]), Err(Reply));
    assert_eq!(wire::unseal(&data[..3]), Err(Reply));
    c.state[8] = 2;
    assert_eq!(wire::unseal(&c.save()), Err(Reply));
    assert_eq!(wire::unseal(&wire::seal(&[])), Err(Reply));
}

#[test]
fn given_three_wills_when_encoded_then_each_input_has_a_fixed_slot() {
    let mut wills = IDS.map(Will::idle);
    wills[0].intent = Intention::Request {
        creditor: 0,
        proposal: Proposal {
            account: 31,
            good: 3,
            quantity: 1,
            amount: 90,
            due: 1200,
        },
    };
    wills[2].intent = Intention::Tell {
        listener: None,
        about: 17,
    };
    let mut words = wire::request(&root(), &wills).unwrap();
    assert_eq!(&words[27..31], &[17, 3, 0, NONE]);
    assert_eq!(&words[42..51], &[31, 3, 1, 90, 1200, 0, 0, NONE, NONE]);
    assert_eq!(&words[67..71], &[99, 2, NONE, 17]);
    wire::confirm(&mut words, &CHANNELS);
    assert_eq!(words[0], 2);
    assert_eq!(&words[87..], &[3, 17, 0, 0, 1, 99, 2]);
    assert_eq!(
        wire::request(&root(), &wills[..2]),
        Err(Error::Shape.into())
    );
}

#[test]
fn given_reserved_id_when_addressed_then_no_group_broadcast() {
    let mut wills = IDS.map(Will::idle);
    wills[1].intent = Intention::Ask {
        listener: Some(NONE),
        about: 99,
    };
    assert_eq!(wire::request(&root(), &wills), Err(Error::Shape.into()));
}

#[test]
fn given_pending_credit_when_read_then_only_the_addressee_has_the_amount() {
    let (c, r) = read(&reply()).unwrap();
    assert_eq!(c, saved());
    assert_eq!(r.speech.unwrap().topic, Topic::Thing(3));
    assert_eq!(r.person(0), Some(17));
    assert_eq!(r.reason(17), Some(Reason::Selected));
    assert_eq!(r.reason(8), None);
    assert_eq!(r.witness(0).unwrap().terms.unwrap().amount, 90);
    assert_eq!(r.witness(99).unwrap().terms, None);
    assert_eq!(r.witness(17).unwrap().hearing, Hearing::Absent);
    assert_eq!(r.draw(99), CHANNELS[2].2);
    assert_eq!(r.resumed(99), Some(true));
    assert_eq!(r.resumed(0), Some(false));
    assert_eq!(r.agreement(), None);
    assert!(!format!("{r:?}").contains("terms"));
}

#[test]
fn given_private_fields_in_a_fragment_or_absence_when_read_then_abort() {
    let mut fragment = reply();
    *fragment.last_mut().unwrap() = 1;
    assert_eq!(read(&fragment), Err(Reply));
    let mut absent = reply();
    absent[52] = 1;
    assert_eq!(read(&absent), Err(Reply));
    let mut upgraded = reply();
    upgraded[79] = 1;
    assert_eq!(read(&upgraded), Err(Reply));
}

#[test]
fn given_crossed_or_changed_frame_when_read_then_no_publication() {
    let mut data = reply();
    assert_eq!(read(&data[..90]), Err(Reply));
    data[65] = 5;
    assert_eq!(read(&data), Err(Reply));
    let mut crossed = reply();
    crossed[21 + 24] = 99;
    assert_eq!(read(&crossed), Err(Reply));
    let mut stale = reply();
    stale[0] = 1;
    assert_eq!(read(&stale), Err(Reply));
}

#[test]
fn given_inconsistent_turn_when_decoded_then_no_unauthorized_subject() {
    let c = root();
    let mut wrong = REQUEST;
    wrong[10] = 99;
    assert_eq!(wire::decode(&c, &wrong), Err(Reply));
    let mut missed = REQUEST;
    missed[18] = 0;
    assert_eq!(wire::decode(&c, &missed), Err(Reply));
    let mut long = REQUEST;
    long[1] = 100;
    assert_eq!(wire::decode(&c, &long), Err(Reply));
    let mut duration = REQUEST;
    duration[8] = 0;
    assert_eq!(wire::decode(&c, &duration), Err(Reply));
}

#[test]
fn given_a_person_topic_when_decoded_then_the_listener_can_differ() {
    let mut d = REQUEST;
    d[2] = 2;
    d[3] = 2;
    d[8] = 1;
    d[10..18].fill(NONE);
    d[20] = 2;
    let r = wire::decode(&root(), &d).unwrap();
    assert_eq!(r.target, Some(0));
    assert_eq!(r.speech.unwrap().topic, Topic::Person(2));
    assert_eq!(r.reason(99), Some(Reason::Outbid));
    d[3] = NONE;
    d[2] = 18;
    assert_eq!(wire::decode(&root(), &d).unwrap().speech, None);
}

#[test]
fn given_confirmed_acceptance_when_read_then_version_matches_the_prior_fact() {
    let c = saved();
    let draft = [
        1, 0, 11, NONE, 1, 5000, 1, 76, 2, 0, 0, 17, 31, 3, 1, 90, 1200, 1, 0, 1, 0,
    ];
    let r = wire::decode(&c, &draft).unwrap();
    let mut free = root();
    free.state[4] = 28;
    free.state[5] = 78;
    let mut data = draft.to_vec();
    data.extend(free.state);
    data.extend([456, 7, 1, 17, 1, 1, 11, NONE, 0]);
    data.extend(TERMS);
    data.extend([0, 0]);
    data.extend([NONE; 12]);
    data.extend([99, 1, 1, 11, NONE, 0]);
    data.extend([NONE; 8]);
    let channels = [(17, 1, None), (0, 0, None), (99, 1, None)];
    let (_, accepted) = commit::finish(&c, r.clone(), &draft, &channels, &data).unwrap();
    verify_immutable(&accepted);
    assert_eq!(accepted.in_reply_to, Some(12_u64 << 32 | 76));
    let mut crossed = data.clone();
    crossed[31..44].copy_from_slice(&c.state[10..CAST]);
    assert_eq!(
        commit::finish(&c, r.clone(), &draft, &channels, &crossed),
        Err(Reply)
    );
    data[84..].copy_from_slice(&TERMS);
    assert_eq!(commit::finish(&c, r, &draft, &channels, &data), Err(Reply));
}

fn verify_immutable(accepted: &TurnRecord) {
    let mut presentation = accepted.clone();
    let agreement = accepted.agreement().unwrap();
    presentation.terms = None;
    presentation.id = 0;
    presentation.at = 0;
    presentation.in_reply_to = None;
    presentation.act = Act::Refuse;
    assert_eq!(presentation.agreement(), Some(agreement));
    assert_eq!(agreement.terms().version, 1);
    assert_eq!(agreement.origin(), 12u64 << 32 | 76);
    assert_eq!(agreement.proposal(), 12u64 << 32 | 76);
    assert_eq!(agreement.acceptance(), 12u64 << 32 | 77);
    assert_eq!(agreement.at(), 452);
    assert_eq!(format!("{agreement:?}"), "Agreement { .. }");
}

#[test]
fn given_counteroffer_when_altering_the_origin_then_reject() {
    let c = saved();
    let draft = [
        1, 0, 8, NONE, 1, 5000, 1, 76, 2, 0, 0, 17, 31, 3, 1, 70, 1200, 2, 0, 1, 0,
    ];
    let r = wire::decode(&c, &draft).unwrap();
    let mut data = draft.to_vec();
    data.extend([1, 12, 400, 2, 28, 78, 1, 0xfabc_1257, 3, 0, 1, 0, 77, NONE]);
    data.extend([0, 17, 31, 3, 1, 70, 1200, 2, 76, 17, 0, 99]);
    data.extend([
        456, 4, 0, 17, 1, 1, 8, NONE, 0, 0, 17, 31, 3, 1, 70, 1200, 2,
    ]);
    data.extend([0, 0]);
    data.extend([NONE; 12]);
    data.extend([99, 1, 1, 8, NONE, 0]);
    data.extend([NONE; 8]);
    let channels = [(17, 1, None), (0, 0, None), (99, 1, None)];
    let (next, turn) = commit::finish(&c, r.clone(), &draft, &channels, &data).unwrap();
    assert_eq!(next.awaiting(), Some(17));
    assert_eq!(turn.in_reply_to, Some(12u64 << 32 | 76));
    assert_eq!(turn.terms.unwrap().version, 2);
    assert_eq!(turn.agreement(), None);
    data[43] = 77;
    assert_eq!(commit::finish(&c, r, &draft, &channels, &data), Err(Reply));
}
