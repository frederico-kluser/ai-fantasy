//! Host-only scenarios. The worker compares every byte of the request
//! before replaying a recorded response. No timings here describe a GPU.
use super::tape::{Frame, Tape};
use crate::{Refusal, Rule, scene::*};
use month::{Plan, Trial};
use story::{recipe, script};

fn journal(i: usize) -> Frame {
    Frame::sample(Rule::Journal, i)
}
fn session_blob(s: &Session) -> Vec<u8> {
    let mut v = Vec::new();
    s.save(&mut v).unwrap();
    v
}
#[test]
fn given_a_historical_session_when_reopening_and_forking_then_every_input_and_reply_agrees() {
    let tape = Tape::new(&[&[journal(2)], &[journal(2)], &[journal(0)], &[journal(1)]]);
    let g = &tape.gpu;
    let original = g
        .scene(Run::start(&recipe(), &script()).unwrap(), 64)
        .unwrap();
    let bytes = session_blob(&original);
    let source = g.reopen_scene(bytes.as_slice(), 64).unwrap();
    assert_eq!(session_blob(&source), bytes);
    let cut = g.fork_scene(&source, 5, 64).unwrap();
    let run = Run::resume(&cut, &script()[5..]).unwrap();
    let after = g.scene(run, 64).unwrap();
    assert_eq!(session_blob(&after), bytes);
    assert_eq!(session_blob(&original), bytes);
    assert_eq!(cut.len(), 5);
    assert!(tape.finished());
}
#[test]
fn given_a_private_replay_when_requesting_two_readers_then_order_and_secrecy_are_preserved() {
    let tape = Tape::new(&[
        &[journal(3)],
        &[
            Frame::sample(Rule::Witness, 4),
            Frame::sample(Rule::Witness, 6),
        ],
    ]);
    let g = &tape.gpu;
    let opening = g.scene(Run::start(&recipe(), &[]).unwrap(), 64).unwrap();
    let views = g.perspectives(&opening, &script(), &[1, 7], 64).unwrap();
    assert_eq!(views[0].observer, 1);
    assert_eq!(views[0].steps[3].perceived.as_ref().unwrap().fact, 1);
    assert_eq!(views[1].observer, 7);
    assert!(views[1].steps.iter().all(|step| step.perceived.is_none()));
    assert!(opening.is_empty());
    assert!(tape.finished());
}
#[test]
fn given_a_campaign_when_selecting_two_members_then_the_original_scene_remains_unchanged() {
    let tape = Tape::new(&[
        &[journal(2)],
        &[Frame::sample(Rule::Adjourn, 0)],
        &[Frame::sample(Rule::Series, 0)],
    ]);
    let g = &tape.gpu;
    let source = g
        .scene(Run::start(&recipe(), &script()).unwrap(), 64)
        .unwrap();
    let campaign = g.adjourn(&source, 24, &[5], 64).unwrap();
    let mut venue = Venue::new(Place::Home, Weather::Clear, 42);
    venue.manual = false;
    let next = Reunion::new(97, venue, 5);
    let run = Run::recast(&campaign, &next, &[Input::Wait; 3]).unwrap();
    let scene = g.scene(run, 64).unwrap();
    assert_eq!(scene.state().present(), 5);
    assert_eq!(scene.state().absent(), 2);
    assert_eq!(source.state().present(), 7);
    assert_eq!(campaign.members(), 7);
    assert!(tape.finished());
}
#[test]
fn given_independent_scripts_when_one_refuses_then_only_its_own_row_is_lost() {
    let tape = Tape::new(&[&[journal(2).replace(&[6]), journal(0)]]);
    let a = Run::start(&recipe(), &script()).unwrap();
    let b = Run::start(&recipe(), &script()[..5]).unwrap();
    let out = tape.gpu.record(&[a, b], 64).unwrap();
    assert_eq!(
        out.sessions[0].as_ref().err(),
        Some(&Failure::Refused(Refusal::Denied))
    );
    assert_eq!(out.sessions[1].as_ref().unwrap().len(), 5);
    assert!(tape.finished());
}
#[test]
fn given_an_incomplete_journal_when_the_worker_claims_success_then_the_batch_is_invalid() {
    let tape = Tape::new(&[&[journal(0), journal(2).replace(&[0, 1])]]);
    let a = Run::start(&recipe(), &script()[..5]).unwrap();
    let b = Run::start(&recipe(), &script()).unwrap();
    assert_eq!(tape.gpu.record(&[a, b], 64).err(), Some(Failure::Format));
    assert!(tape.finished());
}
#[test]
fn given_a_day_fifteen_request_when_ending_the_batch_then_no_exchange_is_sent() {
    let tape = Tape::new(&[&[Frame::sample(Rule::Month, 48)]]);
    let plan = Plan {
        correction: false,
        ..Plan::default()
    };
    let batch = tape.gpu.months(&[Trial::deadline(plan)], 64).unwrap();
    assert_eq!(batch.timings.len(), 1);
    let month = batch.months[0].as_ref().unwrap();
    assert_eq!(month.current().days, 15);
    assert!(month.occurrence().is_none());
    assert!(tape.finished());
}
#[test]
fn given_one_invalid_contract_when_simulating_then_forward_only_device_issued_exchanges() {
    let tape = Tape::new(&[
        &[
            Frame::sample(Rule::Month, 70),
            Frame::sample(Rule::Month, 17),
        ],
        &[
            Frame::sample(Rule::Confer, 48),
            Frame::sample(Rule::Confer, 49),
        ],
    ]);
    let bad = Plan {
        rent: 0,
        late: true,
        ..Plan::default()
    };
    let requests = [Trial::full(bad), Trial::full(Plan::default())];
    let batch = tape.gpu.months(&requests, 64).unwrap();
    assert_eq!(batch.timings.len(), 2);
    assert_eq!(
        batch.months[0].as_ref().err(),
        Some(&Failure::Refused(Refusal::Range))
    );
    let month = batch.months[1].as_ref().unwrap();
    assert_eq!(month.current().days, 30);
    assert_eq!(month.occurrence().unwrap().notices().len(), 4);
    assert!(month.interruption().unwrap().interrupted());
    assert!(tape.finished());
}
