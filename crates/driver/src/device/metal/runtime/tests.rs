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
