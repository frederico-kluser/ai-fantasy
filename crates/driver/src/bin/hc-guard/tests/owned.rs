//! A local pipe reader stands in for an idle child. No service manager,
//! graphics card, shell, network, wall-clock measurement or PID lookup.

use super::*;

fn blocked() -> Owned {
    let child = Command::new("git")
        .arg("stripspace")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    Owned {
        child,
        attempt: 2,
        reaped: false,
    }
}

fn host_with_worker() -> Linux {
    let mut host = Linux::new().unwrap();
    host.live = Some(blocked());
    host
}

#[test]
fn given_an_old_stop_order_when_the_current_attempt_is_live_then_the_current_child_is_untouched() {
    let mut host = host_with_worker();
    let before = host.live.as_ref().unwrap().child.id();
    let result = host.stop(1, true);

    assert!(matches!(result, Err(Failure::Stop)));
    assert_eq!(host.live.as_ref().unwrap().child.id(), before);
    assert_eq!(host.live.as_mut().unwrap().child.try_wait().unwrap(), None);
}

#[test]
fn given_an_existing_worker_when_trying_to_spawn_again_then_the_second_start_is_refused() {
    assert_eq!(host_with_worker().spawn(3), Err(Failure::Spawn));
}

#[test]
fn given_a_normal_stop_when_a_pipe_reader_is_owned_then_eof_ends_it_cleanly() {
    let mut owned = blocked();
    owned.signal(false).unwrap();
    let status = owned.child.wait().unwrap();

    assert!(status.success());
}

#[test]
fn given_a_critical_stop_when_two_children_exist_then_the_other_one_stays_alive() {
    let mut owned = blocked();
    let mut other = blocked();
    owned.signal(true).unwrap();

    assert!(!owned.child.wait().unwrap().success());
    assert_eq!(other.child.try_wait().unwrap(), None);
}

#[test]
fn given_an_owned_pid_when_building_the_reference_then_only_that_child_is_measured() {
    let owned = blocked();
    let meter = Worker::of(&owned.child, 2);

    assert_ne!(meter, Worker::of(&blocked().child, 2));
    assert_eq!(
        Worker::scope(2),
        format!("hc-probe-{}-2.scope", std::process::id())
    );
}

#[test]
fn given_no_worker_when_requesting_a_profile_then_no_private_handoff_occurs() {
    let id = LocalId::parse("GPU-11111111-1111-1111-1111-111111111111").unwrap();
    let mut host = Linux::for_device(id).unwrap();

    assert_eq!(host.request(id), Err(Error::Protocol));
    assert_eq!(host.reply(), Some(Err(Error::Protocol)));
}

#[test]
fn given_an_empty_worker_channel_when_polling_then_wait_only_while_connected() {
    let mut host = Linux::new().unwrap();
    let (sender, inbox) = mpsc::sync_channel(1);
    host.inbox = Some(inbox);
    assert_eq!(host.reply(), None);
    drop(sender);
    assert_eq!(host.reply(), Some(Err(Error::Protocol)));
}

#[test]
fn given_the_worker_cannot_reply_when_receiving_then_device_faults_keep_their_type() {
    let mut host = Linux::new().unwrap();
    let (sender, inbox) = mpsc::sync_channel(1);
    sender.send(Err(Error::Limits)).unwrap();
    host.inbox = Some(inbox);
    assert_eq!(host.reply(), Some(Err(Error::Limits)));
}

fn reviewed() -> Image {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kernels/probe/reviewed");
    Image::open(&root).unwrap()
}

#[test]
fn given_a_pending_worker_reply_when_polling_then_the_supervisor_never_blocks() {
    let mut host = Linux::new().unwrap();
    let (sender, receiver) = mpsc::sync_channel(1);
    host.result = Some(receiver);
    assert_eq!(host.loaded(), None);
    let result = Receipt {
        context_free: 5000000000,
        module_free: 4999000000,
        ..Receipt::default()
    };
    sender.send(Ok(result.clone())).unwrap();
    assert_eq!(host.loaded(), Some(Ok(result)));
    drop(sender);
    assert!(host.loaded().unwrap().is_err());
}

#[test]
fn given_a_missing_worker_when_armed_then_the_handshake_is_rejected() {
    let mut host = Linux::new().unwrap();
    assert_eq!(host.activate(), Err(Error::Protocol));
    host.arm(reviewed());

    assert_eq!(host.activate(), Err(Error::Protocol));
    assert!(host.loaded().unwrap().is_err());
    assert_eq!(host.finish(), Ok(()));
}

