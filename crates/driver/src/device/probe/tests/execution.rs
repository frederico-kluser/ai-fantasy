//! No host implementation of the kernel. Exercise ownership and failures only.

use super::*;
use crate::device::link::{Fault, Stage};
use crate::device::probe::dispatch::{self, Engine, Event};

#[derive(Default)]
struct Fake {
    seen: Vec<Stage>,
    orders: Vec<u32>,
    commands: Vec<Option<(Mode, u32)>>,
    late_child: bool,
    fail: Option<Stage>,
    fail_call: Option<usize>,
    low: bool,
    dirty: bool,
    /// A copy or a fill that nothing has waited for yet.
    in_flight: bool,
    host_delay: u64,
    elapsed_ns: Option<u64>,
    live: Vec<(usize, u64)>,
    probe: Option<Probe>,
    operations: Vec<hermeneutic_schema::memory::Operation>,
}

impl Fake {
    fn step(&mut self, s: Stage) -> Result<(), i32> {
        heap::note();
        self.seen.push(s);
        if self.fail == Some(s) || self.fail_call == Some(self.seen.len() - 1) {
            Err(904)
        } else {
            Ok(())
        }
    }
    fn cleanup(&mut self, s: Stage) -> i32 {
        let failed = self.step(s).is_err();
        if self.dirty || failed { 54 } else { 0 }
    }
}

impl Engine for Fake {
    fn queue(&mut self, job: Job, queue: &mut [u32]) -> Result<(), i32> {
        assert!(job.program());
        queue[0] = self.orders.pop().ok_or(-1)?;
        Ok(())
    }
    fn select(&mut self, entry: Option<(Mode, u32)>) -> Result<(), i32> {
        self.commands.push(entry);
        Ok(())
    }

    fn parameters(&mut self) -> Result<(), i32> {
        self.step(Stage::Parameters)
    }
    fn available(&mut self) -> Result<u64, i32> {
        assert!(!self.in_flight);
        self.step(Stage::Memory)?;
        let used: u64 = self.live.iter().map(|(_, bytes)| bytes).sum();
        Ok(if self.low { 2 << 30 } else { (6 << 30) - used })
    }
    fn allocate(&mut self, size: usize) -> Result<(), i32> {
        assert!(matches!(size, 2368 | 656 | 2_097_152 | phases::ROOT_BYTES));
        self.step(Stage::Allocate)?;
        self.charge(0, size);
        Ok(())
    }
    fn upload(&mut self, bytes: &[u8]) -> Result<(), i32> {
        assert!(matches!(
            bytes.len(),
            2368 | 656 | 2_097_152 | phases::ROOT_BYTES
        ));
        self.in_flight = true;
        self.step(Stage::Upload)
    }
    fn uploaded(&mut self) -> Result<(), i32> {
        self.step(Stage::Uploaded)?;
        self.in_flight = false;
        Ok(())
    }
    fn stream(&mut self) -> Result<(), i32> {
        self.step(Stage::Stream)
    }
    fn finish(&mut self) -> Result<(), i32> {
        self.step(Stage::Finish)
    }
    fn close_stream(&mut self) -> i32 {
        self.cleanup(Stage::CloseStream)
    }
    fn event(&mut self, e: Event) -> Result<(), i32> {
        self.step(match e {
            Event::Start => Stage::StartEvent,
            Event::End => Stage::EndEvent,
        })
    }
    fn now_us(&self) -> u64 {
        self.seen.len() as u64 + u64::from(self.seen.contains(&Stage::Wait)) * self.host_delay
    }
    fn record(&mut self, e: Event) -> Result<(), i32> {
        self.step(match e {
            Event::Start => Stage::Start,
            Event::End => Stage::End,
        })
    }
    fn submit(&mut self, job: Job) -> Result<(), i32> {
        assert!(!self.in_flight);
        let rows = self.probe.map_or(33, |probe| probe.rows);
        assert_eq!(job.count(), if job.program() { 1 } else { rows });
        self.step(Stage::Submit)
    }
    fn wait(&mut self) -> Result<(), i32> {
        self.step(Stage::Wait)
    }
    fn elapsed(&mut self) -> Result<u64, i32> {
        self.step(Stage::Timing)?;
        if self.late_child && self.commands.last().is_some_and(Option::is_some) {
            return Ok(100_000_001);
        }
        Ok(self.elapsed_ns.unwrap_or(6000))
    }
    fn download(&mut self, bytes: &mut [u8]) -> Result<(), i32> {
        self.step(Stage::Download)?;
        bytes.fill(0);
        Ok(())
    }
    fn drain(&mut self) -> i32 {
        self.in_flight = false;
        self.cleanup(Stage::Drain)
    }
    fn close(&mut self, e: Event) -> i32 {
        self.cleanup(match e {
            Event::Start => Stage::CloseStart,
            Event::End => Stage::CloseEnd,
        })
    }
    fn release(&mut self) -> i32 {
        assert!(!self.in_flight);
        self.live.clear();
        self.cleanup(Stage::Free)
    }
}

