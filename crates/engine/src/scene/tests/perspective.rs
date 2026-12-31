use super::fixture::words;
use super::*;

pub(super) fn view(observer: u8, count: usize) -> Vec<u32> {
    let raw = include_str!("../../../../../eval/native/play.txt");
    let prefix = format!("137 {observer} {count} ");
    let line = raw.lines().find(|s| s.starts_with(&prefix)).unwrap();
    words(line.split_once("=>").unwrap().1)
}

#[test]
fn given_a_private_report_when_viewed_then_only_the_two_recipients_observe_it() {
    let a = Perspective::read(0, 1, &view(0, 1)[1..]).unwrap();
    let b = Perspective::read(1, 1, &view(1, 1)[1..]).unwrap();
    let c = Perspective::read(2, 1, &view(2, 1)[1..]).unwrap();
    assert!(a.steps[0].perceived.is_none());
    let observed = b.steps[0].perceived.as_ref().unwrap();
    assert_eq!(observed.fact, 2);
    assert_eq!(observed.report.as_ref().unwrap().episode, 1);
    assert!(observed.report.as_ref().unwrap().accepted);
    assert_eq!(observed.report.as_ref().unwrap().heard_at.as_ref(), [2]);
    assert_eq!(
        c.steps[0].perceived.as_ref().unwrap().tone,
        Some(Tone::Neutral)
    );
}
#[test]
fn given_a_bystander_when_reading_the_trace_then_no_other_choice_is_available() {
    let absent = Perspective::read(7, 12, &view(7, 12)[1..]).unwrap();
    assert_eq!(absent.steps.len(), 12);
    assert_eq!(absent.steps[11].tick, 11);
    assert!(
        absent
            .steps
            .iter()
            .all(|x| x.turn.is_none() && x.choice.is_none() && x.perceived.is_none())
    );
}
#[test]
fn given_a_historical_trace_when_decoding_then_only_the_owner_can_read_it() {
    let data = view(1, 12);
    let p = Perspective::read(1, 12, &data[1..]).unwrap();
    assert_eq!(p.observer, 1);
    assert_eq!(p.steps[0].turn.unwrap()[0], 1);
    assert_eq!(p.steps[3].perceived.as_ref().unwrap().fact, 1);
    assert_eq!(
        Perspective::read(2, 12, &data[1..]).err(),
        Some(Failure::Format)
    );
    assert_eq!(
        Perspective::read(1, 12, &data[1..data.len() - 1]).err(),
        Some(Failure::Format)
    );
}
#[test]
fn given_a_decision_when_projected_then_the_explanation_is_local_to_its_owner() {
    let view = Perspective::read(0, 24, &view(0, 24)[1..]).unwrap();
    let mine = view
        .steps
        .iter()
        .filter_map(|x| x.choice.as_ref())
        .next()
        .unwrap();
    assert_eq!(mine[0], 0);
    assert!(mine.len() > 39);
}
#[test]
fn given_a_foreign_action_or_perception_when_checked_then_no_partial_view_escapes() {
    let mut report = view(1, 1);
    report[7] = 2;
    assert_eq!(
        Perspective::read(1, 1, &report[1..]).err(),
        Some(Failure::Format)
    );
    let mut action = view(0, 24);
    action.push(17);
    assert_eq!(
        Perspective::read(0, 24, &action[1..]).err(),
        Some(Failure::Format)
    );
}