#[test]
fn given_an_unreaped_child_when_finishing_then_success_is_refused() {
    assert_eq!(host_with_worker().finish(), Err(Failure::Stop));
}

#[test]
fn given_a_piped_child_when_sending_the_digest_then_truncated_replies_are_rejected() {
    let child = Command::new("git")
        .arg("stripspace")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let id = LocalId::parse("GPU-11111111-1111-1111-1111-111111111111").unwrap();
    let mut host = Linux::new().unwrap();
    host.arm(reviewed());
    host.live = Some(Owned {
        child,
        attempt: 1,
        reaped: false,
    });

    host.request(id).unwrap();
    host.activate().unwrap();
    let mut owned = host.live.take().unwrap();
    owned.signal(false).unwrap();
    owned.child.wait().unwrap();
    assert_eq!(
        host.inbox.take().unwrap().recv().unwrap(),
        Err(Error::Protocol)
    );
    assert_eq!(
        host.result
            .take()
            .unwrap()
            .recv()
            .unwrap()
            .unwrap_err()
            .step,
        Stage::Protocol
    );
}

fn abi() -> Job {
    use hermeneutic_driver::device::probe::{Pattern, Plan};
    Job::Abi(Plan::new(33, 64, Pattern::Mixed).unwrap())
}

#[test]
fn given_no_request_when_the_parent_attempts_a_permit_then_an_early_or_replayed_grant_is_refused() {
    let mut h = host_with_worker();
    h.job = abi();
    let (tx, rx) = mpsc::sync_channel(1);
    h.requests = Some(rx);
    assert_eq!(h.permit(), Err(Error::Protocol));
    tx.send(Instant::now()).unwrap();
    assert!(h.pending().is_some());
    assert_eq!(h.permit(), Ok(()));
    assert_eq!(h.permit(), Err(Error::Protocol));
}

#[test]
fn given_a_success_without_the_handshake_when_checking_the_child_then_the_frame_cannot_pass() {
    let mut h = Linux::new().unwrap();
    h.job = abi();
    let (tx, rx) = mpsc::sync_channel(1);
    h.result = Some(rx);
    tx.send(Ok(Receipt::default())).unwrap();
    assert_eq!(h.loaded(), Some(Err(protocol())));
}

#[test]
fn given_a_reservation_before_a_typed_reply_when_the_channel_reads_then_the_request_is_visible() {
    let (tx, rx) = mpsc::sync_channel(1);
    let mut stream = b"PR".to_vec();
    stream.extend_from_slice(reviewed().digest().as_bytes());
    abi().send(&mut stream).unwrap();
    Receipt::send(Err(protocol()), &mut stream).unwrap();
    assert_eq!(
        receive(stream.as_slice(), tx, reviewed(), abi()),
        Err(protocol())
    );
    assert!(rx.try_recv().is_ok());
}

#[test]
fn given_duplicate_frames_when_the_channel_reads_then_only_one_reservation_can_be_requested() {
    let (tx, rx) = mpsc::sync_channel(1);
    assert_eq!(receive(&b"PP"[..], tx, reviewed(), abi()), Err(protocol()));
    assert!(rx.try_recv().is_ok());
    assert!(rx.try_recv().is_err());
}

fn packet(job: Job) -> Vec<u8> {
    let loaded = Receipt {
        context_free: 5 << 30,
        module_free: 5 << 30,
        progress: hermeneutic_driver::device::probe::Progress {
            created: 3,
            closed: 3,
            ..Default::default()
        },
        ..Receipt::default()
    };
    let mut bytes = Vec::new();
    super::super::inspect::answer(
        &mut bytes,
        reviewed().digest().as_bytes().try_into().unwrap(),
        job,
        Ok(loaded),
    )
    .unwrap();
    bytes
}

fn decode(bytes: &[u8], job: Job) -> Result<Receipt, Fault> {
    let (tx, _rx) = mpsc::sync_channel(1);
    receive(bytes, tx, reviewed(), job)
}

#[test]
fn given_a_valid_receipt_when_the_module_digest_is_changed_then_the_response_is_untrusted() {
    let mut bytes = packet(Job::Load);
    assert!(decode(&bytes, Job::Load).is_ok());
    bytes[1] ^= 1;
    assert_eq!(decode(&bytes, Job::Load), Err(protocol()));
}

