//! Immutable HCR1 and reply fixtures. The GPU assertions live in check_rumors.
use super::*;
use crate::{loans::Evaluation, recall::Topic as Subject, turns::Receipt as Witness};

const ADDRESS: Address = Address {
    observer: 2,
    evaluated: 7,
    proposition: 0x4_0000_0001,
};
const OBSERVED: [u32; ROW] = [
    50, 1, 100, 2, 0, 3, 2, 10000, 0, 0, 2, 50, 1, 40, 1, 7, 1, 4, 0, NONE, NONE, 0, 0, 512,
];
const FIRST: [u32; ROW] = [
    1, 110, 110, 1, 3, 2, 1, 8000, 1, 100, 1, 50, 0, 40, 0, 7, 1, 4, 1, 7, 1, 6000, 0, 0,
];
const NEXT: [u32; ROW] = [
    1, 200, 200, 1, 7, 3, 1, 8000, 1, 100, 1, 50, 0, 40, 0, 7, 1, 4, 1, 7, 1, 6000, 1, 0,
];
const SAYS: [u32; 29] = [
    1, 50, 0, 100, 1, 0, 3, 1, 10000, 0, 0, 1, 50, 0, 40, 0, 7, 1, 4, 1, 1, 1, 110, 110, 1, 3, 7,
    1, 3,
];
const LINE: [u32; 18] = [
    1, 110, 110, 1, 3, 2, 1, 8000, 1, 100, 1, 50, 0, 40, 0, 7, 1, 4,
];
const ONE: [u32; 9] = [1, 2, 0, 6400, 0, 1, 6400, 1, 2];
const TWO: [u32; 12] = [2, 3, 0, 0, 6400, 1, 6400, 0, 2, 6400, 1, 3];
const SELF: Observation = Observation {
    at: 100,
    fact: 0x1_0000_0032,
    occurrence: Some(0x1_0000_0028),
    version: Version::Explained,
    fidelity: 10000,
};

fn start() -> Vec<u32> {
    wire::start(ADDRESS, 2, -2000)
}
fn first() -> Vec<u32> {
    let mut w = start();
    w.extend(FIRST);
    w
}
fn both() -> Vec<u32> {
    let mut w = first();
    w.extend(NEXT);
    w
}

fn record() -> Rumors {
    let words = both();
    let view = reply::journal(&words, &TWO).unwrap();
    let revised = Evaluation {
        contribution: -300,
        total: -2300,
        shown: -2300,
        answer: Act::Accept,
    };
    let legacy = Evaluation {
        contribution: -3000,
        total: -5000,
        shown: -5000,
        answer: Act::Refuse,
    };
    let judgment = Judgment {
        at: 200,
        stable: -2000,
        revised,
        legacy,
        hurt: true,
        moral_debt: true,
        forgiven: false,
    };
    let state = Reading {
        accepted: Some(Version::Explained),
        weights: [0, 0, 6400],
        origins: 1,
        judgment,
        decision: None,
    };
    Rumors {
        words,
        state,
        memories: view.memories,
    }
}

fn witness() -> Witness {
    Witness {
        hearing: Hearing::Direct {
            fact: 1,
            tick: 0,
            tone: None,
        },
        speaker: Some(1),
        act: Some(Act::Tell),
        mentioned: Some(7),
        terms: None,
    }
}

#[test]
fn given_private_journal_when_opening_receipts_then_separate_lineage_and_personal_copy() {
    let r = record();
    assert_eq!(r.address(), ADDRESS);
    assert_eq!(r.state().judgment.revised.answer, Act::Accept);
    assert_eq!(
        r.copy(1).unwrap(),
        Receipt {
            id: 1,
            at: 110,
            speaker: Some(1),
            source: Some(1),
            version: Some(Version::Missed),
            target: None,
            fidelity: 8000,
            weight: 6400
        }
    );
    assert_eq!(r.copy(2).unwrap().target, Some(1));
    let link = r.trace(2).unwrap();
    assert_eq!(
        (link.owner, link.id, link.fact, link.at),
        (2, 2, 0xc8_0000_0001, 200)
    );
    assert_eq!(
        (link.root, link.previous, link.occurrence),
        ((1, 50), Some((1, 1)), Some(40))
    );
    assert_eq!(link.style, Some(Style::Correct));
    assert!(r.memory(0).is_none());
    assert!(r.trace(3).is_none());
    assert_eq!(r.copy(0), None);
}

#[test]
fn given_direct_observation_when_encoded_then_preserve_both_halves_of_each_reference() {
    assert_eq!(wire::own(ADDRESS, SELF, 512), OBSERVED);
    let mut words = start();
    words.extend(OBSERVED);
    let view = reply::journal(&words, &[1, 3, 0, 0, 10000, 1, 10000, 1, 3]).unwrap();
    assert_eq!(view.memories[0].copy.speaker, None);
    assert_eq!(view.memories[0].trace.previous, None);
    assert_eq!(view.memories[0].trace.root, (2, SELF.fact));
    assert_eq!(view.memories[0].trace.occurrence, SELF.occurrence);
    assert_eq!(wire::parse(&wire::save(&words)), Ok(words));
}

