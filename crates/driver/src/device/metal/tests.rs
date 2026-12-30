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

#[test]
fn given_a_history_header_when_framing_then_require_the_exact_input_width() {
    assert_eq!(super::request([4, 1025, 256]), Ok(1025 * 1024));
    assert_eq!(super::request([4, 1, 64]), Ok(1024));
    assert_eq!(super::request([4, 0, 128]), Err(Error::Input));
    assert_eq!(super::request([4, 1026, 64]), Err(Error::Input));
    assert_eq!(super::request([4, 1, 32]), Err(Error::Input));
    assert_eq!(super::request([7, 1, 64]), Err(Error::Input));
}

mod history {
    use super::super::{Error, rules, supports};
    use hermeneutic_schema::{batch::DONE, rule::Rule};

    fn input(tag: u32, length: u32) -> Vec<u8> {
        let mut bytes = vec![0; 2048];
        bytes[..4].copy_from_slice(&(Rule::Counter as u32).to_le_bytes());
        bytes[4..8].copy_from_slice(&6u32.to_le_bytes());
        bytes[1024..1028].copy_from_slice(&tag.to_le_bytes());
        bytes[1028..1032].copy_from_slice(&length.to_le_bytes());
        bytes
    }

    #[test]
    fn given_the_rule_catalog_when_selecting_then_only_reviewed_entries_are_offered() {
        let offered: Vec<_> = Rule::ALL.iter().copied().filter(|&r| supports(r)).collect();
        assert_eq!(
            offered,
            [
                Rule::Draw,
                Rule::Counter,
                Rule::Branch,
                Rule::Reconstruct,
                Rule::Join,
                Rule::Reflection
            ]
        );
    }

    #[test]
    fn given_an_unavailable_tail_when_admitting_then_reject_the_whole_batch() {
        assert_eq!(
            rules::check(2, 128, &input(Rule::Calendar as u32, 0)),
            Err(Error::Input)
        );
        assert_eq!(
            rules::check(2, 128, &input(Rule::Project as u32, 0)),
            Err(Error::Input)
        );
        assert_eq!(rules::check(2, 128, &input(u32::MAX, 0)), Err(Error::Input));
    }

    #[test]
    fn given_a_malformed_extent_when_admitting_then_reject_before_allocation() {
        let bytes = input(Rule::Join as u32, 255);
        assert_eq!(rules::check(2, 256, &bytes), Err(Error::Input));
        let full = input(Rule::Join as u32, 254);
        assert_eq!(rules::check(2, 256, &full[..2047]), Err(Error::Input));
        assert_eq!(rules::check(1, 256, &full), Err(Error::Input));
        assert_eq!(rules::check(2, 256, &full).unwrap().size(), 4096);
    }

    #[test]
    fn given_mixed_rows_when_receiving_then_both_require_a_completion_and_an_owner() {
        let bytes = input(Rule::Draw as u32, 0);
        let batch = rules::check(2, 64, &bytes).unwrap();
        let mut frame = batch.frame(&bytes).unwrap();
        frame[1088..1096].copy_from_slice([DONE, 64].map(u32::to_le_bytes).as_flattened());
        assert_eq!(
            rules::verify(batch, frame.clone(), &bytes),
            Err(Error::Verification)
        );
        frame[3136..3144].copy_from_slice([DONE, 64].map(u32::to_le_bytes).as_flattened());
        assert_eq!(
            rules::verify(batch, frame.clone(), &bytes),
            Err(Error::Verification)
        );
        frame[3140..3144].copy_from_slice(&0x10040u32.to_le_bytes());
        assert_eq!(rules::verify(batch, frame.clone(), &bytes), Ok(frame));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn given_an_unavailable_rule_when_submitting_then_do_not_spawn_the_worker() {
        let path = std::path::Path::new("absent");
        let bytes = input(Rule::Calendar as u32, 0);
        assert_eq!(
            super::super::history(path, 2, 128, &bytes),
            Err(Error::Input)
        );
    }
}

#[test]
fn given_pressure_trials_when_selecting_a_stall_then_only_the_closed_point_is_allowed() {
    assert_eq!(super::request([7, 47, 128]), Ok(0));
    assert_eq!(super::request([7, 46, 128]), Err(Error::Input));
    assert_eq!(super::request([7, 48, 128]), Err(Error::Input));
    assert_eq!(super::request([7, 47, 127]), Err(Error::Input));
}

#[cfg(target_os = "macos")]
mod interruption {
    use super::super::{Error, runtime::publication, worker};

