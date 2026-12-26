use super::*;

fn sample(f: &str, n: usize) -> (Vec<u32>, Vec<u32>) {
    let (a, b) = f.lines().nth(n).unwrap().split_once("=>").unwrap();
    let mut request = words(a);
    request.insert(1, (request.len() - 1) as u32);
    (request, words(b)[1..].to_vec())
}
fn words(s: &str) -> Vec<u32> {
    s.split_whitespace()
        .map(|x| x.parse::<i64>().unwrap() as u32)
        .collect()
}
fn vector(n: usize) -> (Vec<u32>, Vec<u32>) {
    sample(include_str!("../../../../../../eval/native/month.txt"), n)
}
fn speech(n: usize) -> (Vec<u32>, Vec<u32>) {
    let last = include_str!("../../../../../../eval/native/play.txt")
        .lines()
        .rev()
        .take(3)
        .collect::<Vec<_>>();
    sample(last[2 - n], 0)
}
fn calendar(n: usize) -> Calendar {
    Calendar::read(vector(n).1.into()).unwrap()
}
fn talk(n: usize) -> Encounter {
    Encounter::read(speech(n).1.into()).unwrap()
}
fn completed() -> Month {
    Month::join(
        &Trial::full(Plan::default()),
        calendar(17),
        vec![talk(1), talk(2)],
    )
    .unwrap()
}
fn early() -> Month {
    Month::join(&Trial::deadline(Plan::default()), calendar(48), vec![]).unwrap()
}
fn bytes(state: &Month) -> Vec<u8> {
    let mut v = Vec::new();
    state.save(&mut v).unwrap();
    v
}
#[test]
fn given_a_default_trial_when_packing_then_the_historical_recipe_matches() {
    assert_eq!(
        Trial::full(Plan::default()).call().unwrap().fields.as_ref(),
        vector(17).0
    );
}
#[test]
fn given_a_delayed_income_when_reading_the_cut_then_the_two_balances_do_not_hide_arrears() {
    let c = calendar(9);
    assert_eq!(c.deadline.balances, [0, 16]);
    assert_eq!(c.deadline.debt, 7);
    assert_eq!(c.deadline.arrears, 1);
    assert_eq!(c.deadline.pending, 1);
    assert_eq!(c.current.balances, [2, 14]);
    assert_eq!(c.current.debt, 0);
    assert_eq!(c.current.arrears, 1);
    assert_eq!(c.current.pending, 0);
}
#[test]
fn given_the_calendar_when_selecting_the_exchange_then_only_device_issued_commands_are_forwarded() {
    let rows = calendar(17);
    assert_eq!(rows.requests.len(), 2);
    assert_eq!(rows.requests[0].fields.as_ref(), speech(1).0);
    assert_eq!(rows.requests[1].fields.as_ref(), speech(2).0);
    assert_eq!(calendar(1).requests[0].fields.as_ref(), speech(0).0);
    assert!(calendar(33).requests.is_empty());
}
#[test]
fn given_a_continuation_when_replaying_then_balances_and_plan_survive_the_deadline() {
    let m = completed();
    assert_eq!(m.observations().len(), 34);
    assert_eq!(m.plans().len(), 61);
    assert_eq!(m.deadline().at, 1295999);
    assert_eq!(m.current().at, 2592000);
    assert_eq!(m.current().balances, [2, 14]);
}
#[test]
fn given_a_continuation_when_replaying_then_receivers_and_interruption_are_independent() {
    let m = completed();
    assert_eq!(m.occurrence().unwrap().at, 1333830);
    assert_eq!(m.occurrence().unwrap().news, 4);
    assert_eq!(m.interruption().unwrap().at, 1333807);
    assert_eq!(m.interruption().unwrap().news, 2);
    assert_eq!(m.next_choice().unwrap().outcome, 49);
    assert_eq!(m.next_choice().unwrap().word, 3830533849);
}
#[test]
fn given_a_fork_when_withholding_the_correction_then_only_the_shared_cut_is_forwarded() {
    let parent = completed();
    let branch = Trial::branch(&parent, false);
    assert_eq!(branch.call().unwrap().fields.as_ref(), vector(3).0);
    assert_eq!(parent.occurrence().unwrap().news, 4);
    let next = Month::join(&branch, calendar(3), vec![talk(0), talk(2)]).unwrap();
    assert_eq!(next.occurrence().unwrap().news, 2);
    assert_eq!(next.occurrence().unwrap().at, 1333815);
    assert_eq!(next.prefix(), parent.prefix());
}
#[test]
fn given_a_saved_deadline_when_resuming_then_the_exact_cut_becomes_a_gpu_replay_constraint() {
    let m = early();
    assert_eq!(m.observations().len(), 16);
    assert_eq!(m.plans().len(), 30);
    assert_eq!(m.prefix(), completed().prefix());
    assert_eq!(m.next_choice(), None);
    let raw = bytes(&m);
    assert_eq!(&raw[..8], b"HCM1LE\r\n");
    let trial = Trial::reopen(raw.as_slice()).unwrap();
    assert_eq!(trial.call().unwrap().fields.as_ref(), vector(19).0);
}
#[test]
fn given_a_full_archive_when_the_replay_differs_then_no_revision_is_delivered() {
    let trial = Trial::reopen(bytes(&completed()).as_slice()).unwrap();
    assert!(Month::join(&trial, calendar(17), vec![talk(1), talk(2)]).is_ok());
    assert!(Month::join(&trial, calendar(17), vec![talk(0), talk(2)]).is_err());
    assert!(Month::join(&trial, calendar(17), vec![talk(1)]).is_err());
}
#[test]
fn given_a_broken_archive_when_importing_then_damaged_lengths_and_bytes_are_rejected() {
    let mut saved = bytes(&completed());
    assert!(Trial::reopen(&saved[..saved.len() - 1]).is_err());
    saved[24] ^= 7;
    assert!(Trial::reopen(saved.as_slice()).is_err());
    saved[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Trial::reopen(saved.as_slice()).is_err());
}
#[test]
fn given_a_corrupt_reply_when_decoding_then_lengths_and_trailing_fields_are_rejected() {
    let mut v = vector(17).1;
    v[15] = u32::MAX;
    assert!(Calendar::read(v.into()).is_err());
    let mut w = speech(0).1;
    w.push(1);
    assert!(Encounter::read(w.into()).is_err());
    assert!(Calendar::read([1].into()).is_err());
    assert!(Encounter::read([1].into()).is_err());
}
#[test]
fn given_a_different_contract_when_joining_then_the_wrong_calendar_is_rejected() {
    let other = Plan {
        wage: 10,
        ..Plan::default()
    };
    assert!(Month::join(&Trial::deadline(other), calendar(48), vec![]).is_err());
    assert!(Month::join(&Trial::full(Plan::default()), calendar(48), vec![]).is_err());
    let mut t = Trial::branch(&completed(), true);
    t.prior = calendar(49).prefix().into();
    assert!(Month::join(&t, calendar(17), vec![talk(1), talk(2)]).is_err());
}
#[test]
fn given_a_failed_first_exchange_when_resolving_then_the_next_row_keeps_its_own_replies() {
    let t = Trial::full(Plan::default());
    let mut replies = [
        Err(Failure::Refused(crate::Refusal::Invalid)),
        Ok(talk(2)),
        Ok(talk(1)),
        Ok(talk(2)),
    ]
    .into_iter();
    assert!(control::resolve(&t, Ok(calendar(17)), &mut replies).is_err());
    let m = control::resolve(&t, Ok(calendar(17)), &mut replies).unwrap();
    assert_eq!(m.occurrence().unwrap().news, 4);
    assert!(replies.next().is_none());
}
#[test]
fn given_a_changed_recipe_with_a_new_checksum_when_loaded_then_the_header_must_still_match() {
    let mut body = completed().body();
    body[4] = 10;
    let mut v = Vec::new();
    archive::store(&mut v, b"HCM1LE\r\n", 3 * Mode::Play.values() + 32, body).unwrap();
    assert!(Trial::reopen(v.as_slice()).is_err());
}
#[test]
fn given_a_month_when_a_reader_fails_then_the_next_read_is_identical() {
    let m = completed();
    let original = bytes(&m);
    assert_eq!(m.save(&mut [0u8; 103][..]), Err(Failure::Io));
    assert_eq!(bytes(&m), original);
}

