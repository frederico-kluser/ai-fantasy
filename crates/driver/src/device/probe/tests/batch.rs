//! Test host transport only. No host-side generation of world state.
use super::*;
use hermeneutic_schema::batch::{DONE, Mode};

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
fn given_independent_history_requests_when_submitted_then_use_only_the_history_image() {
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