#[test]
fn given_a_valid_receipt_when_the_kernel_or_geometry_changes_then_the_worker_cannot_confirm_it() {
    use hermeneutic_driver::device::probe::Vector;
    let job = Job::Dispatch(Vector::new(33, 64).unwrap());
    let bytes = packet(job);
    assert_eq!(decode(&bytes, abi()), Err(protocol()));
    assert_eq!(
        decode(&bytes, Job::Dispatch(Vector::new(33, 128).unwrap())),
        Err(protocol())
    );
    assert_eq!(decode(&bytes, Job::Load), Err(protocol()));
    assert_eq!(decode(&bytes[..65], job), Err(protocol()));
}
fn program() -> Job {
    use hermeneutic_driver::device::probe::Batch;
    Job::Batch(Batch::new(hermeneutic_schema::batch::Mode::Play, 1, 64).unwrap())
}
#[test]
fn given_an_extra_reservation_when_loading_members_then_only_the_catalog_can_request_permission() {
    let count = program().permits();
    let (tx, rx) = mpsc::sync_channel(count + 1);
    assert_eq!(
        receive(&vec![b'P'; count + 1][..], tx, reviewed(), program()),
        Err(protocol())
    );
    assert_eq!(rx.try_iter().count(), count);
}
#[test]
fn given_early_success_when_the_child_requested_only_part_of_a_program_then_reject_the_receipt() {
    let mut h = host_with_worker();
    h.job = program();
    let (tx, rx) = mpsc::sync_channel(2);
    h.requests = Some(rx);
    tx.send(Instant::now()).unwrap();
    tx.send(Instant::now()).unwrap();
    assert!(h.pending().is_some());
    assert_eq!(h.permit(), Ok(()));
    assert!(h.pending().is_some());
    assert_eq!(h.permit(), Ok(()));
    let (answer, feedback) = mpsc::sync_channel(1);
    h.result = Some(feedback);
    answer.send(Ok(Receipt::default())).unwrap();
    assert_eq!(h.loaded(), Some(Err(protocol())));
}

#[test]
fn given_a_waiting_program_stage_when_polled_then_it_requests_a_new_sample_immediately() {
    let mut h = host_with_worker();
    h.job = program();
    h.next = 100_000;
    let (tx, rx) = mpsc::sync_channel(1);
    h.requests = Some(rx);
    tx.send(Instant::now()).unwrap();
    assert!(h.pending().is_some());
    assert_eq!(h.next, 0);
    assert_eq!(h.sent, 0);
    assert!(h.pending().is_some());
    assert_eq!(h.sent, 0);
}
#[test]
fn given_a_disconnected_stage_when_polled_then_no_grant_or_unplanned_read_occurs() {
    let mut h = host_with_worker();
    h.job = program();
    h.next = 100_000;
    let (tx, rx) = mpsc::sync_channel(1);
    h.requests = Some(rx);
    drop(tx);
    assert!(h.pending().is_none());
    assert_eq!(h.next, 100_000);
    assert_eq!(h.permit(), Err(Error::Protocol));
}

#[test]
fn given_a_single_simulation_module_when_requesting_then_sample_before_granting() {
    use hermeneutic_driver::device::probe::Batch;
    let mut h = host_with_worker();
    h.job = Job::Batch(Batch::new(hermeneutic_schema::batch::Mode::Chronicle, 1, 64).unwrap());
    h.next = 100_000;
    let (tx, rx) = mpsc::sync_channel(1);
    h.requests = Some(rx);
    tx.send(Instant::now()).unwrap();
    assert!(h.pending().is_some());
    assert_eq!(h.next, 0);
    assert_eq!(h.sent, 0);
}
#[test]
fn given_a_qualification_probe_when_requesting_then_the_scheduled_sample_is_kept() {
    let mut h = host_with_worker();
    h.job = abi();
    h.next = 100_000;
    let (tx, rx) = mpsc::sync_channel(1);
    h.requests = Some(rx);
    tx.send(Instant::now()).unwrap();
    assert!(h.pending().is_some());
    assert_eq!(h.next, 100_000);
    assert_eq!(h.sent, 0);
}

