//! Host framing checks. The fixtures do not evaluate the device rules.
use super::*;
use crate::{biography::recall_sample, resident::Signal};

const LOSS: u32 = (-9000_i32) as u32;
const RECEIVED: [u32; 13] = [31, 1, 10, 8, 1, 3, 42, 90, LOSS, 5010, 1, 9000, 2];
const READ: [u32; 15] = [
    12, 1, 10, NONE, 1, 3, 42, 90, LOSS, 4996, 1000, 10000, 7900, 0, 1,
];

fn entry() -> Impression {
    Impression {
        event: 31,
        topic: Topic::Debt,
        commitment: Some(3),
        impact: -9000,
    }
}

fn memory() -> Memory {
    let mut memory = Memory::new(&recall_sample(), 7);
    memory.episodes.push(RECEIVED[..12].try_into().unwrap());
    memory
}

fn cue() -> CueV1 {
    CueV1 {
        as_of: 10,
        topic: Topic::Debt,
        person: Some(8),
        place: Some(42),
        commitment: Some(3),
        limit: 2,
    }
}

pub(super) fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

#[test]
fn given_a_biography_when_packing_the_page_then_append_the_original_evidence() {
    let book = recall_sample();
    let memory = Memory::new(&book, 7);
    let words = memory.receipt(&book, entry()).unwrap();
    assert_eq!(words, [0, 7, 10, 1, 10, 1, 3, LOSS, 31, 0, 0, 0]);
    let mut header = vec![123];
    assert_eq!(book.evidence(Some(&mut header)), book.evidence(None));
    assert_eq!(header, [123, 0, 0]);
}

#[test]
fn given_a_new_receipt_when_decoded_then_transfer_only_the_local_perception() {
    let book = recall_sample();
    let memory = Memory::new(&book, 7);
    let (row, view) = memory.confirm(&RECEIVED, entry(), 10).unwrap();
    assert_eq!(row, RECEIVED[..12]);
    assert_eq!(
        view,
        Perception {
            id: 1,
            recipient: 7,
            source: Some(8),
            subject: 1,
            signal: Signal::Loss,
            importance: 9000,
            fidelity: 5010,
            at: 10
        }
    );
}

#[test]
fn given_an_existing_episode_when_receiving_then_keep_its_id_before_the_table() {
    let words = memory().receipt(&recall_sample(), entry()).unwrap();
    assert_eq!(&words[9..], &[1, 31, 0, 0]);
}

#[test]
fn given_a_replaced_event_when_decoded_then_refuse_the_entire_receipt() {
    let memory = Memory::new(&recall_sample(), 7);
    let mut damaged = RECEIVED;
    damaged[0] = 20;
    assert_eq!(
        memory.confirm(&damaged, entry(), 10),
        Err(MemoryError::Device(SocietyError::Reply))
    );
    assert!(memory.confirm(&RECEIVED[..12], entry(), 10).is_err());
    damaged = RECEIVED;
    damaged[9] = 10001;
    assert!(memory.confirm(&damaged, entry(), 10).is_err());
    damaged = RECEIVED;
    damaged[12] = NONE;
    assert!(memory.confirm(&damaged, entry(), 10).is_err());
}

#[test]
fn given_a_telling_when_framing_then_include_the_complete_clock_decision() {
    let mut memory = memory();
    memory.tellings.push([1, 20, 10]);
    let words = memory
        .action(
            &recall_sample(),
            Retell {
                episode: 1,
                cause: 8,
            },
        )
        .unwrap();
    assert_eq!(words[..12], [2, 7, 10, 1, 8, 1, 10, 0, 0, 0, 1, 1]);
    assert_eq!(words[12..24], RECEIVED[..12]);
    assert_eq!(words[24..], [1, 20, 10, 8, 0, 4, 0, 9, 0]);
}

#[test]
fn given_all_four_cues_when_reading_then_frame_the_version_limit_and_private_records() {
    let words = memory().question(&recall_sample(), cue()).unwrap();
    assert_eq!(words[..12], [1, 7, 10, 10, 1, 8, 42, 3, 2, 1, 1, 0]);
    assert_eq!(words[12..], RECEIVED[..12]);
}

#[test]
fn given_a_projected_episode_when_reading_then_retain_the_missing_name() {
    let result = wire::projection(&READ, cue()).unwrap();
    assert_eq!(result.answer, Act::Refuse);
    assert_eq!(
        result.rows,
        [Remembered {
            episode: 1,
            received: 10,
            source: None,
            topic: Topic::Debt,
            commitment: Some(3),
            place: Some(42),
            amount: Some(90),
            impact: -9000,
            fidelity: 4996,
            recency: 1000,
            relevance: 10000,
            score: 7900,
            reinforcements: 0,
            direct: true
        }]
    );
}

