//! Deterministic error sequences. No real CUDA or system binaries.

use super::*;
use crate::device::probe::{Job, Vector};

struct Fake {
    steps: Vec<Stage>,
    fail: Option<Stage>,
    cleanup: [i32; 3],
    missing: i32,
    binary: i32,
    free: u64,
}

impl Default for Fake {
    fn default() -> Self {
        Self {
            steps: vec![],
            fail: None,
            cleanup: [0; 3],
            missing: 500,
            binary: 89,
            free: 6 * GIB,
        }
    }
}

impl Fake {
    fn mark(&mut self, step: Stage) -> Result<(), i32> {
        self.steps.push(step);
        if self.fail == Some(step) {
            return Err(999);
        }
        Ok(())
    }
}

impl Link for Fake {
    fn create(&mut self) -> Result<(), i32> {
        self.mark(Stage::Create)
    }
    fn free(&mut self) -> Result<u64, i32> {
        self.mark(Stage::Memory)?;
        Ok(self.free)
    }
    fn load(&mut self, _: Image) -> Result<(), i32> {
        self.mark(Stage::Load)
    }
    fn find(&mut self) -> Result<(), i32> {
        self.mark(Stage::Entry)
    }
    fn binary(&mut self) -> Result<i32, i32> {
        self.mark(Stage::Binary)?;
        Ok(self.binary)
    }
    fn absent(&mut self) -> i32 {
        self.steps.push(Stage::Missing);
        self.missing
    }
    fn unload(&mut self) -> i32 {
        self.steps.push(Stage::Unload);
        self.cleanup[0]
    }
    fn destroy(&mut self) -> i32 {
        self.steps.push(Stage::Destroy);
        self.cleanup[1]
    }
    fn inactive(&mut self) -> i32 {
        self.steps.push(Stage::Idle);
        self.cleanup[2]
    }
}

fn attempt(host: &mut Fake) -> Result<Receipt, Fault> {
    qualify(host, Image::embedded().unwrap(), |_| Ok(Output::default()))
}

#[test]
fn given_a_reviewed_image_when_loading_then_module_dies_before_its_context() {
    use Stage::*;
    let mut fake = Fake::default();
    let receipt = attempt(&mut fake).unwrap();

    assert_eq!(receipt.context_free, 6 * GIB);
    assert_eq!(receipt.module_free, 6 * GIB);
    assert_eq!(
        fake.steps,
        [
            Create, Memory, Load, Entry, Binary, Missing, Memory, Unload, Destroy, Idle
        ]
    );
}

#[test]
fn given_a_failed_context_when_returning_then_there_is_no_handle_to_destroy() {
    let mut fake = Fake {
        fail: Some(Stage::Create),
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Create);
    assert_eq!(fake.steps, [Stage::Create]);
}

#[test]
fn given_a_failed_jit_when_returning_then_the_context_is_destroyed() {
    let mut fake = Fake {
        fail: Some(Stage::Load),
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Load);
    assert_eq!(failure.code, 999);
    assert_eq!(
        fake.steps,
        [
            Stage::Create,
            Stage::Memory,
            Stage::Load,
            Stage::Destroy,
            Stage::Idle
        ]
    );
}

#[test]
fn given_missing_symbols_when_linking_then_the_error_and_both_cleanups_survive() {
    let mut fake = Fake {
        fail: Some(Stage::Entry),
        cleanup: [1, 2, 3],
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Entry);
    assert_eq!(failure.cleanup, [1, 2, 3]);
}

#[test]
fn given_a_wrong_binary_when_querying_then_release_does_not_turn_failure_into_success() {
    let mut fake = Fake {
        binary: 80,
        ..Fake::default()
    };
    let failure = attempt(&mut fake).unwrap_err();

    assert_eq!(failure.step, Stage::Binary);
    assert!(
        fake.steps
            .ends_with(&[Stage::Unload, Stage::Destroy, Stage::Idle])
    );
}

#[test]
fn given_an_unexpected_export_when_looking_up_the_negative_control_then_the_load_fails() {
    let mut fake = Fake {
        missing: 0,
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Missing);
}

#[test]
fn given_an_unrelated_cuda_fault_when_looking_up_a_missing_symbol_then_it_cannot_pass() {
    let mut fake = Fake {
        missing: 999,
        ..Fake::default()
    };
    let fault = attempt(&mut fake).unwrap_err();
    assert_eq!(fault.step, Stage::Missing);
    assert_eq!(fault.code, 999);
}

#[test]
fn given_low_free_memory_after_context_creation_when_checking_then_no_module_is_loaded() {
    let mut fake = Fake {
        free: 2 * GIB,
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Memory);
    assert!(!fake.steps.contains(&Stage::Load));
}