mod phases;

fn attempt(host: &mut Fake, grant: bool) -> Result<dispatch::Output, Fault> {
    dispatch::run(host, Job::Abi(plan(33)), || grant)
}

#[test]
fn given_a_completed_submission_when_closing_then_the_order_is_reversed_and_output_still_needs_verification()
 {
    use Stage::*;
    let mut fake = Fake::default();
    let result = attempt(&mut fake, true).unwrap();
    assert!(result.progress.submitted && result.progress.confirmed);
    assert_eq!(result.progress.gpu_ns, 6000);
    assert!(!result.progress.fallback);
    assert!(plan(33).verify(&result.bytes).is_err());
    assert_eq!(
        fake.seen,
        [
            Parameters,
            Memory,
            Allocate,
            Upload,
            Uploaded,
            Stream,
            StartEvent,
            EndEvent,
            Start,
            Submit,
            End,
            Wait,
            Finish,
            Timing,
            Download,
            CloseEnd,
            CloseStart,
            CloseStream,
            Free
        ]
    );
}

#[test]
fn given_no_live_rows_when_executing_then_no_driver_call_requires_memory() {
    let mut fake = Fake::default();
    let result = dispatch::run(&mut fake, Job::Abi(plan(0)), || false).unwrap();
    assert_eq!(result, dispatch::Output::default());
    assert!(fake.seen.is_empty());
}

#[test]
fn given_no_supervisor_permission_when_preparing_then_even_the_reservation_is_blocked() {
    let mut fake = Fake::default();
    assert_eq!(attempt(&mut fake, false).unwrap_err().step, Stage::Permit);
    assert_eq!(fake.seen, [Stage::Parameters]);
}

#[test]
fn given_low_memory_after_authorization_when_preparing_then_the_device_allocation_is_refused() {
    let mut fake = Fake {
        low: true,
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake, true).unwrap_err().step, Stage::Memory);
    assert!(!fake.seen.contains(&Stage::Allocate));
}

fn failing(stage: Stage) -> Fake {
    Fake {
        fail: Some(stage),
        ..Fake::default()
    }
}

#[test]
fn given_a_bad_kernel_parameter_when_preparing_then_no_allocation_can_be_attempted() {
    let mut fake = failing(Stage::Parameters);
    assert_eq!(
        attempt(&mut fake, true).unwrap_err().step,
        Stage::Parameters
    );
    assert_eq!(fake.seen, [Stage::Parameters]);
}

#[test]
fn given_allocation_failure_when_releasing_then_no_unknown_handle_is_passed_to_free() {
    let mut fake = failing(Stage::Allocate);
    assert_eq!(attempt(&mut fake, true).unwrap_err().step, Stage::Allocate);
    assert!(!fake.seen.contains(&Stage::Free));
}

#[test]
fn given_an_upload_failure_when_releasing_then_only_the_allocation_is_owned() {
    let mut fake = failing(Stage::Upload);
    assert_eq!(attempt(&mut fake, true).unwrap_err().step, Stage::Upload);
    assert!(
        fake.seen
            .ends_with(&[Stage::Upload, Stage::Drain, Stage::Free])
    );
}

#[test]
fn given_the_second_event_failed_when_unwinding_then_only_the_first_event_is_destroyed() {
    let mut fake = failing(Stage::EndEvent);
    assert_eq!(attempt(&mut fake, true).unwrap_err().step, Stage::EndEvent);
    assert!(fake.seen.ends_with(&[
        Stage::EndEvent,
        Stage::CloseStart,
        Stage::CloseStream,
        Stage::Free
    ]));
}

