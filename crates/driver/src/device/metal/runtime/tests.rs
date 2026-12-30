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
fn given_a_memory_diagnostic_when_admitted_then_each_of_seven_blits_needs_a_fresh_grant() {
    use crate::device::metal::supervisor::stages;
    assert_eq!(
        stages(&2u32.to_le_bytes()),
        &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 5]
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
