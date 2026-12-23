//! Limits on re-encoded archives, even if their storage checksum matches.
use super::*;

fn restored(body: Vec<u32>) -> Check<Trial> {
    let mut v = Vec::new();
    archive::store(&mut v, b"HCM1LE\r\n", 3 * Mode::Play.values() + 32, body)?;
    Trial::reopen(v.as_slice())
}
fn altered(index: usize, value: u32) -> Check<Trial> {
    let mut body = completed().body();
    body[index] = value;
    restored(body)
}
#[test]
fn given_unassigned_option_bits_when_reopening_then_the_recipe_is_rejected() {
    assert!(matches!(altered(0, 32), Err(Failure::Format)));
}
#[test]
fn given_an_undirected_seed_when_reopening_a_directed_trial_then_the_alias_is_rejected() {
    assert!(matches!(altered(1, 99), Err(Failure::Format)));
    assert!(matches!(altered(2, 0), Err(Failure::Format)));
}
#[test]
fn given_a_price_outside_the_contract_when_reopening_then_the_recipe_is_rejected() {
    assert!(matches!(altered(3, 0), Err(Failure::Format)));
    assert!(matches!(altered(4, 10_001), Err(Failure::Format)));
}
#[test]
fn given_an_incomplete_speech_table_when_reopening_then_reject_the_whole_archive() {
    let m = completed();
    assert!(matches!(
        altered(6 + m.words().len(), 1),
        Err(Failure::Format)
    ));
    let mut body = m.body();
    body.pop();
    assert!(restored(body).is_err());
}
#[test]
fn given_extra_words_when_reopening_an_early_cut_then_never_ignore_an_extension() {
    let mut body = early().body();
    body.push(0);
    assert!(matches!(restored(body), Err(Failure::Format)));
}
#[test]
fn given_a_contract_substitution_in_the_second_half_when_reopening_then_reject_the_calendar() {
    let position = 6 + completed().prefix().len() + 16;
    assert!(matches!(altered(position, 42), Err(Failure::Format)));
}
#[test]
fn given_an_invalid_prefix_day_or_second_when_reopening_then_the_cut_is_rejected() {
    assert!(matches!(altered(6 + 1, 1296000), Err(Failure::Format)));
    assert!(matches!(altered(6 + 12, 16), Err(Failure::Format)));
    assert!(matches!(altered(6 + 13, 17), Err(Failure::Format)));
}
#[test]
fn given_an_invalid_suffix_day_or_second_when_reopening_then_the_cut_is_rejected() {
    let second = 6 + completed().prefix().len();
    assert!(matches!(altered(second + 1, 2592001), Err(Failure::Format)));
    assert!(matches!(altered(second + 12, 31), Err(Failure::Format)));
    assert!(matches!(altered(second + 13, 35), Err(Failure::Format)));
}
#[test]
fn given_an_invalid_decision_code_when_reopening_then_no_choice_is_invented() {
    assert!(matches!(altered(6 + 8, 2), Err(Failure::Format)));
    assert!(matches!(altered(6 + 9, 2), Err(Failure::Format)));
    assert!(matches!(altered(6 + 10, 3), Err(Failure::Format)));
    assert!(matches!(altered(6 + 11, 2), Err(Failure::Format)));
}
#[test]
fn given_an_inconsistent_frame_when_reopening_then_no_unchecked_slice_is_created() {
    assert!(matches!(altered(6, 2), Err(Failure::Format)));
    assert!(matches!(altered(6 + 15, 21), Err(Failure::Format)));
}
#[test]
fn given_a_complete_revision_when_observing_then_recipe_prefix_and_private_records_are_stable() {
    let m = completed();
    let before = bytes(&m);
    assert_eq!(m.plan(), Plan::default());
    assert_eq!(m.prefix(), early().words());
    assert_eq!(m.words(), vector(17).1);
    assert_eq!(m.occurrence().unwrap().state().present(), 3);
    assert!(!m.occurrence().unwrap().interrupted());
    assert!(m.interruption().unwrap().interrupted());
    assert_eq!(m.interruption().unwrap().state().present(), 3);
    assert_eq!(bytes(&m), before);
}