#[test]
fn given_submission_failure_when_unwinding_then_the_start_event_is_drained_first() {
    let mut fake = failing(Stage::Submit);
    let fault = attempt(&mut fake, true).unwrap_err();
    assert!(!fault.progress.submitted);
    assert_eq!(fault.step, Stage::Submit);
    assert!(fake.seen.ends_with(&[
        Stage::Drain,
        Stage::CloseEnd,
        Stage::CloseStart,
        Stage::CloseStream,
        Stage::Free
    ]));
}

#[test]
fn given_an_event_record_failure_after_launch_when_unwinding_then_drain_before_free() {
    let mut fake = failing(Stage::End);
    let fault = attempt(&mut fake, true).unwrap_err();
    assert!(fault.progress.submitted && !fault.progress.confirmed);
    assert_eq!(fault.step, Stage::End);
    assert!(fake.seen.ends_with(&[
        Stage::Drain,
        Stage::CloseEnd,
        Stage::CloseStart,
        Stage::CloseStream,
        Stage::Free
    ]));
}

#[test]
fn given_a_completion_error_when_releasing_then_no_readback_passes() {
    let mut fake = failing(Stage::Wait);
    let fault = attempt(&mut fake, true).unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Wait, 904));
    assert!(fault.progress.submitted && !fault.progress.confirmed);
    assert!(!fake.seen.contains(&Stage::Download));
    assert!(fake.seen.contains(&Stage::Drain));
}

#[test]
fn given_a_failed_readback_and_cleanup_when_recording_then_every_release_error_survives() {
    let mut fake = Fake {
        dirty: true,
        ..failing(Stage::Download)
    };
    let fault = attempt(&mut fake, true).unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Download, 904));
    assert_eq!(fault.progress.release, [0, 54, 54, 54, 54]);
}

#[test]
fn given_a_failed_free_when_the_submission_completed_then_no_positive_result_survives() {
    let mut fake = failing(Stage::Free);
    let fault = attempt(&mut fake, true).unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Free, 54));
    assert_eq!(fault.progress.release, [0, 0, 0, 0, 54]);
}

#[test]
fn given_an_uncertain_drain_when_unwinding_then_the_context_must_reclaim_in_flight_resources() {
    let mut fake = Fake {
        dirty: true,
        ..failing(Stage::Wait)
    };
    let fault = attempt(&mut fake, true).unwrap_err();
    assert_eq!(fault.progress.release, [54, -2, -2, -2, -2]);
    assert!(!fake.seen.contains(&Stage::Free));
}

#[test]
fn given_a_batch_at_the_gpu_deadline_when_confirmed_then_it_can_be_read() {
    let mut fake = Fake {
        elapsed_ns: Some(100_000_000),
        ..Fake::default()
    };
    assert!(attempt(&mut fake, true).is_ok());
}

#[test]
fn given_one_nanosecond_over_the_gpu_deadline_when_confirmed_then_no_readback_is_allowed() {
    let mut fake = Fake {
        elapsed_ns: Some(100_000_001),
        ..Fake::default()
    };
    let failure = attempt(&mut fake, true).unwrap_err();
    assert_eq!(failure.step, Stage::Deadline);
    assert!(failure.progress.confirmed);
    assert!(!fake.seen.contains(&Stage::Download));
    assert!(fake.seen.ends_with(&[
        Stage::CloseEnd,
        Stage::CloseStart,
        Stage::CloseStream,
        Stage::Free
    ]));
}

#[test]
fn given_a_host_delay_over_the_deadline_with_a_short_kernel_when_confirmed_then_time_is_still_rejected()
 {
    let mut fake = Fake {
        host_delay: 100_001,
        ..Fake::default()
    };
    assert_eq!(attempt(&mut fake, true).unwrap_err().step, Stage::Deadline);
}

#[test]
fn given_a_timing_fault_or_an_early_event_error_when_finishing_then_no_data_is_confirmed() {
    assert_eq!(
        attempt(&mut failing(Stage::Timing), true).unwrap_err().step,
        Stage::Timing
    );
    assert_eq!(
        attempt(&mut failing(Stage::StartEvent), true)
            .unwrap_err()
            .step,
        Stage::StartEvent
    );
    assert_eq!(
        attempt(&mut failing(Stage::Start), true).unwrap_err().step,
        Stage::Start
    );
}

