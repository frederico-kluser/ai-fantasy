//! Test host transport only. No host-side generation of world state.
use super::*;
use hermeneutic_schema::{
    batch::{DONE, Mode},
    rule::Rule,
};

fn plan(count: u32) -> Batch {
    Batch::new(Mode::Village, count, 128).unwrap()
}

fn reply() -> Vec<u8> {
    let mut frame = plan(1).frame(&[9; 96]).unwrap();
    frame[160..164].copy_from_slice(&DONE.to_le_bytes());
    frame[164..168].copy_from_slice(&128_u32.to_le_bytes());
    frame
}

#[test]
fn given_a_batch_when_sizing_then_the_cap_covers_every_guard() {
    let job = Job::Batch(plan(64));
    assert_eq!(job.grid(), 64);
    assert_eq!(job.block(), 128);
    assert_eq!(job.count(), 64);
    assert_eq!(job.size(), 16 * 1024 * 1024);
    assert_eq!(job.entry(), c"hc_village_v1");
}

#[test]
fn given_an_invalid_batch_when_admitting_then_no_request_is_formed() {
    assert_eq!(Batch::new(Mode::Village, 0, 64), Err(Invalid::Count));
    assert_eq!(Batch::new(Mode::Village, 65, 64), Err(Invalid::Count));
    assert_eq!(Batch::new(Mode::Village, u32::MAX, 64), Err(Invalid::Count));
    assert_eq!(Batch::new(Mode::Village, 1, 32), Err(Invalid::Block));
    assert_eq!(plan(1).frame(&[0; 97]), Err(Invalid::Command));
    assert_eq!(plan(2).frame(&[0; 96]), Err(Invalid::Command));
}

#[test]
fn given_a_legal_batch_when_decoding_then_the_shape_and_program_are_bound() {
    let job = Job::Batch(plan(12));
    let mut pipe = Vec::new();
    job.send(&mut pipe).unwrap();
    assert_eq!(Job::receive(&pipe[..]), Ok(job));
    pipe[16] = 255;
    assert_eq!(Job::receive(&pipe[..]), Err(Invalid::Command));
}

#[test]
fn given_an_untouched_row_when_confirming_then_missing_device_work_fails() {
    let frame = plan(1).frame(&[9; 96]).unwrap();
    assert_eq!(
        plan(1).validate(&frame, &[9; 96]),
        Err(Difference::Completion)
    );
    assert_eq!(plan(1).validate(&reply(), &[9; 96]), Ok(()));
    assert_eq!(
        plan(1).validate(&reply(), &[8; 96]),
        Err(Difference::Input(0))
    );
}

#[test]
fn given_an_untrusted_response_when_checking_the_extent_then_both_lengths_must_match() {
    assert_eq!(plan(1).validate(&reply(), &[9; 95]), Err(Difference::Size));
    assert_eq!(
        plan(1).validate(&reply()[4..], &[9; 96]),
        Err(Difference::Size)
    );
}

#[test]
fn given_a_changed_boundary_when_reading_then_the_first_bad_row_is_identified() {
    let mut frame = reply();
    frame[262143] ^= 1;
    assert_eq!(
        plan(1).validate(&frame, &[9; 96]),
        Err(Difference::Suffix(0))
    );
    frame[164] ^= 1;
    assert_eq!(
        plan(1).validate(&frame, &[9; 96]),
        Err(Difference::Owner(0))
    );
    frame[0] ^= 1;
    assert_eq!(
        plan(1).validate(&frame, &[9; 96]),
        Err(Difference::Prefix(0))
    );
}
#[test]
fn given_a_prior_world_when_validating_advance_then_each_row_includes_the_state() {
    let job = Job::Batch(Batch::new(Mode::Advance, 32, 256).unwrap());
    assert_eq!(job.size(), 16 * 1024 * 1024);
    assert_eq!(job.grid(), 32);
    assert_eq!(job.payload_size(), 32 * (262144 + 96));
    assert_eq!(job.entry(), c"hc_advance_v1");
    assert_eq!(Batch::new(Mode::Advance, 33, 256), Err(Invalid::Count));
    let mut wire = vec![];
    job.send(&mut wire).unwrap();
    assert_eq!(Job::receive(wire.as_slice()), Ok(job));
}
#[test]
fn given_a_history_header_when_sizing_then_keep_the_default_module_and_abi() {
    let batch = Batch::new(Mode::History, 4097, 256).unwrap();
    let job = Job::Batch(batch);
    assert_eq!(job.entry(), c"hc_history_v1");
    assert_eq!(job.grid(), 17);
    assert_eq!(job.payload_size(), 4097 * 1024);
    assert_eq!(job.image(), "history");
    assert_eq!(Job::Load.image(), "");
    assert!(Batch::new(Mode::History, 8193, 256).is_err());
}

