//! Fixed transport fixtures. The physical consumer checks device decisions.
use super::*;
use crate::scene::{Act, Object, Tone, Topic, Volume};
use wire::Projection;

const NONE: u32 = u32::MAX;
const FULL: Key = Key {
    scope: Scope {
        branch: 5,
        revision: 81,
    },
    fact: (12 << 32) | 76,
    view: View {
        viewer: Viewer::Presenter,
        version: 2,
        language: Language::PtBr,
        style: Style::Formal,
        deadline: 40,
    },
};
const SPEECH: Speech = Speech {
    tick: 24,
    fact: 76,
    author: 0,
    targets: Some(2),
    act: Act::Request,
    tone: Tone::Neutral,
    topic: Topic::Thing(3),
    intensity: 7200,
    volume: Volume::Normal,
    object: Some(Object::Money),
};
const LINE: Line = Line {
    speech: SPEECH,
    speaker: 17,
    target: Some(0),
    mentioned: None,
    values: Some(Values {
        amount: 90,
        quantity: 1,
        due: 1200,
        version: 1,
    }),
};
const VOICE: Projection = Projection {
    key: FULL,
    voice: Some(LINE),
    hearing: Hearing::Absent,
};
const WORDS: [u32; 32] = [
    1, 5, 0, 81, 0, 76, 12, 2, 0, NONE, 0, 0, 40, 1, 24, 76, 0, 2, 7, 1, 1, 3, 7200, 1, 3, 17, 0,
    NONE, 90, 1, 1200, 1,
];
const FRAGMENT: [u32; 32] = [
    1, 5, 0, 81, 0, 76, 12, 2, 1, 99, 0, 0, 40, 3, 24, 76, NONE, NONE, NONE, NONE, NONE, NONE,
    NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE,
];

fn partial() -> Projection {
    let view = View {
        viewer: Viewer::Witness(99),
        ..FULL.view
    };
    Projection {
        key: Key { view, ..FULL },
        hearing: Hearing::Fragment { tick: 24, fact: 76 },
        ..VOICE
    }
}

fn original() -> Packet {
    VOICE.receive(&WORDS).unwrap().unwrap()
}

fn ask(p: &Packet) -> Vec<u32> {
    wire::request(
        p,
        Delivery {
            received: 40,
            candidate: Some(p.candidate("A")),
        },
        &[],
    )
}

fn receipt(p: &Packet, tail: [u32; 3]) -> Vec<u32> {
    let mut words = ask(p)[1..33].to_vec();
    words.extend(tail);
    words
}

#[test]
fn given_complete_projection_when_read_then_contract_slots_and_ids_are_bound() {
    let input = VOICE.encode();
    assert_eq!(input.len(), 37);
    assert_eq!(&input[1..33], &WORDS);
    assert_eq!(&input[33..], &[0, NONE, NONE, NONE]);
    let packet = original();
    assert_eq!(packet.key(), FULL);
    assert_eq!(packet.content(), Content::Line(LINE));
    assert_eq!(VOICE.receive(&[]), Err(Reply));
    assert_eq!(VOICE.receive(&WORDS[..31]), Err(Reply));
    let mut changed = WORDS;
    changed[28] = 91;
    assert_eq!(VOICE.receive(&changed), Err(Reply));
}

#[test]
fn given_witness_when_a_single_hidden_field_is_filled_then_reject() {
    let projection = partial();
    assert_eq!(&projection.encode()[33..], &[3, 24, 76, NONE]);
    let p = projection.receive(&FRAGMENT).unwrap().unwrap();
    assert_eq!(p.content(), Content::Heard(projection.hearing));
    assert_eq!(projection.receive(&WORDS), Err(Reply));
    let mut leaked = FRAGMENT;
    leaked[28] = 90;
    assert_eq!(projection.receive(&leaked), Err(Reply));
    leaked[28] = NONE;
    leaked[19] = 1;
    assert_eq!(projection.receive(&leaked), Err(Reply));
    assert_eq!(VOICE.receive(&FRAGMENT), Err(Reply));
}

#[test]
fn given_a_direct_channel_when_read_then_only_its_interpretation_survives() {
    let direct = Hearing::Direct {
        fact: 76,
        tick: 24,
        tone: Some(Tone::Aggressive),
    };
    let projection = Projection {
        hearing: direct,
        ..partial()
    };
    let mut words = FRAGMENT;
    words[13] = 2;
    words[19] = 5;
    assert_eq!(
        projection.receive(&words).unwrap().unwrap().content(),
        Content::Heard(direct)
    );
    words[19] = 1;
    assert_eq!(projection.receive(&words), Err(Reply));
    let absent = Projection {
        hearing: Hearing::Absent,
        ..projection
    };
    assert_eq!(absent.receive(&[]), Ok(None));
    assert_eq!(absent.receive(&words), Err(Reply));
    let silent = Projection {
        voice: None,
        ..VOICE
    };
    assert_eq!(silent.receive(&[]), Ok(None));
}