#[test]
fn given_an_unload_failure_when_closing_then_destroy_is_still_attempted() {
    let mut fake = Fake {
        cleanup: [8, 0, 0],
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Unload);
    assert!(fake.steps.ends_with(&[Stage::Destroy, Stage::Idle]));
}

#[test]
fn given_a_destroy_failure_when_closing_then_success_is_impossible() {
    let mut fake = Fake {
        cleanup: [0, 8, 0],
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Destroy);
}

#[test]
fn given_a_current_context_after_destroy_when_closing_then_leak_detection_blocks() {
    let mut fake = Fake {
        cleanup: [0, 0, -1],
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake).unwrap_err().step, Stage::Idle);
}

#[test]
fn given_the_success_frame_when_piped_then_measurements_survive_without_pointers() {
    let result = attempt(&mut Fake::default());
    let mut data = Vec::new();
    Receipt::send(result.clone(), &mut data).unwrap();
    assert_eq!(Receipt::receive(Job::Load, data.as_slice()), result);
}

#[test]
fn given_a_module_error_when_piped_then_releases_and_the_first_failure_survive() {
    let mut fake = Fake {
        fail: Some(Stage::Load),
        cleanup: [0, 919, -1],
        ..Fake::default()
    };
    let result = attempt(&mut fake);
    let mut data = Vec::new();
    Receipt::send(result.clone(), &mut data).unwrap();

    assert_eq!(Receipt::receive(Job::Load, data.as_slice()), result);
}

#[test]
fn given_a_partial_read_when_decoding_then_no_success_can_be_reported() {
    assert_eq!(
        Receipt::receive(Job::Load, [0_u8; 1].as_slice())
            .unwrap_err()
            .step,
        Stage::Protocol
    );
}

#[test]
fn given_an_invalid_tag_when_decoding_then_the_host_ignores_the_contents() {
    assert_eq!(
        Receipt::receive(Job::Load, [255_u8; 128].as_slice())
            .unwrap_err()
            .step,
        Stage::Protocol
    );
}

#[test]
fn given_a_zeroed_reply_when_decoding_then_zero_is_not_confirmation() {
    assert_eq!(
        Receipt::receive(Job::Load, [0_u8; 128].as_slice())
            .unwrap_err()
            .step,
        Stage::Protocol
    );
}

#[test]
fn given_a_failed_dispatch_when_transmitting_the_fault_then_the_driver_progress_is_preserved() {
    let mut f = Fault::at(Stage::Wait, 719);
    f.progress.submitted = true;
    f.progress.release = [0, -1, 0, 0, 5];
    let mut frame = vec![];
    Receipt::send(Err(f), &mut frame).unwrap();
    assert_eq!(Receipt::receive(Job::Load, frame.as_slice()), Err(f));
}

#[test]
fn given_a_live_kernel_after_failed_drain_when_cleaning_then_context_teardown_replaces_module_unload()
 {
    let mut fake = Fake::default();
    let mut f = Fault::at(Stage::Wait, 719);
    f.progress.release = [719, -2, -2, -2, -2];
    let err = qualify(&mut fake, Image::embedded().unwrap(), |_| Err(f)).unwrap_err();
    assert_eq!(err.cleanup, [-2, 0, 0]);
    assert!(!fake.steps.contains(&Stage::Unload));
    assert!(fake.steps.ends_with(&[Stage::Destroy, Stage::Idle]));
}

#[test]
fn given_output_bytes_when_transferring_then_the_exact_frame_and_progress_return() {
    let mut result = attempt(&mut Fake::default()).unwrap();
    let job = Job::Dispatch(Vector::new(1, 64).unwrap());
    result.bytes = vec![3; job.size()];
    result.progress = Progress {
        free: 5 * GIB,
        submitted: true,
        confirmed: true,
        created: 63,
        closed: 63,
        gpu_ns: 32,
        wall_us: 101,
        ..Progress::default()
    };
    let mut frame = vec![];
    Receipt::send(Ok(result.clone()), &mut frame).unwrap();
    assert_eq!(Receipt::receive(job, frame.as_slice()), Ok(result));
    frame.pop();
    assert_eq!(
        Receipt::receive(job, frame.as_slice()),
        Err(Fault::protocol())
    );
}

#[test]
fn given_an_oversized_readback_when_parsing_then_no_unbounded_allocation_occurs() {
    let mut frame = vec![];
    Receipt::send(attempt(&mut Fake::default()), &mut frame).unwrap();
    frame[20 * 8..21 * 8].fill(0xff);
    assert_eq!(
        Receipt::receive(Job::Load, frame.as_slice()),
        Err(Fault::protocol())
    );
}