fn awaiting(job: Job) -> Linux {
    let mut h = Linux::new().unwrap();
    h.job = job;
    h.next = 100_000;
    h
}
#[test]
fn given_a_simulation_profile_when_it_arrives_then_the_next_sample_is_immediate() {
    let mut h = awaiting(program());
    let (sender, inbox) = mpsc::sync_channel(1);
    h.inbox = Some(inbox);
    assert_eq!(h.reply(), None);
    assert_eq!(h.next, 100_000);
    sender.send(Err(Error::Limits)).unwrap();
    assert_eq!(h.reply(), Some(Err(Error::Limits)));
    assert_eq!(h.next, 0);
}
#[test]
fn given_a_completed_simulation_when_confirmed_then_request_an_immediate_release_sample() {
    let mut h = awaiting(program());
    h.sent = h.job.permits();
    let (sender, result) = mpsc::sync_channel(1);
    h.result = Some(result);
    assert!(h.loaded().is_none());
    assert_eq!(h.next, 100_000);
    sender.send(Ok(Receipt::default())).unwrap();
    assert_eq!(h.loaded(), Some(Ok(Receipt::default())));
    assert_eq!(h.next, 0);
}
#[test]
fn given_a_qualification_probe_when_it_returns_then_keep_both_deadlines() {
    let mut h = awaiting(abi());
    h.sent = h.job.permits();
    let (sender, inbox) = mpsc::sync_channel(1);
    h.inbox = Some(inbox);
    sender.send(Err(Error::Limits)).unwrap();
    assert_eq!(h.reply(), Some(Err(Error::Limits)));
    assert_eq!(h.next, 100_000);
    let (tx, result) = mpsc::sync_channel(1);
    h.result = Some(result);
    tx.send(Ok(Receipt::default())).unwrap();
    assert_eq!(h.loaded(), Some(Ok(Receipt::default())));
    assert_eq!(h.next, 100_000);
}

#[test]
fn given_a_simulation_response_signal_when_waiting_then_sample_now_without_granting() {
    let mut h = awaiting(program());
    let (tx, rx) = mpsc::sync_channel(1);
    h.wake = Some(rx);
    tx.send(()).unwrap();
    h.wait_for_sample(Duration::ZERO);
    assert_eq!(
        h.wake.as_ref().unwrap().try_recv(),
        Err(TryRecvError::Empty)
    );
    assert_eq!(h.sent, 0);
}
#[test]
fn given_a_probe_when_a_response_signal_is_ready_then_its_sampling_cadence_is_unchanged() {
    let mut h = awaiting(abi());
    let (tx, rx) = mpsc::sync_channel(1);
    h.wake = Some(rx);
    tx.send(()).unwrap();
    h.wait_for_sample(Duration::ZERO);
    assert_eq!(h.wake.as_ref().unwrap().try_recv(), Ok(()));
    assert_eq!(h.sent, 0);
}
#[test]
fn given_a_closed_signal_channel_when_a_reply_is_missing_then_it_cannot_confirm_a_transfer() {
    let mut h = awaiting(program());
    let (tx, rx) = mpsc::sync_channel(1);
    h.wake = Some(rx);
    drop(tx);
    h.wait_for_sample(Duration::ZERO);
    assert_eq!(h.loaded(), Some(Err(protocol())));
    assert_eq!(h.sent, 0);
}

#[test]
fn given_a_request_received_during_a_reading_when_noticed_then_its_arrival_keeps_the_original_time()
{
    assert_eq!(
        arrival(5_000_000, Duration::from_micros(120_000)),
        4_880_000
    );
    assert_eq!(arrival(1_000, Duration::from_micros(1_001)), 0);
    assert_eq!(arrival(1_000, Duration::MAX), 0);
}
#[test]
fn given_a_program_at_its_limit_when_checking_then_a_present_request_only_schedules_a_reading() {
    let mut h = awaiting(program());
    let (tx, rx) = mpsc::sync_channel(1);
    h.requests = Some(rx);
    assert!(!h.arrived());
    assert_eq!(h.next, 100_000);
    tx.send(Instant::now()).unwrap();
    assert!(h.arrived());
    assert_eq!((h.next, h.sent), (0, 0));
}

#[cfg(target_os = "linux")]
#[test]
fn given_a_local_simulation_when_spawning_then_only_an_armed_batch_can_use_the_local_worker() {
    assert_eq!(Policy::Reference.worker(abi(), true), Ok("--idle-child"));
    assert_eq!(
        Policy::Reference.worker(program(), true),
        Ok("--idle-child")
    );
    assert_eq!(
        Policy::Local.worker(program(), true),
        Ok("--local-batch-child")
    );
    assert_eq!(Policy::Local.worker(program(), false), Err(Error::Protocol));
    assert_eq!(Policy::Local.worker(abi(), true), Err(Error::Protocol));
    assert_eq!(Policy::Local.worker(Job::Load, true), Err(Error::Protocol));
}