#[test]
fn given_memory_when_encoding_then_keep_topic_and_channel_separate() {
    let episode = Remembered {
        episode: 9,
        received: 100,
        source: None,
        topic: Subject::Debt,
        commitment: None,
        place: None,
        amount: None,
        impact: -50,
        fidelity: 10000,
        recency: 9000,
        relevance: 9000,
        score: 9000,
        reinforcements: 0,
        direct: true,
    };
    let recall = Recalled {
        episode,
        fact: SELF.fact,
        occurrence: SELF.occurrence,
        version: SELF.version,
    };
    let mut expected = OBSERVED;
    expected[23] = 257;
    assert_eq!(wire::recalled(ADDRESS, recall), expected);
}

#[test]
fn given_channels_when_framed_then_do_not_fill_in_missing_details() {
    let how = Reception {
        trust: 6000,
        target: None,
    };
    let fragment = Witness {
        hearing: Hearing::Fragment { fact: 1, tick: 0 },
        speaker: None,
        act: None,
        mentioned: None,
        terms: None,
    };
    assert_eq!(wire::heard(&LINE, Some(witness()), how), Ok(FIRST));
    assert_eq!(
        wire::heard(&LINE, None, how).unwrap()[18..21],
        [0, NONE, NONE]
    );
    assert_eq!(
        wire::heard(&LINE, Some(fragment), how).unwrap()[18..21],
        [2, NONE, NONE]
    );
    assert_eq!(
        wire::heard(
            &LINE,
            None,
            Reception {
                target: Some(0),
                ..how
            }
        ),
        Err(BAD)
    );
}

#[test]
fn given_bound_speech_when_receiving_then_require_the_original_author_and_fact() {
    assert_eq!(reply::message(&SAYS, &LINE), Ok(LINE));
    assert_eq!(reply::message(&SAYS, &LINE[1..]), Err(BAD));
    let mut wrong = LINE;
    wrong[3] = 5;
    assert_eq!(reply::message(&SAYS, &wrong), Err(BAD));
    wrong = LINE;
    wrong[9] = 101;
    assert_eq!(reply::message(&SAYS, &wrong), Err(BAD));
    wrong = LINE;
    wrong[5] = 0;
    assert_eq!(reply::message(&SAYS, &wrong), Err(BAD));
}

#[test]
fn given_redacted_name_when_the_reply_restores_it_then_refuse_the_complete_frame() {
    let mut input = SAYS;
    input[28] = 2;
    let mut reply = LINE;
    reply[4] = 2;
    assert_eq!(reply::message(&input, &reply), Err(BAD));
    reply[6] = NONE;
    assert_eq!(reply::message(&input, &reply), Ok(reply));
    let mut concealed = first();
    concealed[HEAD + 4] = 2;
    assert_eq!(reply::journal(&concealed, &ONE).err(), Some(BAD));
    concealed[HEAD + 6] = NONE;
    let view = reply::journal(&concealed, &ONE).unwrap();
    assert_eq!(view.memories[0].copy.source, None);
    assert_eq!(view.memories[0].trace.root, (1, 50));
}

#[test]
fn given_history_when_a_cut_precedes_the_edit_then_require_exact_prefix_length() {
    let mut words = both();
    words[1] = 199;
    assert_eq!(reply::journal(&words, &ONE).unwrap().memories.len(), 1);
    assert_eq!(reply::journal(&words, &TWO).err(), Some(BAD));
    assert_eq!(reply::journal(&both(), &ONE).err(), Some(BAD));
    assert_eq!(reply::journal(&first(), &TWO).err(), Some(BAD));
    assert_eq!(reply::journal(&words, &ONE[..8]).err(), Some(BAD));
    assert_eq!(reply::journal(&words, &ONE[..5]).err(), Some(BAD));
}

#[test]
fn given_a_corrupt_receipt_when_decoding_then_reject_all_untrusted_tags_and_references() {
    let mut w = first();
    w[HEAD + 4] = 11;
    assert_eq!(reply::journal(&w, &ONE).err(), Some(BAD));
    w = first();
    w[HEAD + 22] = 1;
    assert_eq!(reply::journal(&w, &ONE).err(), Some(BAD));
    let mut ack = ONE;
    ack[8] = 5;
    assert_eq!(reply::journal(&first(), &ack).err(), Some(BAD));
    ack = ONE;
    ack[1] = 4;
    assert_eq!(reply::journal(&first(), &ack).err(), Some(BAD));
    ack = ONE;
    ack[2] = 160001;
    assert_eq!(reply::journal(&first(), &ack).err(), Some(BAD));
}

#[test]
fn given_a_saved_cut_when_the_version_size_or_checksum_changes_then_stop_before_dispatch() {
    let mut bytes = record().save();
    assert_eq!(wire::parse(&bytes), Ok(both()));
    bytes[35] ^= 1;
    assert_eq!(wire::parse(&bytes), Err(BAD));
    assert_eq!(wire::parse(&bytes[..12]), Err(BAD));
    let mut header = start();
    header[1] = 199;
    assert_eq!(wire::parse(&wire::save(&header)), Err(BAD));
    header.push(1);
    assert_eq!(wire::parse(&wire::save(&header)), Err(BAD));
    let mut wrong = start();
    wrong.extend(OBSERVED);
    wrong[HEAD + 20] = 0;
    assert_eq!(wire::parse(&wire::save(&wrong)), Err(BAD));
    assert_eq!(
        wire::parse(&vec![0; 12 + 4 * (HEAD + ROW * (LIMIT + 1))]),
        Err(BAD)
    );
}