fn vector_trial(host: &mut Fake, injected: bool) -> Result<dispatch::Output, Fault> {
    let vector = Vector::new(33, 64).unwrap();
    let job = if injected {
        vector.with_sync_fault().unwrap()
    } else {
        vector
    };
    dispatch::run(host, Job::Dispatch(job), || true)
}

#[test]
fn given_an_injected_sync_error_when_the_event_succeeds_then_no_success_is_observable() {
    let mut host = Fake::default();
    let fault = vector_trial(&mut host, true).unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::InjectedWait, -8));
    assert!(fault.progress.fallback);
    assert!(fault.progress.submitted && !fault.progress.confirmed);
    assert!(!host.seen.contains(&Stage::Download));
    assert!(host.seen.ends_with(&[
        Stage::Finish,
        Stage::Drain,
        Stage::CloseEnd,
        Stage::CloseStart,
        Stage::CloseStream,
        Stage::Free
    ]));
    assert_eq!(
        (
            fault.progress.created,
            fault.progress.closed,
            fault.progress.live()
        ),
        (60, 60, 0)
    );
}

#[test]
fn given_a_real_wait_error_when_a_control_is_requested_then_preserve_the_driver_status() {
    let err = vector_trial(&mut failing(Stage::Wait), true).unwrap_err();
    assert_eq!((err.step, err.code), (Stage::Wait, 904));
    assert_eq!(err.progress.live(), 0);
}

#[test]
fn given_a_queue_error_when_the_event_returns_then_no_result_is_downloaded() {
    let mut host = failing(Stage::Finish);
    let err = vector_trial(&mut host, false).unwrap_err();
    assert_eq!((err.step, err.code), (Stage::Finish, 904));
    assert!(err.progress.submitted && !err.progress.confirmed);
    assert!(!host.seen.contains(&Stage::Download));
    assert_eq!(err.progress.live(), 0);
}

#[test]
fn given_pending_upload_when_the_barrier_fails_then_drain_before_free() {
    let mut host = failing(Stage::Uploaded);
    let err = vector_trial(&mut host, false).unwrap_err();
    assert_eq!((err.step, err.code), (Stage::Uploaded, 904));
    assert_eq!(err.progress.created, 4);
    assert!(!host.seen.contains(&Stage::Stream));
    assert!(host.seen.ends_with(&[Stage::Drain, Stage::Free]));
}

#[test]
fn given_a_failed_stream_creation_when_unwinding_then_only_the_buffer_needs_release() {
    let mut host = failing(Stage::Stream);
    let err = vector_trial(&mut host, false).unwrap_err();
    assert_eq!(err.step, Stage::Stream);
    assert!(host.seen.ends_with(&[Stage::Stream, Stage::Free]));
    assert_eq!((err.progress.created, err.progress.closed), (4, 4));
}

#[test]
fn given_a_failed_stream_close_when_unwinding_then_no_positive_resource_balance_is_reported() {
    let mut host = failing(Stage::CloseStream);
    let err = vector_trial(&mut host, false).unwrap_err();
    assert_eq!((err.step, err.code), (Stage::CloseStream, 54));
    assert_eq!(
        (
            err.progress.created,
            err.progress.closed,
            err.progress.live()
        ),
        (60, 52, 1)
    );
    assert_eq!(err.progress.release, [0, 0, 0, 54, 0]);
}

#[test]
fn given_one_hundred_dispatches_when_reusing_the_fake_driver_then_each_attempt_is_balanced() {
    let mut host = Fake::default();
    let balances: Vec<_> = (0..100)
        .map(|_| {
            let p = vector_trial(&mut host, false).unwrap().progress;
            (p.created, p.closed, p.live())
        })
        .collect();
    assert_eq!(balances, vec![(60, 60, 0); 100]);
}

#[test]
fn given_a_late_physical_wait_when_injecting_then_the_real_deadline_takes_precedence() {
    let mut host = Fake {
        host_delay: 100_001,
        ..Default::default()
    };
    let fault = vector_trial(&mut host, true).unwrap_err();
    assert_eq!(fault.step, Stage::Deadline);
    assert!(fault.progress.fallback);
    assert!(!host.seen.contains(&Stage::Download));
}