#[test]
fn given_invalid_extents_when_reading_then_publish_no_partial_result() {
    assert!(wire::projection(&READ[..14], cue()).is_err());
    assert!(wire::projection(&READ, CueV1 { limit: 0, ..cue() }).is_err());
    assert!(wire::projection(&READ, CueV1 { as_of: 9, ..cue() }).is_err());
    let mut invalid = READ;
    invalid[12] = 10001;
    assert!(wire::projection(&invalid, cue()).is_err());
    invalid = READ;
    invalid[4] = NONE;
    assert!(wire::projection(&invalid, cue()).is_err());
    assert!(wire::projection(&[NONE], cue()).is_err());
}

#[test]
fn given_another_branch_when_submitting_then_refuse_before_dispatch() {
    let gpu = offline();
    let book = recall_sample();
    let mut memory = memory();
    memory.branch = 2;
    let telling = Retell {
        episode: 1,
        cause: 8,
    };
    assert_eq!(
        memory.receive(&gpu, &book, entry(), 64),
        Err(MemoryError::Scope)
    );
    assert_eq!(
        memory.inspect(&gpu, &book, cue(), 64),
        Err(MemoryError::Scope)
    );
    assert_eq!(
        memory.recount(&gpu, &book, telling, 64),
        Err(MemoryError::Scope)
    );
}

#[test]
fn given_a_reserved_key_when_framing_then_do_not_turn_it_into_an_absent_cue() {
    let book = recall_sample();
    let invalid = CueV1 {
        person: Some(NONE),
        ..cue()
    };
    assert_eq!(memory().question(&book, invalid), Err(MemoryError::Format));
    let undisclosed = CueV1 {
        person: None,
        ..cue()
    };
    assert_eq!(memory().question(&book, undisclosed).unwrap()[5], NONE);
}

#[test]
fn given_a_forgotten_name_when_the_reply_reintroduces_it_then_reject_the_page() {
    let mut forged = READ;
    forged[3] = 8;
    assert_eq!(
        wire::projection(&forged, cue()),
        Err(MemoryError::Device(SocietyError::Reply))
    );
}

fn lost_details() -> [u32; 15] {
    let mut row = READ;
    row[5..8].fill(NONE);
    row[9] = 2999;
    row
}

#[test]
fn given_a_faded_episode_when_any_detail_reappears_then_reject_the_page() {
    let mut commitment = lost_details();
    commitment[5] = 3;
    let mut place = lost_details();
    place[6] = 42;
    let mut amount = lost_details();
    amount[7] = 90;
    let denied = Err(MemoryError::Device(SocietyError::Reply));
    assert_eq!(wire::projection(&commitment, cue()), denied);
    assert_eq!(wire::projection(&place, cue()), denied);
    assert_eq!(wire::projection(&amount, cue()), denied);
}

#[test]
fn given_the_exact_threshold_when_decoded_then_allow_a_disclosed_field() {
    let mut row = READ;
    row[3] = 8;
    row[9] = 5000;
    assert_eq!(
        wire::projection(&row, cue()).unwrap().rows[0].source,
        Some(8)
    );
    row[3] = NONE;
    row[9] = 3000;
    assert_eq!(
        wire::projection(&row, cue()).unwrap().rows[0].amount,
        Some(90)
    );
    assert_eq!(
        wire::projection(&lost_details(), cue()).unwrap().rows[0].place,
        None
    );
}

#[test]
fn given_a_low_precision_receipt_when_decoded_then_refuse_an_illegal_disclosure() {
    let memory = Memory::new(&recall_sample(), 7);
    let mut forged = RECEIVED;
    forged[9] = 4996;
    let denied = Err(MemoryError::Device(SocietyError::Reply));
    assert_eq!(memory.confirm(&forged, entry(), 10), denied);
    forged[3] = NONE;
    forged[9] = 2999;
    assert_eq!(memory.confirm(&forged, entry(), 10), denied);
    forged[5..8].fill(NONE);
    assert!(memory.confirm(&forged, entry(), 10).is_ok());
    forged[9] = 0;
    assert_eq!(memory.confirm(&forged, entry(), 10), denied);
}

#[test]
fn given_viv02_last_episode_when_decoding_then_preserve_the_hidden_source() {
    let mut reply = READ;
    reply[1] = 68;
    let view = wire::projection(&reply, cue()).unwrap();
    assert_eq!((view.rows[0].episode, view.rows[0].source), (68, None));
    reply[1] = 69;
    assert!(wire::projection(&reply, cue()).is_err());
    reply[1] = 65;
    reply[3] = 8;
    assert!(wire::projection(&reply, cue()).is_err());
}

#[test]
fn given_viv02_full_private_memory_when_a_device_replies_then_refuse_a_69th_receipt() {
    let mut data = memory();
    data.episodes.resize(68, [0; EPISODE]);
    let mut forged = RECEIVED;
    forged[1] = 69;
    assert_eq!(
        data.confirm(&forged, entry(), 10),
        Err(MemoryError::Device(SocietyError::Reply))
    );
}