    fn first() -> [u8; 256] {
        let mut row = hermeneutic_memory::publication::initial(128);
        row[2] = 7;
        row[6] = 1;
        row[9] = 1;
        row[18] = 1;
        row[21] = 1;
        *row.map(u32::to_le_bytes)
            .as_flattened()
            .first_chunk()
            .unwrap()
    }

    #[test]
    fn given_one_verified_frame_when_storing_a_checkpoint_then_use_only_the_active_page() {
        assert_eq!(publication::checkpoint(128, 0, &first()), Ok((0, 1)));
        let mut corrupt = first();
        corrupt[40] = 3;
        assert_eq!(
            publication::checkpoint(128, 0, &corrupt),
            Err(Error::Verification)
        );
        assert_eq!(
            publication::checkpoint(128, 1, &first()),
            Err(Error::Verification)
        );
    }

    #[test]
    fn given_a_stop_when_decoding_then_require_a_live_parent_and_a_publication_boundary() {
        assert_eq!(worker::validate(66, [0, 11], 11), Err(Error::Stopped));
        assert_eq!(worker::validate(66, [0, 12], 11), Err(Error::Dispatch));
        assert_eq!(worker::validate(66, [0, 1], 1), Err(Error::Dispatch));
        assert_eq!(worker::validate(5, [0, 11], 11), Err(Error::Dispatch));
    }
}

#[test]
fn given_priced_probes_when_framing_then_each_mode_uses_its_own_ceiling() {
    use super::request;
    assert_eq!(request([8, 381_300, 256]), Ok(0));
    assert_eq!(request([8, 381_301, 256]), Err(Error::Input));
    assert_eq!(request([9, 190_649, 128]), Ok(0));
    assert_eq!(request([9, 190_650, 128]), Err(Error::Input));
    assert_eq!(request([8, 1026, 64]), Ok(0));
    assert_eq!(request([9, 1026, 64]), Ok(0));
    assert_eq!(request([1, 1026, 64]), Err(Error::Input));
    assert_eq!(request([11, 1, 64]), Err(Error::Input));
}

#[test]
fn given_arena_requests_when_framing_then_require_one_row_and_no_payload() {
    use super::request;
    assert_eq!(request([10, 1, 64]), Ok(0));
    assert_eq!(request([10, 1, 128]), Ok(0));
    assert_eq!(request([10, 1, 256]), Ok(0));
    assert_eq!(request([10, 0, 64]), Err(Error::Input));
    assert_eq!(request([10, 2, 64]), Err(Error::Input));
    assert_eq!(request([10, 1, 32]), Err(Error::Input));
}

#[cfg(target_os = "macos")]
#[test]
fn given_arenas_when_granting_then_require_every_cycle_between_warmup_and_release() {
    let stages = super::supervisor::stages(&10u32.to_le_bytes());
    assert_eq!(stages.len(), 10_012);
    assert_eq!(&stages[..8], &[1, 2, 3, 4, 90, 6, 91, 7]);
    assert!(stages[8..10_008].iter().all(|&stage| stage == 8));
    assert_eq!(&stages[10_008..], &[92, 93, 94, 5]);
}

#[cfg(target_os = "macos")]
#[test]
fn given_priced_probes_when_granting_then_each_phase_is_sampled_before_release() {
    use super::supervisor::stages;
    assert_eq!(
        stages(&8u32.to_le_bytes()),
        &[1, 2, 3, 90, 4, 6, 91, 7, 8, 10, 92, 93, 94, 5]
    );
    assert_eq!(
        stages(&9u32.to_le_bytes()),
        &[1, 2, 3, 90, 4, 6, 91, 7, 8, 9, 10, 92, 11, 93, 94, 5]
    );
}

#[cfg(target_os = "macos")]
#[test]
fn given_an_invalid_price_when_submitting_then_refuse_before_the_worker() {
    use super::measure;
    let path = std::path::Path::new("absent");
    assert_eq!(measure(path, 0, 64, false), Err(Error::Input));
    assert_eq!(measure(path, 381_301, 64, false), Err(Error::Input));
    assert_eq!(measure(path, 190_650, 128, true), Err(Error::Input));
    assert_eq!(measure(path, 1, 63, true), Err(Error::Input));
}

#[cfg(target_os = "macos")]
#[test]
fn given_a_stop_token_when_sampling_a_price_phase_then_reject_it_as_foreign() {
    use super::worker::validate;
    assert_eq!(validate(90, [0, 11], 11), Err(Error::Dispatch));
    assert_eq!(validate(94, [0, 11], 11), Err(Error::Dispatch));
    assert_eq!(validate(90, [90, 11], 11), Ok(()));
}
