use super::*;
use crate::device::probe::Probe;
use hermeneutic_schema::batch::CANARY;

#[test]
fn given_both_occupancy_readings_when_in_budget_then_accept_the_phase() {
    assert_eq!(measure(100, 300, 190, 200), Ok(200));
}

#[test]
fn given_excess_device_delta_when_buffers_look_small_then_refuse_the_phase() {
    assert_eq!(measure(100, 301, 190, 200), Err(Error::Budget));
}

#[test]
fn given_counters_below_baseline_when_checking_a_phase_then_refuse_the_sample() {
    assert_eq!(measure(100, 99, 0, 200), Err(Error::Verification));
}

#[test]
fn given_live_resources_over_price_when_delta_is_lower_then_refuse_the_phase() {
    assert_eq!(measure(100, 290, 201, 200), Err(Error::Budget));
}

#[test]
fn given_a_resource_remaining_after_download_when_closing_then_refuse_the_run() {
    assert_eq!(measure(100, 101, 0, 0), Err(Error::Budget));
}

#[test]
fn given_a_damaged_index_when_preparing_step_then_stop_before_use() {
    assert_eq!(permutation(&[0; 8], 2), Err(Error::Verification));
}

#[test]
fn given_a_short_index_when_its_prefix_is_valid_then_refuse_step() {
    assert_eq!(
        permutation(&1u32.to_le_bytes(), 2),
        Err(Error::Verification)
    );
}

#[test]
fn given_a_changed_reader_byte_when_checking_retained_revision_then_refuse_it() {
    let probe = Probe::new(33, 64, true).unwrap();
    let mut data = probe.input();
    data[304] ^= 1;
    assert!(probe.verify_published(&data).is_err());
}

#[test]
fn given_a_truncated_reader_when_checking_retained_revision_then_refuse_it() {
    let probe = Probe::new(33, 64, true).unwrap();
    assert!(probe.verify_published(&[]).is_err());
}

#[test]
fn given_equal_revisions_when_the_reader_completes_then_verify_every_column() {
    let probe = Probe::new(33, 64, true).unwrap();
    assert_eq!(probe.verify_published(&probe.input()), Ok(()));
}

#[test]
fn given_an_empty_command_when_it_adds_queue_storage_then_include_it_in_context() {
    assert_eq!(baseline([65_536, 262_144, 393_216, 393_216]), Ok(393_216));
}

#[test]
fn given_a_large_pipeline_when_the_empty_queue_releases_then_enforce_the_context_peak() {
    assert_eq!(
        baseline([65_536, 512 * 1024 * 1024 + 1, 393_216, 393_216]),
        Err(Error::Budget)
    );
}

#[test]
fn given_a_missing_context_reading_when_establishing_a_baseline_then_fail() {
    assert_eq!(
        baseline([0, 262_144, 393_216, 393_216]),
        Err(Error::Verification)
    );
}

#[test]
fn given_upload_when_the_host_grant_arrives_then_the_staging_copy_is_still_charged() {
    let trial = Trial::new(5, 64, false).unwrap();
    assert_eq!(trial.staging(0).unwrap().len(), 64);
    assert_eq!(trial.staging(1).unwrap().len(), 0);
}

#[test]
fn given_one_byte_over_staging_when_measuring_then_reject_the_copy() {
    let mut trial = Trial::new(5, 64, false).unwrap();
    trial.price.phases[0].pageable = 63;
    assert_eq!(trial.staging(0), Err(Error::Budget));
}

#[test]
fn given_a_premature_write_before_read_when_step_finishes_then_reject_it() {
    assert_eq!(
        untouched(&[CANARY, CANARY, CANARY ^ 1]),
        Err(Error::Verification)
    );
}

#[test]
fn given_a_new_queue_when_step_finishes_then_its_whole_extent_is_untouched() {
    assert_eq!(untouched(&[CANARY; 376]), Ok(()));
}