#[test]
fn given_a_failed_fallback_when_injecting_then_no_resources_are_falsely_retired() {
    let mut host = failing(Stage::Drain);
    let err = vector_trial(&mut host, true).unwrap_err();
    assert_eq!((err.step, err.code), (Stage::InjectedWait, -8));
    assert_eq!(err.progress.release, [54, -2, -2, -2, -2]);
    assert_eq!(
        (
            err.progress.created,
            err.progress.closed,
            err.progress.live()
        ),
        (60, 0, 4)
    );
    assert_eq!(host.seen.last(), Some(&Stage::Drain));
}

use hermeneutic_schema::batch::{DONE, Mode};
fn scene_trial(h: &mut Fake) -> Result<dispatch::Output, Fault> {
    let job = Job::Batch(Batch::new(Mode::Play, 1, 64).unwrap());
    dispatch::transfer(h, job, vec![0; job.size()], || true)
}
#[test]
fn given_a_device_program_when_chaining_then_no_intermediate_frame_is_transferred() {
    let mut h = Fake {
        orders: vec![DONE, Mode::Verdict as u32, Mode::Floor as u32],
        ..Fake::default()
    };
    let out = scene_trial(&mut h).unwrap();
    assert_eq!(out.progress.program.launches, 5);
    assert_eq!(out.progress.program.gpu_ns, 30000);
    assert_eq!(out.progress.gpu_ns, 6000);
    assert_eq!(
        h.commands,
        [
            None,
            Some((Mode::Floor, 0x80000101)),
            None,
            Some((Mode::Verdict, 0x80000101)),
            None
        ]
    );
    assert_eq!(h.seen.iter().filter(|&&s| s == Stage::Upload).count(), 1);
    assert_eq!(h.seen.iter().filter(|&&s| s == Stage::Download).count(), 1);
}
#[test]
fn given_a_foreign_phase_when_requested_then_release_without_readback() {
    let mut h = Fake {
        orders: vec![Mode::Home as u32],
        ..Fake::default()
    };
    let f = scene_trial(&mut h).unwrap_err();
    assert_eq!(f.step, Stage::Protocol);
    assert_eq!(f.progress.live(), 0);
    assert!(!h.seen.contains(&Stage::Download))
}
#[test]
fn given_a_child_deadline_when_exceeded_then_the_whole_result_is_discarded() {
    let mut h = Fake {
        orders: vec![DONE, Mode::Voice as u32],
        late_child: true,
        ..Fake::default()
    };
    let f = scene_trial(&mut h).unwrap_err();
    assert_eq!(f.step, Stage::Deadline);
    assert_eq!(f.progress.live(), 0);
    assert!(!h.seen.contains(&Stage::Download))
}
#[test]
fn given_an_unfinished_program_when_a_phase_has_no_status_then_abort() {
    let mut h = Fake::default();
    assert_eq!(scene_trial(&mut h).unwrap_err().step, Stage::Download)
}

#[test]
fn given_a_month_when_requested_to_speak_then_reject_the_phase_before_dispatch() {
    let mut h = Fake {
        orders: vec![DONE, Mode::Voice as u32],
        ..Fake::default()
    };
    let job = Job::Batch(Batch::new(Mode::Month, 1, 128).unwrap());
    assert_eq!(job.permits(), 7);
    let f = dispatch::transfer(&mut h, job, vec![0; job.size()], || true).unwrap_err();
    assert_eq!(f.step, Stage::Protocol);
    assert_eq!(h.commands, [None]);
    assert_eq!(f.progress.live(), 0);
}

#[test]
fn given_a_month_when_requesting_a_daily_plan_then_one_private_load_is_enough() {
    let mut h = Fake {
        orders: vec![DONE, Mode::Daily as u32],
        ..Fake::default()
    };
    let job = Job::Batch(Batch::new(Mode::Month, 1, 128).unwrap());
    let result = dispatch::transfer(&mut h, job, vec![0; job.size()], || true).unwrap();
    assert_eq!(h.commands, [None, Some((Mode::Daily, 0x80000101)), None]);
    assert_eq!(result.progress.program.launches, 3);
    assert_eq!(result.progress.live(), 0);
}
