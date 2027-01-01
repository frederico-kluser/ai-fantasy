//! No hardware access. Validate the boundaries before making any Metal call.
use super::*;

#[test]
fn given_guarded_rows_when_shaped_then_only_exactly_sized_frames_can_be_launched() {
    assert_eq!(shape(c"hc_dispatch_v1", 16528, 1025, 256), Ok(()));
    assert_eq!(
        shape(c"hc_dispatch_v1", 16527, 1025, 256),
        Err(Error::Input)
    );
    assert_eq!(
        shape(c"hc_dispatch_v1", 16544, 1026, 256),
        Err(Error::Input)
    );
    assert_eq!(shape(c"hc_draws_v1", 172, 1, 64), Ok(()));
    assert_eq!(shape(c"hc_draws_v1", 171, 1, 64), Err(Error::Input));
}

#[test]
fn given_invalid_geometry_when_shaped_then_the_device_is_never_opened() {
    assert_eq!(shape(c"hc_dispatch_v1", 128, 0, 64), Err(Error::Input));
    assert_eq!(shape(c"hc_dispatch_v1", 144, 1, 32), Err(Error::Input));
    assert_eq!(shape(c"unreviewed", 144, 1, 64), Err(Error::Input));
    assert_eq!(
        shape(c"hc_draws_v1", 16_777_252, 381_298, 64),
        Err(Error::Input)
    );
}

#[test]
fn given_a_live_device_when_priced_then_room_and_buffer_limits_must_both_hold() {
    let gib = 1 << 30;
    assert_eq!(budget(4096, 4096, 4 * gib, 2 * gib - 4096), Ok(()));
    assert_eq!(budget(4096, 4095, 4 * gib, 0), Err(Error::Budget));
    assert_eq!(
        budget(4096, 4096, 4 * gib, 2 * gib - 4095),
        Err(Error::Budget)
    );
    assert_eq!(budget(4096, 4096, u64::MAX, u64::MAX), Err(Error::Budget));
}

#[test]
fn given_a_command_when_polled_then_only_timely_success_permits_a_readback() {
    let fast = Duration::from_millis(1);
    assert_eq!(completed(3, fast), Ok(false));
    assert_eq!(completed(4, fast), Ok(true));
    assert_eq!(completed(5, fast), Err(Error::Dispatch));
    assert_eq!(
        completed(4, Duration::from_millis(101)),
        Err(Error::Timeout)
    );
}

#[test]
fn given_a_relocated_root_when_read_back_then_only_the_body_can_leave_the_runtime() {
    let mut frame = [0; 8];
    let data = [1, 2, 3, 4, 5, 6, 7, 8];
    assert_eq!(
        readback(&mut frame, &data, &[1, 2, 3, 0]),
        Err(Error::Verification)
    );
    assert_eq!(frame, [0; 8]);
    readback(&mut frame, &data, &[1, 2, 3, 4]).unwrap();
    assert_eq!(frame, [0, 0, 0, 0, 5, 6, 7, 8]);
}

#[test]
fn given_an_unavailable_budget_when_admitting_then_even_pipeline_creation_is_refused() {
    assert_eq!(budget(0, 0, 4 << 30, 0), Err(Error::Budget));
    assert_eq!(budget(0, 1 << 20, 0, 0), Err(Error::Budget));
}

#[test]
fn given_a_short_memory_frame_when_requested_then_the_command_is_refused_before_loading() {
    let mut frame = [0; ROOT];
    assert_eq!(
        run(&[], c"hc_memory_v1", &mut frame, memory::ROWS, 64),
        Err(Error::Input)
    );
    assert_eq!(
        shape(c"hc_memory_v1", memory::BYTES, memory::ROWS, 64),
        Ok(())
    );
}