#[test]
fn given_closed_catalog_when_encoded_then_only_length_class_and_first_byte_cross() {
    let p = original();
    let words = ask(&p);
    assert_eq!(words.len(), 70);
    assert_eq!(&words[1..33], &WORDS);
    assert_eq!(&words[33..65], &WORDS);
    assert_eq!(&words[65..], &[40, 1, 1, 65, 0]);
    let bad = Delivery {
        candidate: Some(p.candidate("A\0PAY")),
        received: 41,
    };
    assert_eq!(&wire::request(&p, bad, &[])[65..], &[41, 1, 2, 65, 0]);
    let missing = Delivery {
        candidate: None,
        received: 40,
    };
    assert_eq!(&wire::request(&p, missing, &[])[65..], &[40, 0, 0, 0, 0]);
}

#[test]
fn given_forged_sentinels_when_no_terms_exist_then_never_encode_a_matching_echo() {
    let speech = Speech {
        act: Act::Ask,
        topic: Topic::Person(2),
        object: None,
        ..SPEECH
    };
    let mut line = Line {
        speech,
        mentioned: Some(99),
        values: None,
        ..LINE
    };
    let packet = Packet {
        key: FULL,
        content: Content::Line(line),
    };
    line.values = Some(Values {
        amount: NONE,
        quantity: NONE,
        due: NONE,
        version: NONE,
    });
    let mut candidate = packet.candidate("A");
    candidate.content = Content::Line(line);
    let d = Delivery {
        candidate: Some(candidate),
        received: 40,
    };
    let words = wire::request(&packet, d, &[]);
    assert_ne!(words[1..33], words[33..65]);
}

#[test]
fn given_duplicate_when_confirmed_then_one_stored_record_and_no_replacement() {
    let p = original();
    let input = ask(&p);
    let reply = receipt(&p, [0, 1, 0]);
    let mut book = PresentationLog::default();
    assert!(book.is_empty());
    let e = wire::commit(&p, &mut book.entries, &input, &reply).unwrap();
    assert_eq!(e.packet(), p);
    assert_eq!(e.cause(), Cause::Approved);
    assert_eq!(e.phrase(), Phrase::First);
    assert!(!e.reused());
    let d = Delivery {
        candidate: Some(p.candidate("B")),
        received: 41,
    };
    let late = wire::request(&p, d, &book.entries);
    assert_eq!(late.len(), 104);
    assert!(
        wire::commit(&p, &mut book.entries, &late, &reply)
            .unwrap()
            .reused()
    );
    assert_eq!(
        wire::commit(&p, &mut book.entries, &late, &receipt(&p, [0, 2, 0])),
        Err(Reply)
    );
    assert_eq!(
        wire::commit(&p, &mut book.entries, &late, &receipt(&p, [1, 1, 0])),
        Err(Reply)
    );
    assert_eq!(book.len(), 1);
    assert_eq!(book.entry(0), Some(e));
}

#[test]
fn given_mismatched_reply_when_checked_then_no_slot_is_published() {
    let p = original();
    let input = ask(&p);
    let mut log = Vec::new();
    assert_eq!(wire::commit(&p, &mut log, &input, &WORDS), Err(Reply));
    let mut bad = |tail| wire::commit(&p, &mut log, &input, &receipt(&p, tail));
    assert_eq!(bad([1, 1, 0]), Err(Reply));
    assert_eq!(bad([0, 1, 6]), Err(Reply));
    assert_eq!(bad([0, 4, 0]), Err(Reply));
    assert_eq!(bad([0, 2, 0]), Err(Reply));
    assert_eq!(bad([0, 1, 7]), Err(Reply));
    assert_eq!(bad([0, 0, 0]), Err(Reply));
    assert!(log.is_empty());
}

#[test]
fn given_partial_when_offered_a_full_phrase_then_reject_the_reply() {
    let p = partial().receive(&FRAGMENT).unwrap().unwrap();
    let input = ask(&p);
    let mut log = Vec::new();
    assert_eq!(
        wire::commit(&p, &mut log, &input, &receipt(&p, [0, 1, 0])),
        Err(Reply)
    );
    let e = wire::commit(&p, &mut log, &input, &receipt(&p, [0, 3, 6])).unwrap();
    assert_eq!(e.phrase(), Phrase::Murmur);
    assert_eq!(e.cause(), Cause::Partial);
}

