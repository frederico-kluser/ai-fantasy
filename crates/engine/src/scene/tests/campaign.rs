use super::fixture::words;
use super::*;

fn reference(f: &str, tag: &str, n: usize) -> (Vec<u32>, Vec<u32>) {
    let (input, output) = f
        .lines()
        .filter(|line| line.starts_with(tag))
        .nth(n)
        .unwrap()
        .split_once("=>")
        .unwrap();
    (words(input), words(output))
}
fn campaign() -> Campaign {
    let (_, data) = reference(
        include_str!("../../../../../eval/native/interval.txt"),
        "145 ",
        0,
    );
    Campaign::read(data[1..].into()).unwrap()
}
fn setup() -> Reunion {
    let mut stage = Venue::new(Place::Home, Weather::Clear, 42);
    stage.manual = false;
    Reunion::new(97, stage, 5)
}
fn episode(n: usize) -> (Vec<u32>, Vec<u32>) {
    reference(
        include_str!("../../../../../eval/native/play.txt"),
        "147 ",
        n,
    )
}
fn again() -> Session {
    let r = Run::recast(&campaign(), &setup(), &[Input::Wait; 3]).unwrap();
    r.confirmed(&episode(0).1[1..]).unwrap()
}
#[test]
fn given_a_closed_session_when_requesting_a_gap_then_the_private_cast_is_preserved() {
    let s = recorded(2, &script());
    let q = reference(
        include_str!("../../../../../eval/native/interval.txt"),
        "145 ",
        0,
    )
    .0;
    let input = s.gap(24, &[5]).unwrap();
    assert_eq!(input.rule(), Rule::Adjourn);
    assert_eq!(&input.fields[2..], &q[1..]);
}
#[test]
fn given_a_campaign_when_selecting_two_members_then_the_journal_starts_with_recast() {
    let r = Run::recast(&campaign(), &setup(), &[Input::Wait; 3]).unwrap();
    assert_eq!(r.call.rule(), Rule::Series);
    assert_eq!(&r.call.fields[2..], &episode(0).0[1..]);
}
#[test]
fn given_an_absent_member_when_a_slice_ends_then_the_next_gap_has_both_groups() {
    let s = again();
    assert_eq!(s.state().present(), 5);
    assert_eq!(s.state().absent(), 2);
    let q = reference(
        include_str!("../../../../../eval/native/interval.txt"),
        "145 ",
        1,
    )
    .0;
    assert_eq!(&s.gap(12, &[]).unwrap().fields[2..], &q[1..]);
}
#[test]
fn given_a_new_slice_when_reopened_then_the_same_campaign_and_inputs_are_used() {
    let s = again();
    let mut bytes = Vec::new();
    s.save(&mut bytes).unwrap();
    let saved = archive::read(&bytes[..]).unwrap();
    let r = saved.log.next(None, 3).unwrap();
    assert_eq!(r.call.rule(), Rule::Series);
    assert_eq!(&r.call.fields[2..], &episode(0).0[1..]);
    let reopened = r.confirmed(&episode(0).1[1..]).unwrap();
    assert!(reopened == s);
}
#[test]
fn given_a_new_slice_when_reopening_only_its_start_then_the_campaign_is_not_generated_again() {
    let r = Run::recast(&campaign(), &setup(), &[]).unwrap();
    let s = r.confirmed(&episode(1).1[1..]).unwrap();
    assert_eq!(s.len(), 0);
    assert_eq!(s.state().absent(), 2);
    let resume = Run::resume(&s, &[Input::Wait]).unwrap();
    assert_eq!(resume.call.rule(), Rule::Journal);
    assert_eq!(resume.call.fields[2], 1);
}
#[test]
fn given_a_gap_with_too_many_groups_when_packed_then_no_partial_request_is_created() {
    let s = again();
    assert_eq!(s.gap(1, &[1; 257]).err(), Some(Failure::Capacity));
}
#[test]
fn given_a_truncated_campaign_when_decoded_then_no_setup_can_use_it() {
    assert_eq!(
        Campaign::read(Arc::from([11, 1, 0])).err(),
        Some(Failure::Format)
    );
}
#[test]
fn given_a_damaged_campaign_identity_when_packed_then_the_original_seed_cannot_be_replaced() {
    let s = again();
    let mut recipe = s.log.recipe.to_vec();
    recipe[0] = 99;
    assert_eq!(
        Run::prepare(recipe.into(), None, vec![]).err(),
        Some(Failure::Format)
    );
}
