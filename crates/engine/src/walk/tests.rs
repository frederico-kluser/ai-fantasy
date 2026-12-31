//! Structural transport and storage checks using pre-recorded fixtures.
use super::*;
use crate::{journal, planning, resident};

const KEY: ActionKey = ActionKey {
    branch: 77,
    revision: 1,
    id: 51,
};

fn open(key: ActionKey) -> Result<WalkSession, WalkFailure> {
    WalkSession::issue(WalkOrigin {
        key,
        journal: &journal::tests::fixture(),
        person: &resident::tests::walk_fixture(),
        plan: &planning::tests::walk_fixture(),
    })
}

fn saved(session: &WalkSession) -> Vec<u8> {
    let mut out = Vec::new();
    session.save(&mut out).unwrap();
    out
}

#[test]
fn given_a_real_itinerary_when_packing_then_bind_owner_revision_and_duration() {
    let s = open(KEY).unwrap();
    assert_eq!(s.request(), PendingWalk::new(KEY, 7, 5, 10, 30).unwrap());
    assert_eq!(s.journal().revision(), 1);
    assert_eq!(s.person().id(), 7);
    assert_eq!(s.plan().intent(), Intent::WalkHome);
    assert_eq!(s.outcome(), None);
}

#[test]
fn given_a_stale_revision_or_reused_event_when_issuing_then_refuse_the_origin() {
    assert_eq!(
        open(ActionKey { revision: 2, ..KEY }),
        Err(WalkFailure::Origin)
    );
    assert_eq!(open(ActionKey { id: 8, ..KEY }), Err(WalkFailure::Origin));
}

#[test]
fn given_a_requested_pause_when_replied_then_reject_a_cut_past_the_barrier() {
    let s = open(KEY).unwrap();
    let call = s.pause_request(100, 20).unwrap();
    assert_eq!(&call.fields[2..], &[3, 10, 0, 40, 0, 10, 0, 100, 0, 20, 0]);
    assert!(planning::valid_reply(&call, &[3, 1, 20, 0, 1]));
    assert!(!planning::valid_reply(&call, &[3, 2, 40, 0, 1]));
    assert!(!planning::valid_reply(&call, &[3, 1, 20, 0, 0]));
    assert!(!planning::valid_reply(&call, &[3, 1, 20, 0]));
    assert_eq!(wire::cut(&[3, 0, 39, 0, 1]), Ok((Pause::Horizon, 39, true)));
    assert_eq!(wire::cut(&[3, 3, 39, 0, 1]), Err(Error::Reply));
}

#[test]
fn given_a_report_when_validating_then_bind_kind_time_and_repetition() {
    let mut s = open(KEY).unwrap();
    let result = WalkOutcome::DoorLocked { at: 42 };
    let request = s.report_request(result).unwrap();
    assert_eq!(
        &request.fields[2..],
        &[4, 10, 0, 40, 0, 10, 0, 0, 0, 0, 3, 42, 0]
    );
    assert!(valid_reply(&request.fields[2..], &[4, 3, 42, 0, 0]));
    assert!(!valid_reply(&request.fields[2..], &[4, 3, 42, 0, 1]));
    assert!(!valid_reply(&request.fields[2..], &[4, 2, 42, 0, 0]));
    assert!(!valid_reply(&request.fields[2..], &[4, 3, 41, 0, 0]));
    assert!(!valid_reply(&request.fields[2..], &[4, 3, 42, 0]));
    s.result = Some(WalkOutcome::Blocked { at: 10 });
    let repeat = s.report_request(s.result.unwrap()).unwrap();
    assert!(valid_reply(&repeat.fields[2..], &[4, 2, 10, 0, 1]));
}

#[test]
fn given_the_same_key_when_saving_then_embed_the_exact_issuing_journal() {
    let s = open(KEY).unwrap();
    let bytes = saved(&s);
    let mut journal = Vec::new();
    s.journal().save(&mut journal).unwrap();
    assert_eq!(storage::history(&s.source).unwrap(), journal);
    assert_eq!(storage::checked(&bytes[..]).unwrap(), bytes);
    assert_eq!(storage::steps(&bytes, &s.source), Ok(vec![]));
}

#[test]
fn given_a_changed_branch_when_opening_then_refuse_before_replay() {
    let bytes = saved(&open(KEY).unwrap());
    let other = open(ActionKey { branch: 88, ..KEY }).unwrap();
    assert_eq!(
        storage::steps(&bytes, &other.source),
        Err(WalkFailure::Origin)
    );
}

#[test]
fn given_steps_when_reading_then_preserve_high_words_and_every_kind() {
    let mut s = open(KEY).unwrap();
    s.steps = vec![
        Step::Advance {
            until: u64::MAX,
            stop: 1 << 32,
        },
        Step::Confirm(WalkOutcome::Arrived { at: 1 << 33 }),
        Step::Confirm(WalkOutcome::Blocked { at: 1 << 34 }),
        Step::Confirm(WalkOutcome::DoorLocked { at: 1 << 35 }),
    ];
    let bytes = saved(&s);
    assert_eq!(storage::steps(&bytes, &s.source).unwrap(), s.steps);
}

#[test]
fn given_storage_damage_when_opening_then_reject_size_truncation_and_corruption() {
    let s = open(KEY).unwrap();
    let mut bytes = saved(&s);
    assert_eq!(storage::checked(&bytes[..4]), Err(WalkFailure::Format));
    bytes[s.source.len()..s.source.len() + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(storage::steps(&bytes, &s.source), Err(WalkFailure::Format));
    assert_eq!(storage::checked(&bytes[..]), Err(WalkFailure::Format));
}

#[test]
fn given_another_private_state_when_issuing_then_reject_the_mixed_origin() {
    let plan = planning::tests::walk_fixture();
    let other = resident::wire::sample(7, 10, plan.hunger(), &[]);
    let request = WalkOrigin {
        key: KEY,
        journal: &journal::tests::fixture(),
        person: &other,
        plan: &plan,
    };
    assert!(matches!(
        WalkSession::issue(request),
        Err(WalkFailure::Origin)
    ));
}