#[test]
fn given_a_full_page_when_encoded_then_the_last_record_fits() {
    let p = original();
    let d = Delivery {
        received: 40,
        candidate: None,
    };
    let entry = Entry {
        packet: p,
        phrase: Phrase::Ready,
        cause: Cause::Missing,
        reused: false,
    };
    let mut log = vec![entry; 32];
    let words = wire::request(&p, d, &log);
    assert_eq!(words.len(), 1158);
    assert_eq!(words[69], 32);
    assert_eq!(&words[1156..], &[0, 1]);
    assert_eq!(
        wire::commit(&p, &mut log, &words, &receipt(&p, [32, 0, 1])),
        Err(Reply)
    );
}

#[test]
fn given_a_retransmission_when_exported_then_keep_both_attempts_and_one_entry() {
    let p = original();
    let input = ask(&p);
    let reply = receipt(&p, [0, 1, 0]);
    let mut book = PresentationLog::default();
    let first = book.publish(&p, &input, &reply).unwrap();
    let d = Delivery {
        received: 41,
        candidate: Some(p.candidate("B")),
    };
    let retry = wire::request(&p, d, &book.entries);
    let second = book.publish(&p, &retry, &reply).unwrap();
    assert_eq!(book.publish(&p, &retry, &[]), Err(Reply));
    let events = book.take_attempts();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].entry(), first);
    assert_eq!(events[1].entry(), second);
    assert_eq!(&events[1].input()[32..], &[41, 1, 1, 66]);
    assert_eq!(book.len(), 1);
    assert!(book.take_attempts().is_empty());
}

#[test]
fn given_group_question_when_read_then_the_subject_has_a_stable_slot() {
    let speech = Speech {
        act: Act::Ask,
        targets: None,
        topic: Topic::Person(2),
        object: None,
        ..SPEECH
    };
    let line = Line {
        speech,
        target: None,
        mentioned: Some(99),
        values: None,
        ..LINE
    };
    let question = Projection {
        voice: Some(line),
        ..VOICE
    };
    let mut data = question.encode()[1..33].to_vec();
    assert_eq!(
        question.receive(&data).unwrap().unwrap().content(),
        Content::Line(line)
    );
    data[21] = 8;
    assert_eq!(question.receive(&data), Err(Reply));
    data[20] = 3;
    assert_eq!(question.receive(&data), Err(Reply));
}

#[test]
fn given_unsupported_slots_when_sent_then_do_not_encode_the_original() {
    let p = original();
    let word = |content, index: usize| {
        let candidate = Candidate {
            content,
            ..p.candidate("A")
        };
        let d = Delivery {
            candidate: Some(candidate),
            received: 40,
        };
        wire::request(&p, d, &[])[33 + index]
    };
    let mut line = LINE;
    line.target = Some(NONE);
    assert_eq!(word(Content::Line(line), 13), NONE);
    let mut other = LINE;
    other.speech.topic = Topic::SmallTalk;
    assert_eq!(word(Content::Line(other), 20), NONE);
    let seen = Hearing::Seen { tick: 24, fact: 76 };
    assert_eq!(word(Content::Heard(seen), 13), NONE);
}

#[test]
fn given_safe_fallback_codes_when_committed_then_preserve_the_authorized_line() {
    let p = original();
    let read = |label, time, status| {
        let d = Delivery {
            candidate: Some(p.candidate(label)),
            received: time,
        };
        let words = wire::request(&p, d, &[]);
        let reply = receipt(&p, [0, 0, status]);
        wire::commit(&p, &mut Vec::new(), &words, &reply)
            .unwrap()
            .cause()
    };
    assert_eq!(read("", 40, 2), Cause::Empty);
    assert_eq!(read("AB", 40, 3), Cause::Invalid);
    assert_eq!(read("A", 41, 4), Cause::Late);
    let mut crossed = p.candidate("A");
    crossed.key.view.language = Language::En;
    let d = Delivery {
        received: 40,
        candidate: Some(crossed),
    };
    let entry = wire::commit(
        &p,
        &mut Vec::new(),
        &wire::request(&p, d, &[]),
        &receipt(&p, [0, 0, 5]),
    )
    .unwrap();
    assert_eq!(entry.cause(), Cause::Crossed);
    assert_eq!(entry.packet(), p);
}