#[test]
fn given_a_budget_batch_when_sizing_then_each_household_owns_its_workspace() {
    let job = Job::Batch(Batch::new(Mode::Budget, 128, 256).unwrap());
    assert_eq!(job.grid(), 128);
    assert_eq!(job.size(), 16 * 1024 * 1024);
    assert_eq!(job.entry(), c"hc_budget_v1");
    assert_eq!(Batch::new(Mode::Budget, 129, 64), Err(Invalid::Count));
}

fn pair(first: Rule, last: Rule) -> (Job, Vec<u8>) {
    let job = Job::Batch(Batch::new(Mode::History, 2, 128).unwrap());
    let mut input = vec![0; job.payload_size()];
    let second = Mode::History.inputs() * 4;
    input[..4].copy_from_slice(&(first as u32).to_le_bytes());
    input[second..second + 4].copy_from_slice(&(last as u32).to_le_bytes());
    (job, input)
}

#[test]
fn given_clock_rows_when_selecting_then_keep_the_original_wire_and_entry() {
    let (job, input) = pair(Rule::Timeline, Rule::Counter);
    let mut wire = vec![];
    job.send(&mut wire).unwrap();
    let decoded = Job::receive(wire.as_slice()).unwrap();
    assert_eq!(decoded.entry(), c"hc_history_v1");
    assert_eq!(decoded.image_for(&input), "clock");
    assert_eq!(decoded.image(), "history");
}

#[test]
fn given_a_final_non_clock_rule_when_selecting_then_keep_the_whole_history_batch() {
    let (job, input) = pair(Rule::Timeline, Rule::Calendar);
    assert_eq!(job.image_for(&input), "history");
}

#[test]
fn given_an_unknown_first_rule_when_selecting_then_keep_the_original_gpu_refusal_path() {
    let (job, mut input) = pair(Rule::Counter, Rule::Timeline);
    input[..4].fill(255);
    assert_eq!(job.image_for(&input), "history");
}

#[test]
fn given_incomplete_clock_rows_when_selecting_then_never_specialize_the_prefix() {
    let (job, input) = pair(Rule::Counter, Rule::Timeline);
    assert_eq!(job.image_for(&input[..input.len() - 1]), "history");
    assert_eq!(job.image_for(&[]), "history");
}

#[test]
fn given_a_non_history_batch_when_selecting_then_ignore_clock_shaped_tags() {
    let (job, input) = pair(Rule::Counter, Rule::Timeline);
    let other = Job::Batch(Batch::new(Mode::Archive, job.count(), 128).unwrap());
    assert_eq!(other.image_for(&input), "archive");
}

fn paired_image(rule: Rule) -> &'static str {
    let (job, payload) = pair(rule, rule);
    job.image_for(&payload)
}

#[test]
fn given_market_history_when_homogeneous_then_select_the_reviewed_image_for_each_tag() {
    assert_eq!(paired_image(Rule::Geography), "geography");
    assert_eq!(paired_image(Rule::Resident), "resident");
    assert_eq!(paired_image(Rule::Planning), "planning");
    assert_eq!(paired_image(Rule::Production), "production");
    assert_eq!(paired_image(Rule::Encounter), "encounter");
    assert_eq!(paired_image(Rule::Trade), "trade");
}

#[test]
fn given_market_history_when_the_last_tag_differs_then_keep_one_general_batch() {
    let (job, payload) = pair(Rule::Planning, Rule::Resident);
    assert_eq!(job.image_for(&payload), "history");
}

#[test]
fn given_market_history_when_a_clock_shares_a_batch_then_use_the_general_image() {
    let (job, payload) = pair(Rule::Timeline, Rule::Planning);
    assert_eq!(job.image_for(&payload), "history");
}

#[test]
fn given_market_history_when_the_tag_or_extent_is_invalid_then_avoid_specialization() {
    let (job, mut payload) = pair(Rule::Trade, Rule::Trade);
    assert_eq!(job.image_for(&payload[1..]), "history");
    payload[4..8].fill(255);
    assert_eq!(job.image_for(&payload), "history");
    payload[4..8].fill(0);
    payload[..4].fill(255);
    assert_eq!(job.image_for(&payload), "history");
}
