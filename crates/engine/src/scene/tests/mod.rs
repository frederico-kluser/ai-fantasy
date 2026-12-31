use super::*;
mod fixture;
use fixture::{recipe, script, vector};

#[test]
fn given_the_historical_recipe_when_recorded_then_the_request_matches_every_command() {
    let (q, _) = vector(2);
    let run = Run::start(&recipe(), &script()).unwrap();
    assert_eq!(run.call.rule(), Rule::Journal);
    assert_eq!(&run.call.fields[2..], &q[1..]);
}

#[test]
fn given_a_checkpoint_when_resuming_then_only_the_remaining_inputs_are_submitted() {
    let prior = recorded(0, &script()[..5]);
    let run = Run::resume(&prior, &script()[5..]).unwrap();
    assert_eq!(&run.call.fields[2..], &vector(1).0[1..]);
}

#[test]
fn given_an_oversize_script_when_requested_then_no_worker_is_needed() {
    let steps = [Input::Wait; 65];
    assert_eq!(Run::start(&recipe(), &steps).err(), Some(Failure::Capacity));
    assert!(Run::start(&recipe(), &steps[..64]).is_ok());
}

#[test]
fn given_an_oversize_family_when_encoded_then_no_partial_setup_is_returned() {
    let mut setup = recipe();
    setup.people = vec![Member::new(Archetype::Adventurer); 9];
    assert_eq!(setup.encode(), Err(Failure::Capacity));
}

#[test]
fn given_a_scene_with_cuts_when_decoded_then_the_opening_and_final_state_survive() {
    let s = recorded(2, &script());
    assert_eq!(s.len(), 12);
    assert_eq!(s.opening_draws().len(), 175);
    assert_eq!(s.opening_marker(), 0x28d0b477219273cd);
    assert_eq!(s.step(12).unwrap().ticks(), 11..13);
    assert_eq!(s.state().tick(), 13);
    assert_eq!(s.state().words().len(), 1368);
    assert_eq!(s.state().present(), 7);
}
#[test]
fn given_a_scene_with_cuts_when_addressing_steps_then_the_manual_turn_survives() {
    let s = recorded(2, &script());
    let acted = s.step(4).unwrap();
    assert_eq!(acted.route(), Route::Manual);
    assert_eq!(acted.ticks(), 0..1);
    assert_eq!(acted.draws().len(), 2);
    assert_eq!(acted.events().count(), 4);
    assert!(s.step(0).is_none());
    assert!(s.step(13).is_none());
}

fn recorded(i: usize, inputs: &[Input]) -> Session {
    let (_, data) = vector(i);
    Run::start(&recipe(), inputs)
        .unwrap()
        .confirmed(&data[1..])
        .unwrap()
}

#[test]
fn given_a_generation_lock_when_packed_then_the_fixed_axes_and_secrecy_are_preserved() {
    let mut s = recipe();
    s.bonds[0].locked = Some([[800; 8], [250; 8]]);
    s.bonds[0].events.push(Episode {
        event: Past::BrokenPromise,
        author: 1,
        secret: Some(true),
    });
    s.derived.push(([2, 0], [[33; 8], [71; 8]]));
    let data = s.encode().unwrap();
    assert_eq!(&data[44..52], &[800; 8]);
    assert_eq!(&data[52..60], &[250; 8]);
    assert_eq!(&data[60..64], &[1, 18, 1, 1]);
    assert_eq!(&data[69..72], &[1, 2, 0]);
    assert_eq!(&data[72..80], &[33; 8]);
}

#[test]
fn given_too_many_locked_associations_when_packing_then_the_shape_is_rejected() {
    let mut s = recipe();
    s.people[0].locked = Some(Draft {
        traits: [0; 10],
        aptitudes: [1; 3],
        weights: [2; 15],
        deficits: [3; 9],
        associations: vec![(Tag::Fire, -1000); 4],
    });
    assert_eq!(s.encode(), Err(Failure::Capacity));
}

#[test]
fn given_an_overlong_continuation_when_opened_then_the_prior_result_survives() {
    let s = recorded(2, &script());
    let before = s.clone();
    assert_eq!(Run::resume(&s, &[]).err(), Some(Failure::Format));
    assert_eq!(
        Run::resume(&s, &[Input::Wait; 65]).err(),
        Some(Failure::Capacity)
    );
    assert!(s == before);
}

#[test]
fn given_a_failed_command_when_reading_then_only_its_reason_is_visible() {
    let run = Run::start(&recipe(), &script()).unwrap();
    let mut wrong = vector(2).1;
    wrong[1] = u32::MAX;
    assert_eq!(run.confirmed(&wrong[1..]).err(), Some(Failure::Format));
    assert_eq!(run.confirmed(&[]).err(), Some(Failure::Format));
}

#[test]
fn given_extra_or_missing_state_words_when_reading_then_a_cut_cannot_be_published() {
    let mut body = vector(2).1;
    let run = Run::start(&recipe(), &script()).unwrap();
    assert_eq!(
        run.confirmed(&body[1..body.len() - 1]).err(),
        Some(Failure::Format)
    );
    body.push(0);
    assert_eq!(run.confirmed(&body[1..]).err(), Some(Failure::Format));
}

#[test]
fn given_different_log_versions_when_reading_then_unknown_codes_fail_closed() {
    let run = Run::start(&recipe(), &script()).unwrap();
    let mut body = vector(2).1;
    body[6] = 999;
    assert_eq!(run.confirmed(&body[1..]).err(), Some(Failure::Format));
}

#[test]
fn given_more_events_than_fit_when_reading_then_a_broken_line_is_refused() {
    let short = [0, 0, 0, 0, 0, 0, 1, 0, 0];
    assert_eq!(
        Step::read(vec![0].into(), &short).err(),
        Some(Failure::Format)
    );
    let strange = [0, 0, 0, 0, 0, 0, 1, 2, 999, 0, 0, 0];
    assert_eq!(
        Step::read(vec![0].into(), &strange).err(),
        Some(Failure::Format)
    );
}
#[test]
fn given_a_change_in_which_draw_was_forced_when_looking_up_steps_then_the_marker_changes() {
    let s = recorded(2, &script());
    let a = s.step(5).unwrap();
    let b = s.step(6).unwrap();
    assert!(a.waiting() && b.waiting());
    assert_eq!(b.ticks(), 1..1);
    assert_ne!(a.marker(), b.marker());
    assert_eq!(b.command(), [4, 1, 3, 1, 1]);
}
#[test]
fn given_sorted_catalogs_when_decoded_then_numeric_ids_preserve_native_names() {
    assert_eq!(Act::from_id(3).unwrap().name(), "TELL");
    assert_eq!(Day::from_id(6).unwrap().name(), "shaken");
    assert_eq!(Purpose::from_id(26).unwrap().name(), "START_CELL");
    assert_eq!(Archetype::from_id(16), None);
}
#[test]
fn given_a_manual_label_when_mapped_then_target_and_reference_are_independent() {
    let mut l = Label::new(Act::Tell, Tone::Playful, Topic::Secret(5));
    l.targets = Some(4);
    l.blamed = Some(2);
    l.is_false = true;
    assert_eq!(
        Input::Say(l).encode(),
        [5, 3, 2, 4, 4, 5, 5000, 1, 1, NONE, NONE, 2]
    );
    assert_eq!(
        Input::Force {
            selector: Selector::Sequence(17),
            outcome: 0
        }
        .encode(),
        [4, 0, 17, NONE, 0]
    );
}

mod campaign;
mod dialogue;
#[path = "archive.rs"]
mod persistence;
mod perspective;