fn broken(word: usize, value: u64) -> Fault {
    let mut frame = vec![];
    Receipt::send(attempt(&mut Fake::default()), &mut frame).unwrap();
    frame[word * 8..word * 8 + 8].copy_from_slice(&value.to_le_bytes());
    Receipt::receive(Job::Load, frame.as_slice()).unwrap_err()
}

#[test]
fn given_a_malformed_completion_when_decoding_then_the_response_is_refused() {
    assert_eq!(broken(11, 2), Fault::protocol());
    assert_eq!(broken(12, 1), Fault::protocol());
    assert_eq!(broken(18, 3), Fault::protocol());
}

#[test]
fn given_a_binary_version_or_missing_symbol_status_mismatch_when_decoding_then_the_response_is_refused()
 {
    assert_eq!(broken(8, 80), Fault::protocol());
    assert_eq!(broken(9, 0), Fault::protocol());
    assert_eq!(broken(7, 1), Fault::protocol());
    assert_eq!(broken(2, 1), Fault::protocol());
    assert_eq!(broken(0, 1), Fault::protocol());
}

#[test]
fn given_an_error_with_an_attached_success_when_decoding_then_the_channel_is_inconsistent() {
    assert_eq!(broken(1, Stage::Submit as u64), Fault::protocol());
}

#[test]
fn given_one_hundred_contexts_when_created_in_sequence_then_each_owner_reports_both_releases() {
    let mut driver = Fake::default();
    let balances: Vec<_> = (0..100)
        .map(|_| {
            let p = attempt(&mut driver).unwrap().progress;
            (p.created, p.closed, p.live())
        })
        .collect();
    assert_eq!(balances, vec![(3, 3, 0); 100]);
    assert_eq!(
        driver.steps.iter().filter(|s| **s == Stage::Idle).count(),
        100
    );
}

#[test]
fn given_a_failed_module_unload_when_accounting_then_its_release_has_no_credit() {
    let mut driver = Fake {
        cleanup: [7, 0, 0],
        ..Fake::default()
    };
    let fault = attempt(&mut driver).unwrap_err();
    assert_eq!(
        (
            fault.progress.created,
            fault.progress.closed,
            fault.progress.live()
        ),
        (3, 1, 1)
    );
}

#[test]
fn given_impossible_resource_masks_when_decoding_then_the_frame_is_refused() {
    assert_eq!(broken(21, 64), Fault::protocol());
    assert_eq!(broken(22, 4), Fault::protocol());
    assert_eq!(broken(22, 1), Fault::protocol());
    assert_eq!(broken(0, 2), Fault::protocol());
}

#[test]
fn given_a_drain_when_a_positive_reply_is_forged_then_even_successful_cleanup_is_not_a_result() {
    assert_eq!(broken(23, 1), Fault::protocol());
    assert_eq!(broken(23, 2), Fault::protocol());
}

#[test]
fn given_the_controlled_wait_error_when_piped_then_fallback_and_live_counts_survive() {
    let mut fault = Fault::at(Stage::InjectedWait, -8);
    fault.progress = Progress {
        created: 63,
        closed: 63,
        free: 5 * GIB,
        submitted: true,
        fallback: true,
        ..Progress::default()
    };
    let mut frame = vec![];
    Receipt::send(Err(fault), &mut frame).unwrap();
    let job = Job::Dispatch(Vector::new(1, 64).unwrap().with_sync_fault().unwrap());
    assert_eq!(Receipt::receive(job, frame.as_slice()), Err(fault));
    assert_eq!(
        Receipt::receive(Job::Load, frame.as_slice()),
        Err(Fault::protocol())
    );
}

#[test]
fn given_two_absent_resource_masks_when_decoding_then_balance_alone_is_insufficient() {
    let mut answer = attempt(&mut Fake::default()).unwrap();
    answer.progress.created = 0;
    answer.progress.closed = 0;
    let mut frame = vec![];
    Receipt::send(Ok(answer), &mut frame).unwrap();
    assert_eq!(
        Receipt::receive(Job::Load, frame.as_slice()),
        Err(Fault::protocol())
    );
}

#[test]
fn given_a_load_only_reply_with_data_when_parsed_then_the_payload_remains_unread() {
    let mut answer = attempt(&mut Fake::default()).unwrap();
    answer.bytes = vec![0; 16528];
    let mut frame = vec![];
    Receipt::send(Ok(answer), &mut frame).unwrap();
    let mut reader = frame.as_slice();
    let result = Receipt::receive(Job::Load, &mut reader);
    assert_eq!(reader.len(), 16528);
    assert_eq!(result, Err(Fault::protocol()));
}

