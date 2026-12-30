//! Independent host oracles and fixed-size negative controls.

use super::*;
use hermeneutic_schema::probe::LAYOUT;

mod batch;

fn plan(n: u32) -> Plan {
    Plan::new(n, 64, Pattern::Mixed).unwrap()
}

#[test]
fn given_the_shared_catalog_when_compiled_for_the_host_then_the_declared_layout_matches() {
    assert_eq!(LAYOUT, CANONICAL);
    assert_eq!(LAYOUT[3], 32);
    assert_eq!(LAYOUT[4], 8);
    assert_eq!(LAYOUT[24], 2368);
}

#[test]
fn given_zero_records_when_planned_then_no_device_bytes_are_needed() {
    assert!(plan(0).input().is_empty());
    assert!(plan(0).verify(&[]).is_ok());
}

#[test]
fn given_one_too_many_when_planned_then_the_size_cannot_change_the_frame() {
    assert_eq!(Plan::new(34, 64, Pattern::Zero), Err(Invalid::Count));
    assert_eq!(Plan::new(u32::MAX, 64, Pattern::Max), Err(Invalid::Count));
}

#[test]
fn given_illegal_geometry_when_planned_then_the_probe_refuses_before_launch() {
    assert_eq!(Plan::new(1, 32, Pattern::Zero), Err(Invalid::Block));
    assert_eq!(Plan::new(1, 0, Pattern::Zero), Err(Invalid::Block));
    assert!(Plan::new(1, 128, Pattern::Zero).is_ok());
    assert!(Plan::new(1, 256, Pattern::Zero).is_ok());
}

#[test]
fn given_a_zero_input_when_encoded_then_no_payload_byte_is_uninitialized() {
    let data = Plan::new(33, 64, Pattern::Zero).unwrap().input();
    assert_eq!(data.len(), 2368);
    assert_eq!(data[192], 0);
    assert_eq!(&data[194..220], &[0; 26]);
    assert_eq!(&data[1218..1244], &[0; 26]);
}

#[test]
fn given_a_maximum_input_when_encoded_then_both_signed_and_unsigned_limits_are_preserved() {
    let data = Plan::new(33, 64, Pattern::Max).unwrap().input();
    assert_eq!(data[192], 255);
    assert_eq!(&data[194..212], &[255; 18]);
    assert_eq!(&data[212..216], &i32::MAX.to_le_bytes());
    assert_eq!(&data[216..220], &u32::MAX.to_le_bytes());
}

#[test]
fn given_alternating_words_when_encoded_then_the_first_byte_is_the_low_byte() {
    let data = Plan::new(33, 64, Pattern::Alternating).unwrap().input();
    assert_eq!(&data[194..200], &[0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa]);
    assert_eq!(&data[200..208], &0xaa55_aa55_aa55_aa55_u64.to_le_bytes());
}

#[test]
fn given_a_mixed_frame_when_inputs_are_inspected_then_positions_and_signed_extremes_are_distinct() {
    let data = plan(33).input();
    assert_ne!(&data[194..220], &data[226..252]);
    assert_eq!(&data[212..216], &i32::MIN.to_le_bytes());
}

#[test]
fn given_an_unwritten_result_when_compared_then_the_initial_fill_cannot_pass() {
    let batch = plan(33);
    assert!(batch.verify(&batch.input()).is_err());
}

#[test]
fn given_33_records_when_every_returned_byte_is_individually_flipped_then_none_can_pass() {
    let batch = plan(33);
    let mut data = batch.expected();
    assert!(batch.verify(&data).is_ok());
    let rejected = corruptions_detected(batch, &mut data);
    assert_eq!(rejected, 2368);
}

fn corruptions_detected(batch: Plan, data: &mut [u8]) -> usize {
    let mut count = 0;
    for index in 0..data.len() {
        data[index] ^= 1;
        count += usize::from(batch.verify(data).is_err());
        data[index] ^= 1;
    }
    count
}

#[test]
fn given_a_shifted_offset_without_a_size_change_when_compared_then_the_layout_is_blocked() {
    let batch = plan(33);
    let mut data = batch.expected();
    data[64 + 11 * 4] ^= 1;
    assert_eq!(batch.verify(&data), Err(Difference::Layout(11)));
}

#[test]
fn given_a_stale_version_when_compared_then_the_entire_frame_is_blocked() {
    let batch = plan(33);
    let mut data = batch.expected();
    data[68] ^= 1;
    assert_eq!(batch.verify(&data), Err(Difference::Layout(1)));
}

#[test]
fn given_a_short_or_long_reply_when_compared_then_a_prefix_never_qualifies() {
    let batch = plan(1);
    let mut data = batch.expected();
    assert_eq!(batch.verify(&data[..2367]), Err(Difference::Size));
    data.push(0);
    assert_eq!(batch.verify(&data), Err(Difference::Size));
}

#[test]
fn given_a_plan_when_sent_to_the_isolated_worker_then_only_fixed_integers_cross() {
    let job = Job::Abi(plan(33));
    let mut bytes = vec![];
    job.send(&mut bytes).unwrap();
    assert_eq!(bytes.len(), 20);
    assert_eq!(Job::receive(bytes.as_slice()), Ok(job));
}

#[test]
fn given_an_unknown_discriminant_when_decoding_then_no_unsafe_enum_is_constructed() {
    assert_eq!(Job::decode([1, 1, 33, 64, 5]), Err(Invalid::Command));
    assert_eq!(Job::decode([1, 8, 33, 64, 0]), Err(Invalid::Command));
    assert_eq!(Job::decode([1, 0, 1, 0, 0]), Err(Invalid::Command));
    assert_eq!(Job::decode([1, 1, 34, 64, 1]), Err(Invalid::Count));
    assert_eq!(Job::receive([0u8; 19].as_slice()), Err(Invalid::Command));
}

#[test]
fn given_a_load_only_job_when_round_tripped_then_the_action_cannot_launch() {
    assert_eq!(Job::decode([1, 0, 0, 0, 0]), Ok(Job::Load));
    assert_eq!(Job::Load.input(), Vec::<u8>::new());
}

#[test]
fn given_a_missing_submission_when_the_returned_bytes_look_right_then_reject() {
    let job = Job::Abi(plan(33));
    let bytes = plan(33).expected();
    assert_eq!(
        job.verify(&bytes, &Progress::default()),
        Err(Difference::Completion)
    );
}

#[test]
fn given_no_work_when_a_launch_is_reported_then_reject() {
    let progress = Progress {
        submitted: true,
        ..Progress::default()
    };
    assert_eq!(
        Job::Abi(plan(0)).verify(&[], &progress),
        Err(Difference::Completion)
    );
}

mod execution;
pub(in crate::device) mod heap;

#[test]
fn given_a_correct_lane_but_different_block_width_when_compared_then_geometry_is_detected() {
    let bytes = plan(33).expected();
    let larger = Plan::new(33, 128, Pattern::Mixed).unwrap();
    assert_eq!(larger.verify(&bytes), Err(Difference::Owner(1277)));
}

#[test]
fn given_the_last_writer_when_inspecting_its_tag_then_the_lane_and_geometry_are_both_recorded() {
    let bytes = plan(33).expected();
    let id = u16::from_le_bytes([bytes[2300], bytes[2301]]);
    assert_eq!((id & 63, id >> 6), (32, 64));
}

mod memory;
mod vector;