#[test]
fn given_an_interruption_when_observed_then_only_the_utterance_has_listeners() {
    let run = completed();
    let interrupted = run.interruption().unwrap();
    assert_eq!(interrupted.facts().len(), 2);
    assert_eq!(interrupted.facts()[0].at, 1333800);
    assert_eq!(interrupted.facts()[1].at, 1333807);
    assert_eq!(interrupted.facts()[1].author, None);
    assert_eq!(interrupted.notices()[0].resident, 0);
    assert_eq!(interrupted.notices()[1].resident, 1);
    assert_eq!(interrupted.notices()[1].fact, 0);
}
#[test]
fn given_a_completed_exchange_when_observed_then_both_facts_have_listeners() {
    let run = completed();
    let actual = run.occurrence().unwrap();
    assert_eq!(actual.facts().len(), 2);
    assert_eq!(actual.facts()[1].author, Some(0));
    assert_eq!(actual.notices().len(), 4);
    assert_eq!(actual.notices()[3].fact, 1);
}
#[test]
fn given_a_wrong_fact_count_or_role_when_reading_then_no_revision_is_created() {
    let mut raw = speech(0).1;
    let n = raw.len();
    raw[n - 9] = 77;
    assert!(Encounter::read(raw.into()).is_err());
    let trial = Trial::full(Plan::default());
    assert!(Month::join(&trial, calendar(17), vec![talk(2), talk(1)]).is_err());
    assert!(Month::join(&trial, calendar(17), vec![talk(0), talk(2)]).is_err());
}

mod archives;
mod notices;
