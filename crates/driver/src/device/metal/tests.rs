use super::{Error, counter::Frame};
const INPUT: [[u32; 6]; 2] = [[1, 2, 3, 4, 5, u32::MAX], [0; 6]];

fn reply() -> Vec<u8> {
    let mut bytes = Frame::new(&INPUT, 64).unwrap().bytes;
    bytes[88..108].copy_from_slice(
        [7u32, 8, 9, 10, 0x8000_0040]
            .map(u32::to_le_bytes)
            .as_flattened(),
    );
    bytes[132..152].copy_from_slice(
        [11u32, 12, 13, 14, 0x8001_0040]
            .map(u32::to_le_bytes)
            .as_flattened(),
    );
    bytes
}

#[test]
fn given_valid_owners_when_decoding_then_results_retain_request_order() {
    let frame = Frame::new(&INPUT, 64).unwrap();
    assert_eq!(
        frame.read(&reply()),
        Ok(vec![[7, 8, 9, 10], [11, 12, 13, 14]])
    );
}

#[test]
fn given_unfinished_tail_when_reading_then_no_rows_escape() {
    let frame = Frame::new(&INPUT, 64).unwrap();
    let mut bytes = reply();
    bytes[148..152].fill(0);
    assert_eq!(frame.read(&bytes), Err(Error::Verification));
}

#[test]
fn given_modified_counter_when_reading_then_reject_reply() {
    let frame = Frame::new(&INPUT, 64).unwrap();
    let mut bytes = reply();
    bytes[87] ^= 1;
    assert_eq!(frame.read(&bytes), Err(Error::Verification));
}

#[test]
fn given_damaged_sentinel_when_reading_then_reject_reply() {
    let frame = Frame::new(&INPUT, 64).unwrap();
    let mut bytes = reply();
    bytes[152] ^= 1;
    assert_eq!(frame.read(&bytes), Err(Error::Verification));
    assert_eq!(frame.read(&bytes[..151]), Err(Error::Verification));
}

#[test]
fn given_invalid_geometry_when_packing_then_refuse_before_submission() {
    assert!(matches!(Frame::new(&INPUT, 63), Err(Error::Input)));
    assert!(matches!(Frame::new(&[], 64), Err(Error::Input)));
    assert!(matches!(
        Frame::new(&[[0; 6]; 1026], 256),
        Err(Error::Input)
    ));
}

#[test]
fn given_foreign_job_when_decoding_then_no_gpu_is_opened() {
    assert_eq!(super::request([0, 1, 64]), Err(Error::Input));
    assert_eq!(super::request([1, 0, 64]), Err(Error::Input));
    assert_eq!(super::request([2, 1, 64]), Err(Error::Input));
    assert_eq!(super::request([3, 1026, 64]), Err(Error::Input));
    assert_eq!(super::request([3, 1025, 128]), Ok(1025 * 24));
}

#[cfg(target_os = "macos")]
#[test]
fn given_a_busy_supervisor_when_starting_then_refuse_a_second_worker() {
    let gate = super::supervisor::gate().unwrap();
    assert!(matches!(super::supervisor::gate(), Err(Error::Budget)));
    drop(gate);
    assert!(super::supervisor::gate().is_ok());
}

#[cfg(target_os = "macos")]
#[test]
fn given_a_dead_or_wrong_parent_when_checking_a_permit_then_abort_before_device_work() {
    assert_eq!(super::worker::validate(1, [1, 0], 11), Err(Error::Dispatch));
    assert_eq!(
        super::worker::validate(2, [1, 11], 11),
        Err(Error::Dispatch)
    );
    assert_eq!(super::worker::validate(2, [2, 11], 11), Ok(()));
}
