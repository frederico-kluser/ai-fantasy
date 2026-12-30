//! Exercise the actual ABI wrappers with readbacks from the independent fixture.
//! No kernel or simulation runs in the fake driver.
use super::*;
use crate::device::probe::Difference;
use hermeneutic_memory::{
    probe::PAGE,
    publication::{COMMANDS, STEPS, initial},
};

pub(super) mod fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../memory/src/publication/vectors.rs"
    ));
}

const BASE: u64 = 1 << 32;
thread_local! {
    static WRITES: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn capture(address: u64, host: *const c_void, bytes: usize) -> i32 {
    // SAFETY: the upload wrapper supplies an initialized slice of exactly this length.
    let data = unsafe { std::slice::from_raw_parts(host.cast::<u8>(), bytes) };
    WRITES.with_borrow_mut(|writes| writes.push(data.to_vec()));
    note("upload", address, bytes)
}

extern "C" fn waited(_: Raw) -> i32 {
    note("wait", 0, 0)
}

extern "C" fn finished(_: Raw) -> i32 {
    note("finish", 0, 0)
}

unsafe extern "C" fn snapshot(host: Raw, address: u64, bytes: usize) -> i32 {
    let step = calls_named("download").len();
    if host.is_null() || bytes != 256 || step >= STEPS {
        return -1;
    }
    let expected = fixture::reference(128)[step].map(u32::to_le_bytes);
    // SAFETY: exclusive exact-size output supplied by the download wrapper.
    unsafe { ptr::copy_nonoverlapping(expected.as_flattened().as_ptr(), host.cast(), bytes) };
    note("download", address, bytes)
}

fn configure(k: &mut Kernel<'_, '_>) -> Probe {
    let probe = Probe::publication(128).unwrap();
    k.session.job = Job::Memory(probe);
    k.calls.upload = capture;
    k.calls.wait = waited;
    k.calls.finish = finished;
    k.calls.download = snapshot;
    WRITES.set(Vec::new());
    probe
}

#[test]
fn given_publication_when_transferring_then_upload_the_state_only_once_and_wait_for_each_copy() {
    with_slots(false, |k| {
        let probe = configure(k);
        let mut permits = 0;
        let output = dispatch::publication(k, probe, || {
            permits += 1;
            true
        })
        .unwrap();
        assert_eq!(permits, 1);
        assert_eq!(calls_named("allocate"), [(BASE, PAGE as usize)]);
        assert_eq!(calls_named("release"), [(BASE, 0)]);
        let step = [
            ("upload", BASE + 8, 4),
            ("upload", BASE + 20, 12),
            ("wait", 0, 0),
            ("finish", 0, 0),
            ("download", BASE, 256),
        ];
        CALLS.with_borrow(|calls| {
            assert_eq!(calls[1], ("upload", BASE, 256));
            assert_eq!(calls[2..calls.len() - 1], step.repeat(STEPS));
        });
        let mut expected = initial(128).map(u32::to_le_bytes).as_flattened().to_vec();
        expected.extend(COMMANDS.as_flattened().iter().flat_map(|w| w.to_le_bytes()));
        WRITES.with_borrow(|writes| assert_eq!(writes.concat(), expected));
        assert_eq!(output.progress.program.launches, STEPS as u32);
        assert_eq!(output.progress.live(), 0);
        assert_eq!(output.bytes.len(), 104 + 256 * STEPS);
        assert!(probe.publication_report(&output.bytes).is_some());
        assert_eq!(probe.verify(&output.bytes), Ok(()));
    });
}

#[test]
fn given_publication_when_the_worker_lies_then_the_supervisor_rechecks_frames_and_readings() {
    with_slots(false, |k| {
        let probe = configure(k);
        let job = Job::Memory(probe);
        let mut out = dispatch::publication(k, probe, || true).unwrap();
        let p = &mut out.progress;
        p.created |= 3;
        p.closed |= 3;
        assert_eq!(job.verify(&out.bytes, p), Ok(()));
        p.program.launches -= 1;
        assert_eq!(job.verify(&out.bytes, p), Err(Difference::Completion));
        p.program.launches += 1;
        p.free -= 1;
        assert!(job.verify(&out.bytes, p).is_err());
        p.free += 1;
        let at = 104 + 7 * 256 + 32;
        out.bytes[at] ^= 1;
        assert_eq!(job.verify(&out.bytes, p), Err(Difference::Field(at)));
        assert_eq!(job.verify(&out.bytes[..256], p), Err(Difference::Size));
        assert_eq!(probe.publication_report(&out.bytes[..256]), None);
    });
}

#[test]
fn given_publication_when_the_first_snapshot_is_invalid_then_never_upload_the_next_command() {
    with_slots(false, |k| {
        let probe = configure(k);
        k.calls.download = download;
        let fault = dispatch::publication(k, probe, || true).unwrap_err();
        assert_eq!(fault.step, Stage::Protocol);
        assert_eq!(calls_named("download"), [(BASE, 256)]);
        assert_eq!(calls_named("upload").len(), 3);
        assert_eq!(fault.progress.live(), 0);
    });
}

#[test]
fn given_publication_when_admission_is_denied_then_do_not_allocate() {
    with_slots(false, |k| {
        let probe = configure(k);
        let fault = dispatch::publication(k, probe, || false).unwrap_err();
        assert_eq!(fault.step, Stage::Permit);
        assert!(calls_named("allocate").is_empty());
    });
}

#[test]
fn given_publication_when_the_page_is_misaligned_then_never_upload_and_release_once() {
    with_slots(false, |k| {
        let probe = configure(k);
        k.calls.allocate = misaligned_page;
        let fault = dispatch::publication(k, probe, || true).unwrap_err();
        assert_eq!(fault.step, Stage::Allocate);
        assert!(calls_named("upload").is_empty());
        assert_eq!(calls_named("release"), [(8, 0)]);
    });
}

extern "C" fn partial(address: u64, _: *const c_void, bytes: usize) -> i32 {
    note("upload", address, bytes) + i32::from(bytes == 12)
}

#[test]
fn given_publication_when_the_second_fragment_fails_then_drain_and_stop_before_launch() {
    with_slots(false, |k| {
        let probe = configure(k);
        k.calls.upload = partial;
        let fault = dispatch::publication(k, probe, || true).unwrap_err();
        assert_eq!(fault.step, Stage::Upload);
        assert!(fault.progress.fallback);
        assert_eq!(fault.progress.live(), 0);
        assert!(!fault.progress.submitted);
        assert!(calls_named("download").is_empty());
        assert_eq!(calls_named("release"), [(BASE, 0)]);
    });
}

#[test]
fn given_publication_when_the_backing_page_changes_then_every_copy_is_refused() {
    use crate::device::probe::dispatch::Publication;
    with_slots(false, |k| {
        configure(k);
        k.allocate(256).unwrap();
        assert!(k.upload(&[0; 256]).is_err());
        k.bind_publication().unwrap();
        k.data.address += PAGE;
        assert!(k.upload(&[0; 256]).is_err());
        assert!(k.patch(COMMANDS[0]).is_err());
        assert!(k.download(&mut [0; 256]).is_err());
        assert!(calls_named("upload").is_empty());
        assert!(calls_named("download").is_empty());
        k.data.address = BASE;
        assert_eq!(k.release(), 0);
    });
}

#[test]
fn given_publication_when_the_owner_is_released_then_a_reused_address_requires_a_new_binding() {
    use crate::device::probe::dispatch::Publication;
    with_slots(false, |k| {
        configure(k);
        k.allocate(256).unwrap();
        k.bind_publication().unwrap();
        assert_eq!(k.release(), 0);
        // A later allocation may have exactly the same numeric address.
        k.data = Buffer {
            address: BASE,
            len: 256,
        };
        assert!(k.patch(COMMANDS[0]).is_err());
        assert!(calls_named("upload").is_empty());
    });
}

extern "C" fn failed(_: Raw) -> i32 {
    904
}

#[test]
fn given_publication_when_the_stream_fails_after_the_event_then_drain_without_readback() {
    with_slots(false, |k| {
        let probe = configure(k);
        k.calls.finish = failed;
        let fault = dispatch::publication(k, probe, || true).unwrap_err();
        assert_eq!((fault.step, fault.code), (Stage::Finish, 904));
        assert!(fault.progress.fallback);
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(calls_named("wait").len(), 1);
        assert!(calls_named("download").is_empty());
        assert_eq!(calls_named("release"), [(BASE, 0)]);
    });
}

unsafe extern "C" fn damaged(host: Raw, address: u64, bytes: usize) -> i32 {
    // SAFETY: propagate the driver's exclusive output contract unchanged.
    let status = unsafe { snapshot(host, address, bytes) };
    if status == 0 && calls_named("download").len() == 39 {
        // SAFETY: snapshot has filled all 256 bytes. Word 10 holds the selector.
        unsafe { *host.cast::<u8>().add(40) ^= 1 };
    }
    status
}

#[test]
fn given_a_corrupt_commit_when_checked_then_report_its_location_and_stop_at_the_swap() {
    with_slots(false, |k| {
        let probe = configure(k);
        k.calls.download = damaged;
        let fault = dispatch::publication(k, probe, || true).unwrap_err();
        assert_eq!(
            (fault.step, fault.code),
            (Stage::Protocol, 104 + 38 * 256 + 40)
        );
        assert_eq!(calls_named("download").len(), 39);
        assert_eq!(calls_named("upload").len(), 79);
        assert_eq!(calls_named("release"), [(BASE, 0)]);
        assert_eq!(fault.progress.live(), 0);
    });
}

#[test]
fn given_pressure_when_event_47_is_denied_then_no_command_follows_verified_46() {
    use crate::device::pressure::Action;
    with_slots(false, |k| {
        let probe = configure(k);
        let mut confirmed = 0;
        let mut gate = |action: Action<'_>| match action {
            Action::Reserve => true,
            Action::Grant(event) => {
                assert_eq!(event, confirmed + 1);
                event != 47
            }
            Action::Ack(event, frame) => {
                assert_eq!(event, confirmed + 1);
                let words = fixture::reference(128)[confirmed as usize].map(u32::to_le_bytes);
                assert_eq!(frame, words.as_flattened());
                confirmed = event;
                true
            }
        };
        let error = dispatch::pressure(k, probe, &mut gate).unwrap_err();
        assert_eq!(confirmed, 46);
        assert_eq!(error.step, Stage::Permit);
        assert_eq!(error.progress.live(), 0);
        assert_eq!(error.progress.program.launches, 46);
        assert_eq!(calls_named("download").len(), 46);
        assert_eq!(calls_named("upload").len(), 1 + 2 * 46);
        assert_eq!(calls_named("release"), [(BASE, 0)]);
    });
}

#[test]
fn given_pressure_when_the_first_frame_is_corrupt_then_no_ack_is_sent() {
    use crate::device::pressure::Action;
    with_slots(false, |k| {
        let probe = configure(k);
        k.calls.download = download;
        let mut requests = Vec::new();
        let mut gate = |action: Action<'_>| {
            requests.push(match action {
                Action::Reserve => 0,
                Action::Grant(event) => event,
                Action::Ack(..) => panic!("unverified acknowledgment"),
            });
            true
        };
        let error = dispatch::pressure(k, probe, &mut gate).unwrap_err();
        assert_eq!(error.step, Stage::Protocol);
        assert_eq!(requests, [0, 1]);
        assert_eq!(error.progress.live(), 0);
    });
}
