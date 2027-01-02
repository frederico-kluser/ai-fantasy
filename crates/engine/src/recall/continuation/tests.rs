//! Offline checks of the envelope. Only a device can confirm admissions.
use super::*;
use crate::{biography::recall_sample, journal::checksum};

fn history() -> PersonalHistory {
    let book = recall_sample();
    let memory = Memory::new(&book, 7);
    PersonalHistory {
        book,
        memory,
        steps: vec![],
    }
}

fn step() -> Step {
    let entry = Impression {
        event: 31,
        topic: Topic::Debt,
        commitment: Some(3),
        impact: -9000,
    };
    Step {
        revision: 2,
        action: Experience::Receive(entry),
    }
}

fn payload() -> Vec<u8> {
    let mut data = history();
    data.steps.push(step());
    data.steps.push(Step {
        revision: 3,
        action: Experience::Retell(Retell {
            episode: 1,
            cause: 32,
        }),
    });
    data.memory.episodes.push([
        31,
        1,
        10,
        8,
        1,
        3,
        42,
        90,
        (-9000_i32) as u32,
        5010,
        1,
        9000,
    ]);
    data.memory.tellings.push([1, 32, 11]);
    data.save().unwrap()
}

fn alter(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    let (body, seal) = bytes.split_last_chunk_mut::<8>().unwrap();
    *seal = checksum(body).to_le_bytes();
}

#[test]
fn given_viv02_two_kinds_of_input_when_unpacking_then_bind_both_to_the_original_cut() {
    let raw = payload();
    let decoded = storage::decode(&raw).unwrap();
    assert_eq!(decoded.recipient, 7);
    assert_eq!(decoded.steps[0], step());
    assert_eq!(decoded.steps[1].revision, 3);
    assert_eq!(
        decoded.steps[1].action,
        Experience::Retell(Retell {
            episode: 1,
            cause: 32
        })
    );
    assert_eq!(decoded.expected.len(), 60);
    assert_eq!(decoded.book, recall_sample().save().unwrap());
}

#[test]
fn given_viv02_corruption_when_unpacking_then_deny_truncation_substitution_and_trailing_bytes() {
    let mut bytes = payload();
    assert!(storage::decode(&bytes[..7]).is_err());
    assert!(storage::decode(&bytes[..bytes.len() - 1]).is_err());
    bytes[25] ^= 1;
    assert!(storage::decode(&bytes).is_err());
    bytes.push(0);
    assert!(storage::decode(&bytes).is_err());
}

#[test]
fn given_viv02_reversed_cuts_when_unpacking_then_reject_even_after_resealing() {
    let mut bytes = payload();
    alter(&mut bytes, 16, 4);
    assert!(storage::decode(&bytes).is_err());
}

#[test]
fn given_viv02_invalid_actions_when_unpacking_then_reject_even_after_resealing() {
    let mut bytes = payload();
    alter(&mut bytes, 28, 5);
    assert!(storage::decode(&bytes).is_err());
    alter(&mut bytes, 28, 1);
    alter(&mut bytes, 56, 1);
    assert!(storage::decode(&bytes).is_err());
}

#[test]
fn given_viv02_excess_entries_when_unpacking_then_reject_before_reading_the_book() {
    let mut bytes = payload();
    alter(&mut bytes, 12, 133);
    assert!(storage::decode(&bytes).is_err());
    alter(&mut bytes, 12, u32::MAX);
    assert!(storage::decode(&bytes).is_err());
}

#[test]
fn given_viv02_repeated_actions_when_unpacking_then_enforce_each_independent_capacity() {
    let mut data = history();
    data.steps = vec![step(); 69];
    data.memory.episodes.resize(69, [0; 12]);
    assert!(storage::decode(&data.save().unwrap()).is_err());
    let telling = Step {
        revision: 2,
        action: Experience::Retell(Retell {
            episode: 1,
            cause: 32,
        }),
    };
    data.steps = vec![telling; 65];
    data.memory.episodes.clear();
    data.memory.tellings.resize(65, [0; 3]);
    assert!(storage::decode(&data.save().unwrap()).is_err());
}

#[test]
fn given_viv02_a_missing_worker_when_advancing_then_keep_both_roots_intact() {
    let mut data = history();
    let original = data.save().unwrap();
    let gpu = super::super::tests::offline();
    let command = crate::journal::Command {
        until: 11,
        events: vec![],
    };
    let change = Change {
        command,
        facts: vec![],
        notices: vec![],
    };
    assert!(data.advance(&gpu, change, &[step().action], 64).is_err());
    assert_eq!(data.save().unwrap(), original);
    assert!(data.fork(&gpu, 1, 1, 64).is_err());
    assert!(PersonalHistory::reopen(&gpu, &original[..], 64).is_err());
}

#[test]
fn given_viv02_past_cue_when_asking_for_current_memory_then_deny_before_transport() {
    let data = history();
    let gpu = super::super::tests::offline();
    let cue = CueV1 {
        as_of: 9,
        topic: Topic::Debt,
        person: Some(8),
        place: None,
        commitment: None,
        limit: 2,
    };
    assert_eq!(data.inspect(&gpu, cue, 64), Err(MemoryError::Scope));
    assert_eq!(data.book().journal().revision(), 1);
}

#[test]
fn given_viv02_an_empty_history_when_round_tripping_then_preserve_the_embedded_generation() {
    let data = history();
    let raw = data.save().unwrap();
    let decoded = storage::decode(&raw).unwrap();
    assert_eq!(decoded.book, data.book().save().unwrap());
    assert!(decoded.steps.is_empty());
    assert!(decoded.expected.is_empty());
}

#[test]
fn given_viv02_the_reserved_recipient_when_reopening_then_deny_before_replay() {
    let mut bytes = payload();
    alter(&mut bytes, 8, u32::MAX);
    assert!(storage::decode(&bytes).is_err());
}

impl PersonalHistory {
    pub(crate) fn recorded_visit(reader: u32) -> Self {
        let mut life = history();
        life.memory.recipient = reader;
        life
    }
}

#[test]
fn given_a_resealed_foreign_history_when_reading_a_world_then_reject_its_format() {
    let mut bytes = payload();
    alter(&mut bytes, 0, u32::from_le_bytes(*b"HCU1"));
    assert!(storage::decode(&bytes).is_err());
}

#[test]
fn given_a_resealed_retelling_when_an_impact_is_injected_then_refuse_private_history() {
    let mut bytes = payload();
    // Header, first experience, then the final field of the retelling.
    alter(&mut bytes, 16 + 24 + 20, 1000);
    assert!(storage::decode(&bytes).is_err());
}