#[cfg(target_os = "linux")]
#[test]
fn given_a_local_simulation_when_the_worker_receives_a_probe_then_it_refuses_the_job() {
    let mut bytes = Vec::new();
    abi().send(&mut bytes).unwrap();
    assert_eq!(Policy::Local.read_job(&bytes[..]), Err(Error::Protocol));
    assert_eq!(Policy::Reference.read_job(&bytes[..]), Ok(abi()));
    let mut batch = Vec::new();
    program().send(&mut batch).unwrap();
    assert_eq!(Policy::Local.read_job(&batch[..]), Ok(program()));
    assert_eq!(Policy::Local.read_job(&batch[..19]), Err(Error::Protocol));
}

#[cfg(target_os = "linux")]
#[test]
fn given_a_local_simulation_when_the_profile_tag_is_swapped_then_neither_path_can_accept_it() {
    let words: [u64; 17] = [
        0, 13000, 1, 1, 8, 9, 8585740288, 1024, 1024, 1024, 64, 2147483647, 65535, 65535, 49152,
        32, 36,
    ];
    let mut bytes = words.map(u64::to_le_bytes).concat();
    assert!(Policy::Reference.receive(&bytes[..]).is_ok());
    assert_eq!(Policy::Local.receive(&bytes[..]), Err(Error::Protocol));
    bytes[0] = 17;
    assert!(Policy::Local.receive(&bytes[..]).is_ok());
    assert_eq!(Policy::Reference.receive(&bytes[..]), Err(Error::Protocol));
}

#[cfg(target_os = "linux")]
#[test]
fn given_a_local_simulation_when_building_the_command_then_only_the_worker_switch_changes() {
    use std::ffi::OsStr;
    let mut host = awaiting(program());
    host.arm(reviewed());
    let reference = host.command(3).unwrap();
    host.policy = Policy::Local;
    let local = host.command(3).unwrap();

    let mut original = reference.get_args().collect::<Vec<_>>();
    let mut actual = local.get_args().collect::<Vec<_>>();
    assert_eq!(local.get_program(), "/usr/bin/systemd-run");
    assert_eq!(original.pop(), Some(OsStr::new("--idle-child")));
    assert_eq!(actual.pop(), Some(OsStr::new("--local-batch-child")));
    assert_eq!(actual, original);
    assert_eq!(
        actual[4],
        OsStr::new(&format!("--unit={}", Worker::scope(3)))
    );
    assert_eq!(
        actual[5],
        OsStr::new(&format!("--property=MemoryMax={}", Worker::CONTEXT_LIMIT))
    );
    assert_eq!(actual[6], "--property=MemorySwapMax=0");
    assert_eq!(actual[8], env::current_exe().unwrap().as_os_str());
    assert_eq!(actual.len(), 9);
}

#[test]
fn given_capacity_when_the_injected_failure_skips_a_permit_then_reject_it() {
    use hermeneutic_driver::device::probe::{Probe as Memory, ProgramTime};
    let mut host = host_with_worker();
    host.job = Job::Memory(Memory::capacity(128, 64, 64, 5).unwrap());
    let mut fault = protocol();
    fault.step = Stage::InjectedCapacity;
    fault.code = -605;
    fault.progress.program = ProgramTime {
        launches: 1,
        ..Default::default()
    };
    let (tx, rx) = mpsc::sync_channel(1);
    host.result = Some(rx);
    host.sent = 1;
    tx.send(Err(fault)).unwrap();
    assert_eq!(host.loaded(), Some(Err(protocol())));
    host.sent = 2;
    tx.send(Err(fault)).unwrap();
    assert_eq!(host.loaded(), Some(Err(fault)));
}

#[test]
fn given_pressure_when_arming_then_only_the_fixed_publication_gets_a_dedicated_child() {
    use hermeneutic_driver::device::probe::Probe as Memory;
    let mut host = Linux::new().unwrap();
    let publication = Job::Memory(Memory::publication(128).unwrap());
    host.arm_pressure(reviewed(), publication).unwrap();
    let command = host.command(1).unwrap();
    assert_eq!(
        command.get_args().last(),
        Some(std::ffi::OsStr::new(crate::pressure::CHILD))
    );
    assert!(host.arm_pressure(reviewed(), abi()).is_err());
}