#[test]
fn given_a_readback_in_flight_when_reusing_its_slot_or_replacing_its_source_then_blit_is_refused() {
    use super::copies::{Action::*, Flights};
    let mut flights = Flights::default();
    assert_eq!(flights.start(0, Download(1)), Err(Error::Dispatch));
    flights.start(1, Upload).unwrap();
    assert_eq!(flights.start(0, Download(1)), Err(Error::Dispatch));
    flights.finish(1).unwrap();
    flights.start(0, Download(1)).unwrap();
    assert_eq!(flights.start(0, Upload), Err(Error::Dispatch));
    assert_eq!(flights.start(1, Upload), Err(Error::Dispatch));
    assert_eq!(flights.read(0), Err(Error::Dispatch));
    flights.start(2, Upload).unwrap();
    flights.finish(2).unwrap();
    flights.finish(0).unwrap();
    assert_eq!(flights.read(0), Ok(()));
    assert_eq!(flights.finish(0), Err(Error::Dispatch));
    assert_eq!(flights.start(3, Upload), Err(Error::Dispatch));
}

#[test]
fn given_a_memory_diagnostic_when_admitted_then_index_both_steps_and_copies_have_grants() {
    use crate::device::metal::supervisor::stages;
    assert_eq!(
        stages(&2u32.to_le_bytes()),
        &[1, 2, 14, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 5]
    );
    assert_eq!(stages(&1u32.to_le_bytes()), &[1, 2, 3, 5]);
}

#[test]
fn given_a_history_batch_when_shaped_then_only_complete_guarded_frames_pass() {
    assert_eq!(shape(c"hc_history_v1", 2048 * 1025, 1025, 64), Ok(()));
    assert_eq!(shape(c"hc_history_v1", 2047, 1, 256), Err(Error::Input));
    assert_eq!(
        shape(c"hc_history_v1", 2048 * 1026, 1026, 128),
        Err(Error::Input)
    );
}

#[test]
fn given_a_publication_request_when_admitted_then_only_one_lane_may_own_the_root() {
    use crate::device::metal::request;
    assert_eq!(request([5, 1, 64]), Ok(0));
    assert_eq!(request([5, 2, 64]), Err(Error::Input));
    assert_eq!(request([5, 1, 63]), Err(Error::Input));
}

#[test]
fn given_a_second_command_when_preparing_then_only_the_operation_and_arguments_change() {
    let mut frame = [0x81; 256];
    publication::prepare(&mut frame, [3, 7, 9, 13]).unwrap();
    assert_eq!(frame[..8], [0x81; 8]);
    assert_eq!(frame[8..12], 3u32.to_le_bytes());
    assert_eq!(frame[12..20], [0x81; 8]);
    assert_eq!(
        frame[20..32],
        *[7u32, 9, 13].map(u32::to_le_bytes).as_flattened()
    );
    assert_eq!(frame[32..], [0x81; 224]);
}

#[test]
fn given_a_truncated_frame_when_submission_is_requested_then_nothing_changes() {
    let mut frame = [0x5d; 255];
    assert_eq!(publication::prepare(&mut frame, [1; 4]), Err(Error::Input));
    assert_eq!(frame, [0x5d; 255]);
}

#[test]
fn given_a_publication_sequence_when_a_command_is_missing_then_no_partial_reply_is_accepted() {
    assert_eq!(
        publication::verify(128, &[0; 256]),
        Err(Error::Verification)
    );
}

#[test]
fn given_versioned_publication_when_observing_events_then_every_operation_requires_a_distinct_grant()
 {
    use crate::device::metal::supervisor::stages;
    let tags = stages(&5u32.to_le_bytes());
    assert_eq!(&tags[..2], &[1, 2]);
    assert_eq!(tags[2..66], (20..84).collect::<Vec<_>>());
    assert_eq!(&tags[66..], &[5]);
}

#[test]
fn given_a_forged_full_size_sequence_when_rechecked_then_verification_fails() {
    assert_eq!(
        publication::verify(128, &[0; publication::BYTES]),
        Err(Error::Verification)
    );
}

#[test]
fn given_capacity_diagnostics_when_decoding_then_reject_unlisted_trials() {
    use crate::device::metal::request;
    assert_eq!(request([6, 1, 64]), Ok(0));
    assert_eq!(request([6, 10, 256]), Ok(0));
    assert_eq!(request([6, 0, 64]), Err(Error::Input));
    assert_eq!(request([6, 11, 64]), Err(Error::Input));
    assert_eq!(request([6, 1, 65]), Err(Error::Input));
}

