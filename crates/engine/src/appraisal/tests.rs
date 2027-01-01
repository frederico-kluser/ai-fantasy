use super::*;
use crate::{resident::Signal, scene::Tone};

fn loss() -> Reading {
    Reading {
        receipt: Perception {
            id: 0x1_0000_0007,
            recipient: 3,
            source: None,
            subject: 9,
            signal: Signal::Loss,
            importance: 9000,
            fidelity: 8000,
            at: 12,
        },
        act: Act::Refuse,
        impact: -6000,
        own: 0,
        external: 7500,
        exposure: 0,
        novelty: 0,
        confidence: 10000,
        risk: 0,
        exercise: 0,
        practice: 0,
        direct: true,
    }
}

fn sample() -> Mind {
    Mind::new(3, [0; 10]).append(12, &[loss()]).unwrap()
}

fn reply() -> Vec<u32> {
    vec![
        1, 3, 12, 1, 0, 0, 0, 0, 0, 480, 360, 0, 4800, 0, 3600, 0, 0, 0, 0, 0, 0, 7, 1, 4800, 0,
        4800, 0, 3600, 0, 0, 0, 0, 0, 0,
    ]
}

fn unavailable() -> LocalGpu {
    LocalGpu::open(
        "/no-such-worker",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed"),
    )
    .unwrap()
}

#[test]
fn given_a_private_receipt_when_packed_then_keep_both_halves_and_signed_impact() {
    assert_eq!(
        &sample().words[16..],
        &[
            7,
            1,
            3,
            u32::MAX,
            9,
            2,
            9000,
            8000,
            12,
            0,
            12,
            (-6000i32) as u32,
            0,
            7500,
            0,
            0,
            10000,
            0,
            0,
            0,
            1
        ]
    );
}

#[test]
fn given_a_bound_receipt_when_unpacked_then_keep_explanation_and_modifiers_private() {
    let (reaction, cue) = sample().decode(&reply()).unwrap();
    assert_eq!(reaction.causes[0].id, loss().receipt.id);
    assert_eq!(reaction.causes[0].contribution[3], 3600);
    assert_eq!(reaction.goal, 480);
    assert_eq!(reaction.tone, 360);
    assert_eq!(cue, None);
}

#[test]
fn given_a_crossed_receipt_when_decoded_then_reject_the_entire_reply() {
    let mut words = reply();
    words[22] = 0;
    assert_eq!(sample().decode(&words), Err(SocietyError::Reply));
}

#[test]
fn given_an_out_of_range_contribution_when_decoded_then_refuse_publication() {
    let mut words = reply();
    words[26] = i32::MIN as u32;
    assert_eq!(sample().decode(&words), Err(SocietyError::Reply));
}

#[test]
fn given_a_truncated_or_extended_row_when_read_then_reject_both() {
    assert!(sample().decode(&reply()[..33]).is_err());
    let mut extended = reply();
    extended.push(0);
    assert!(sample().decode(&extended).is_err());
}

#[test]
fn given_no_observation_when_a_cue_is_returned_then_reject_the_leak() {
    let mut words = reply();
    words[4] = 2;
    assert!(sample().decode(&words).is_err());
}

#[test]
fn given_a_direct_tone_when_decoded_then_expose_only_a_cue() {
    let mut request = sample();
    request.words[4] = channel(Some(Hearing::Direct {
        fact: 3,
        tick: 2,
        tone: Some(Tone::Warm),
    }));
    let mut words = reply();
    words[4] = 2;
    assert_eq!(request.decode(&words).unwrap().1, Some(Cue::Tense));
    words[4] = 1;
    assert_eq!(request.decode(&words).unwrap().1, Some(Cue::Calm));
    words[4] = 7;
    assert!(request.decode(&words).is_err());
}

#[test]
fn given_a_new_civil_cut_when_backdating_then_refuse_the_command() {
    assert!(sample().append(11, &[]).is_err());
    let later = sample().append(14, &[]).unwrap();
    assert!(later.append(15, &[loss()]).is_err());
}

#[test]
fn given_a_full_page_when_growing_then_preserve_the_previous_cut() {
    assert!(sample().append(12, &[loss(); 64]).is_err());
}

#[test]
fn given_a_source_sentinel_when_present_then_refuse_the_alias() {
    let mut reading = loss();
    reading.receipt.source = Some(u32::MAX);
    assert!(sample().append(12, &[reading]).is_err());
}

#[test]
fn given_a_private_log_when_persisted_then_restore_the_exact_replay_request() {
    assert_eq!(Mind::parse(&sample().save()), Ok(sample()));
}

#[test]
fn given_a_damaged_archive_when_parsed_then_reject_it_before_submission() {
    let mut bytes = sample().save();
    bytes[19] ^= 1;
    assert!(Mind::parse(&bytes).is_err());
    assert!(Mind::parse(&[]).is_err());
    assert!(Mind::parse(&bytes[1..]).is_err());
}

#[test]
fn given_a_changed_length_when_resealed_then_reject_the_wrong_record_count() {
    let mut mind = sample();
    mind.words[3] = 2;
    assert!(Mind::parse(&mind.save()).is_err());
}

#[test]
fn given_a_missing_worker_when_advancing_then_do_not_publish_the_proposal() {
    let mut mind = sample();
    assert!(mind.advance(&unavailable(), 13, &[], 64).is_err());
    assert_eq!(mind, sample());
}

#[test]
fn given_a_missing_worker_when_restoring_then_require_full_replay() {
    assert!(Mind::restore(&unavailable(), &sample().save(), 64).is_err());
}

#[test]
fn given_a_missing_worker_when_observing_then_do_not_guess_a_cue() {
    let turn = crate::encounter::tests::market_fixture();
    let mind = Mind::new(7, [0; 10]).append(21600, &[]).unwrap();
    assert!(matches!(
        mind.observe(&unavailable(), &turn, 99, 64),
        Err(SocietyError::Transport(_))
    ));
}

#[test]
fn given_an_old_turn_when_observing_then_refuse_reuse_of_the_direct_channel() {
    let turn = crate::encounter::tests::market_fixture();
    let mind = Mind::new(7, [0; 10]).append(21601, &[]).unwrap();
    assert_eq!(
        mind.observe(&unavailable(), &turn, 8, 64),
        Err(SocietyError::Refused(Refusal::Denied))
    );
}

#[test]
fn given_another_speaker_when_observing_then_refuse_crossed_authorization() {
    let turn = crate::encounter::tests::market_fixture();
    let mind = Mind::new(99, [0; 10]).append(21600, &[]).unwrap();
    assert_eq!(
        mind.observe(&unavailable(), &turn, 8, 64),
        Err(SocietyError::Refused(Refusal::Denied))
    );
}
