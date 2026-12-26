//! Private recording identities and valid clock bounds in the meeting.
use super::*;

fn rejection_at(index: usize, value: u32) -> Check<Encounter> {
    let mut v = speech(0).1;
    v[index] = value;
    Encounter::read(v.into())
}
fn altered_step(offset: usize) -> Check<()> {
    let speech = speech(0).1;
    let mut r = Reader(&speech);
    assert_eq!(r.word().unwrap(), 2);
    r.block().unwrap();
    let mut step = r.block().unwrap().to_vec();
    let at = step.len() - offset;
    step[at] = 99;
    minutes::Minutes::default().append(&step)
}
#[test]
fn given_wrong_sequential_identifiers_when_delivering_then_reject_the_step() {
    assert_eq!(altered_step(25), Err(Failure::Format));
    assert_eq!(altered_step(10), Err(Failure::Format));
}
#[test]
fn given_a_reference_to_a_missing_fact_when_delivering_then_reject_the_step() {
    assert_eq!(altered_step(9), Err(Failure::Format));
}
#[test]
fn given_a_decision_outside_the_allowed_routes_when_reading_then_reject_the_encounter() {
    assert!(matches!(rejection_at(0, 3), Err(Failure::Format)));
    assert!(matches!(rejection_at(4, 5), Err(Failure::Format)));
    assert!(matches!(rejection_at(5, 3), Err(Failure::Format)));
    assert!(matches!(rejection_at(6, 3), Err(Failure::Format)));
}
#[test]
fn given_a_time_outside_the_meeting_when_reading_then_no_second_is_inferred() {
    let length = speech(0).1.len();
    assert!(matches!(rejection_at(length - 21, 0), Err(Failure::Format)));
    assert!(matches!(
        rejection_at(length - 11, 1333799),
        Err(Failure::Format)
    ));
    assert!(matches!(
        rejection_at(length - 11, 1333831),
        Err(Failure::Format)
    ));
}
#[test]
fn given_a_false_urgent_marker_when_reading_then_the_alternative_is_rejected() {
    let mut raw = speech(2).1;
    let n = raw.len();
    raw[n - 4] = 0;
    assert!(matches!(Encounter::read(raw.into()), Err(Failure::Format)));
}
#[test]
fn given_an_unprocessed_event_when_reading_then_the_record_is_incomplete() {
    let mut raw = speech(1).1;
    raw.pop();
    raw.extend([1, 0, 0, 0, 0, 0]);
    assert!(matches!(Encounter::read(raw.into()), Err(Failure::Format)));
}