#[test]
fn given_a_count_overflow_when_the_worker_demands_emission_then_no_grant_exists() {
    use crate::device::metal::supervisor::stages;
    let sequence = |case| stages([6u32, case, 64].map(u32::to_le_bytes).as_flattened());
    assert_eq!(sequence(1), [1, 2, 15, 16, 5]);
    assert_eq!(sequence(3), [1, 2, 15, 5]);
    assert_eq!(sequence(4), [1, 2, 15, 16, 5]);
    assert_eq!(sequence(5), [1, 2, 5]);
    assert_eq!(sequence(7), [1, 2, 5]);
    assert_eq!(sequence(8), [1, 2, 15, 5]);
    assert_eq!(sequence(9), [1, 2, 15, 5]);
    assert_eq!(sequence(10), [1, 2, 15, 5]);
}

#[test]
fn given_an_injected_allocation_failure_when_acknowledging_then_only_its_own_error_counts() {
    let trial = capacity::Trial::new(5, 128).unwrap();
    let valid = [1u32, 512, 0].map(u32::to_le_bytes);
    assert!(trial.verify(valid.as_flattened()).is_ok());
    assert!(trial.verify(&[0; 12]).is_err());
    assert!(trial.verify(&[0; 524]).is_err());
    assert!(
        capacity::Trial::new(6, 128)
            .unwrap()
            .verify(valid.as_flattened())
            .is_err()
    );
}

#[test]
fn given_an_impossible_physical_reservation_when_allocating_then_the_backend_is_never_called() {
    let trial = capacity::Trial::new(5, 64).unwrap();
    let called = std::cell::Cell::new(false);
    let allocation = trial.allocate(|| {
        called.set(true);
        Ok(())
    });
    assert_eq!(allocation, Ok(None));
    assert!(!called.get());
}

#[test]
fn given_a_platform_failure_when_replaying_a_trial_then_it_never_counts_as_injected() {
    let trial = capacity::Trial::new(8, 128).unwrap();
    assert_eq!(
        trial.allocate::<()>(|| Err(Error::Pressure)),
        Err(Error::Pressure)
    );
    assert_eq!(trial.available(64), Some(256));
    assert_eq!(
        capacity::Trial::new(9, 128).unwrap().available(64),
        Some(255)
    );
    assert_eq!(capacity::Trial::new(10, 128).unwrap().available(64), None);
}

#[test]
fn given_a_requested_shader_audit_when_the_pipeline_is_uninstrumented_then_reject_the_run() {
    assert_eq!(ffi::validation(None), Err(Error::Pipeline));
    assert_eq!(ffi::validation(Some(0)), Err(Error::Pipeline));
    assert_eq!(ffi::validation(Some(2)), Err(Error::Pipeline));
    assert_eq!(ffi::validation(Some(-1)), Err(Error::Pipeline));
    assert_eq!(ffi::validation(Some(1)), Ok(()));
}

#[test]
fn given_cooperative_villages_when_sizing_then_distinguish_foundation_and_continuation() {
    assert_eq!(shape(c"hc_village_v1", 524_288, 2, 128), Ok(()));
    assert_eq!(shape(c"hc_advance_v1", 524_288, 1, 256), Ok(()));
    assert_eq!(shape(c"hc_village_v1", 524_287, 2, 128), Err(Error::Input));
    assert_eq!(shape(c"hc_advance_v1", 524_288, 2, 64), Err(Error::Input));
}

#[test]
fn given_short_batches_when_dispatching_then_only_villages_use_one_group_per_row() {
    assert_eq!(Grid::new(c"hc_village_v1").groups(3, 64), 3);
    assert_eq!(Grid::new(c"hc_advance_v1").groups(2, 256), 2);
    assert_eq!(Grid::new(c"hc_history_v1").groups(3, 64), 1);
    assert_eq!(Grid::new(c"hc_memory_v1").groups(257, 128), 3);
}

#[test]
fn given_society_pages_when_shaped_then_require_an_exact_scalar_grid() {
    let entry = c"hc_society_v1";
    assert_eq!(shape(entry, 12_288 * 1025, 1025, 256), Ok(()));
    assert_eq!(shape(entry, 12_288 * 1026, 1026, 256), Err(Error::Input));
    assert_eq!(shape(entry, 12_287, 1, 64), Err(Error::Input));
    assert_eq!(Grid::new(entry).groups(129, 128), 2);
}