fn scene_receipt() -> (Job, Vec<u8>) {
    use crate::device::probe::{Batch, ProgramTime};
    let job = Job::Batch(Batch::new(hermeneutic_schema::batch::Mode::Play, 1, 64).unwrap());
    let mut r = attempt(&mut Fake::default()).unwrap();
    r.bytes = vec![0; job.size()];
    r.progress = Progress {
        created: 63,
        closed: 63,
        free: 5 * GIB,
        submitted: true,
        confirmed: true,
        gpu_ns: 25,
        wall_us: 5,
        program: ProgramTime {
            launches: 3,
            gpu_ns: 51,
            wall_us: 9,
        },
        ..Progress::default()
    };
    let mut frame = vec![];
    Receipt::send(Ok(r), &mut frame).unwrap();
    (job, frame)
}
#[test]
fn given_a_resident_run_when_decoding_then_peaks_and_totals_are_distinct() {
    let (job, frame) = scene_receipt();
    let p = Receipt::receive(job, frame.as_slice()).unwrap().progress;
    assert_eq!(
        (p.gpu_ns, p.program.gpu_ns, p.program.launches),
        (25, 51, 3)
    );
    assert_eq!((p.wall_us, p.program.wall_us), (5, 9));
    assert_eq!(job.permits(), 14);
}
#[test]
fn given_a_resident_run_when_naming_steps_then_modules_precede_the_buffers() {
    let (job, _) = scene_receipt();
    let steps: Vec<_> = (0..job.permits()).map(|i| job.step(i)).collect();
    assert_eq!(steps[..3], ["floor", "response", "insight"]);
    assert_eq!(steps[12..], ["reunion", "memory"]);
}
#[test]
fn given_a_forged_total_when_decoding_then_the_frame_is_lost() {
    let (job, mut bytes) = scene_receipt();
    bytes[24..32].copy_from_slice(&76u64.to_le_bytes());
    assert_eq!(
        Receipt::receive(job, bytes.as_slice()),
        Err(Fault::protocol())
    );
    bytes[24..32].fill(0);
    assert_eq!(
        Receipt::receive(job, bytes.as_slice()),
        Err(Fault::protocol())
    );
}
#[test]
fn given_an_oversized_launch_counter_when_decoding_then_it_cannot_wrap() {
    let (job, mut bytes) = scene_receipt();
    bytes[16..24].copy_from_slice(&((1u64 << 32) + 3).to_le_bytes());
    assert_eq!(
        Receipt::receive(job, bytes.as_slice()),
        Err(Fault::protocol())
    )
}

#[test]
fn given_capacity_when_an_injection_crosses_the_pipe_then_preserve_the_launch_and_match_the_job() {
    use crate::device::probe::{Probe, ProgramTime};
    let mut f = Fault::at(Stage::InjectedCapacity, -605);
    f.progress = Progress {
        program: ProgramTime {
            launches: 1,
            gpu_ns: 10,
            wall_us: 20,
        },
        gpu_ns: 10,
        wall_us: 20,
        created: 63,
        closed: 63,
        free: 6 * GIB,
        submitted: true,
        confirmed: true,
        ..Progress::default()
    };
    let mut frame = Vec::new();
    Receipt::send(Err(f), &mut frame).unwrap();
    let job = |injection| Job::Memory(Probe::capacity(64, 64, 64, injection).unwrap());
    assert_eq!(Receipt::receive(job(5), frame.as_slice()), Err(f));
    assert_eq!(
        Receipt::receive(job(6), frame.as_slice()),
        Err(Fault::protocol())
    );
    assert_eq!(
        Receipt::receive(job(0), frame.as_slice()),
        Err(Fault::protocol())
    );
    frame[6 * 8] = 2;
    assert_eq!(
        Receipt::receive(job(5), frame.as_slice()),
        Err(Fault::protocol())
    );
}

#[test]
fn given_capacity_when_the_first_reservations_fail_then_require_the_exact_closed_resources() {
    use crate::device::probe::Probe;
    for (n, mask) in [(1, 3), (2, 7), (3, 7)] {
        let job = Job::Memory(Probe::capacity(256, 64, 64, n).unwrap());
        let mut fault = Fault::at(Stage::InjectedCapacity, -600 - n as i32);
        fault.progress = Progress {
            free: 5 * GIB,
            created: mask,
            closed: mask,
            ..Progress::default()
        };
        let mut bytes = vec![];
        Receipt::send(Err(fault), &mut bytes).unwrap();
        assert_eq!(Receipt::receive(job, bytes.as_slice()), Err(fault));
        bytes[22 * 8] = 0;
        assert_eq!(
            Receipt::receive(job, bytes.as_slice()),
            Err(Fault::protocol())
        );
    }
}
