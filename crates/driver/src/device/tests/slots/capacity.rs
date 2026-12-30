//! Exercise the CUDA wrappers with immutable snapshots, without running a kernel.
use super::*;
use crate::device::probe::Difference;
use hermeneutic_memory::{capacity::initial, probe::PAGE};
use std::cell::Cell;

pub(super) mod fixture {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../memory/src/capacity/vectors.rs"
    ));
}

const BASE: u64 = 1 << 32;
thread_local! {
    static CASE: Cell<(u32, u32)> = const { Cell::new((0,0)) };
    static UPLOADS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn capture(address: u64, host: *const c_void, bytes: usize) -> i32 {
    // SAFETY: the upload wrapper supplies an initialized slice of exactly this length.
    let data = unsafe { std::slice::from_raw_parts(host.cast::<u8>(), bytes) };
    UPLOADS.with_borrow_mut(|writes| writes.push(data.to_vec()));
    note("upload", address, bytes)
}

unsafe extern "C" fn snapshot(host: Raw, address: u64, bytes: usize) -> i32 {
    let op = calls_named("download").len() as u32 + 1;
    if host.is_null() || bytes != 512 || op > 2 {
        return -1;
    }
    let (items, limit) = CASE.get();
    let expected = fixture::reference(128, items, limit, op).map(u32::to_le_bytes);
    // SAFETY: exclusive exact-size output supplied by the download wrapper.
    unsafe { ptr::copy_nonoverlapping(expected.as_flattened().as_ptr(), host.cast(), bytes) };
    note("download", address, bytes)
}

extern "C" fn wait(_: Raw) -> i32 {
    note("wait", 0, 0)
}

extern "C" fn finish(_: Raw) -> i32 {
    note("finish", 0, 0)
}

fn configure(k: &mut Kernel<'_, '_>, items: u32, limit: u32, failure: u32) -> Probe {
    let probe = Probe::capacity(128, items, limit, failure).unwrap();
    k.session.job = Job::Memory(probe);
    k.calls.upload = capture;
    k.calls.wait = wait;
    k.calls.finish = finish;
    k.calls.download = snapshot;
    CASE.set((items, limit));
    UPLOADS.set(Vec::new());
    probe
}

fn success(items: u32, limit: u32) {
    with_slots(false, |k| {
        let probe = configure(k, items, limit, 0);
        let mut permits = 0;
        let output = dispatch::capacity(k, probe, || {
            permits += 1;
            true
        })
        .unwrap();
        assert_eq!(permits, 2);
        assert_eq!(output.progress.program.launches, 2);
        assert_eq!(output.progress.live(), 0);
        assert_eq!(output.bytes.len(), 1128);
        assert_eq!(probe.verify(&output.bytes), Ok(()));
        let report = probe.capacity_report(&output.bytes).unwrap();
        assert!(report.contains("prefixes=[0, 11, 28, 47]"));
        assert!(report.contains(&format!("emitted={items}")));
        assert_sequence();
        let root = initial(128, items, limit).map(u32::to_le_bytes);
        UPLOADS.with_borrow(|writes| {
            assert_eq!(writes[0], root.as_flattened());
            assert_eq!(writes[1], 2u32.to_le_bytes());
        });
    });
}

fn assert_sequence() {
    CALLS.with_borrow(|calls| {
        assert_eq!(
            *calls,
            [
                ("allocate", BASE, PAGE as usize),
                ("upload", BASE, 512),
                ("wait", 0, 0),
                ("finish", 0, 0),
                ("download", BASE, 512),
                ("upload", BASE + 8, 4),
                ("wait", 0, 0),
                ("finish", 0, 0),
                ("download", BASE, 512),
                ("release", BASE, 0)
            ]
        )
    });
}

#[test]
fn given_capacity_when_a_batch_fits_then_only_the_opcode_changes_after_count() {
    success(63, 64);
    success(64, 64);
    success(65, 65);
}

#[test]
fn given_capacity_when_one_item_over_then_only_the_verified_count_is_returned() {
    with_slots(false, |k| {
        let probe = configure(k, 65, 64, 0);
        let mut permits = 0;
        let output = dispatch::capacity(k, probe, || {
            permits += 1;
            true
        })
        .unwrap();
        assert_eq!(permits, 2);
        assert_eq!(output.progress.program.launches, 1);
        assert_eq!(output.bytes.len(), 616);
        assert_eq!(probe.verify(&output.bytes), Ok(()));
        let report = probe.capacity_report(&output.bytes).unwrap();
        assert!(report.contains("requested=65 available=64"));
        assert!(report.contains("emitted=0"));
        assert!(report.contains("producer=3"));
        assert_eq!(calls_named("upload"), [(BASE, 512)]);
        assert_eq!(calls_named("download"), [(BASE, 512)]);
        assert_eq!(calls_named("release"), [(BASE, 0)]);
    });
    success(65, 65);
}

fn injection(number: u32) {
    with_slots(false, |k| {
        let probe = configure(k, 64, 64, number);
        let mut permits = 0;
        let failure = dispatch::capacity(k, probe, || {
            permits += 1;
            true
        })
        .unwrap_err();
        let counted = u32::from(number >= 4);
        assert_eq!(failure.step, Stage::InjectedCapacity);
        assert_eq!(failure.code, -600 - number as i32);
        assert_eq!(failure.progress.program.launches, counted);
        assert_eq!(failure.progress.live(), 0);
        assert_eq!(failure.progress.release, [0; 5]);
        assert_eq!(permits, 1 + counted);
        assert_eq!(calls_named("allocate").len(), usize::from(number != 1));
        assert_eq!(calls_named("release").len(), usize::from(number != 1));
        assert_eq!(calls_named("upload").len(), counted as usize);
        assert_eq!(calls_named("download").len(), counted as usize);
    });
}

#[test]
fn given_capacity_when_each_reservation_or_reading_fails_then_recover_in_a_fresh_session() {
    for n in 1..=5 {
        injection(n);
        success(64, 64);
    }
}

#[test]
fn given_capacity_when_the_adapter_is_lost_then_end_after_one_confirmed_launch() {
    injection(6);
}

#[test]
fn given_capacity_when_the_second_permit_is_denied_then_release_without_emission() {
    with_slots(false, |k| {
        let probe = configure(k, 64, 64, 0);
        let mut permits = 0;
        let fault = dispatch::capacity(k, probe, || {
            permits += 1;
            permits == 1
        })
        .unwrap_err();
        assert_eq!(fault.step, Stage::Permit);
        assert_eq!(fault.progress.program.launches, 1);
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(calls_named("upload"), [(BASE, 512)]);
    });
}

#[test]
fn given_capacity_when_the_count_is_corrupt_then_stop_before_reserving_output() {
    with_slots(false, |k| {
        let probe = configure(k, 64, 64, 0);
        k.calls.download = download;
        let fault = dispatch::capacity(k, probe, || true).unwrap_err();
        assert_eq!((fault.step, fault.code), (Stage::Protocol, 104));
        assert_eq!(fault.progress.program.launches, 1);
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(calls_named("upload"), [(BASE, 512)]);
    });
}

#[test]
fn given_capacity_when_the_reply_or_a_trace_is_damaged_then_the_supervisor_refuses_it() {
    with_slots(false, |k| {
        let probe = configure(k, 64, 64, 0);
        let job = Job::Memory(probe);
        let mut out = dispatch::capacity(k, probe, || true).unwrap();
        let p = &mut out.progress;
        p.created |= 3;
        p.closed |= 3;
        assert_eq!(job.verify(&out.bytes, p), Ok(()));
        assert_eq!(job.verify(&out.bytes[..616], p), Err(Difference::Size));
        assert!(probe.capacity_report(&out.bytes[..616]).is_none());
        let injected = Job::Memory(Probe::capacity(128, 64, 64, 1).unwrap());
        assert!(injected.verify(&out.bytes, p).is_err());
        p.program.launches = 1;
        assert_eq!(job.verify(&out.bytes, p), Err(Difference::Completion));
        p.program.launches = 2;
        p.free -= 1;
        assert_eq!(job.verify(&out.bytes, p), Err(Difference::Baseline));
        p.free += 1;
        let at = 104 + 512 + 32 * 4;
        out.bytes[at] ^= 1;
        assert_eq!(job.verify(&out.bytes, p), Err(Difference::Field(at)));
    });
}

unsafe extern "C" fn competed(free: *mut usize, total: *mut usize) -> i32 {
    let remaining = if calls_named("memory").len() < 2 {
        5usize << 30
    } else {
        2usize << 30
    };
    // SAFETY: the wrapper supplies two disjoint initialized size_t slots.
    unsafe {
        free.write(remaining);
        total.write(7 << 30);
    }
    note("memory", 0, 0)
}

#[test]
fn given_capacity_when_the_real_reading_drops_after_count_then_never_confuse_it_with_injection() {
    with_slots(false, |k| {
        let probe = configure(k, 64, 64, 5);
        k.session.table.free = competed;
        let fault = dispatch::capacity(k, probe, || true).unwrap_err();
        assert_eq!(fault.step, Stage::Memory);
        assert_eq!(fault.progress.program.launches, 1);
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(calls_named("upload").len(), 1);
    });
}

#[test]
fn given_capacity_when_replaying_the_seed_or_an_opcode_then_only_one_of_each_can_cross() {
    use dispatch::Capacity;
    with_slots(false, |k| {
        configure(k, 64, 64, 0);
        let root = initial(128, 64, 64).map(u32::to_le_bytes);
        k.allocate(512).unwrap();
        assert_eq!(k.upload(root.as_flattened()), Err(-1));
        k.bind_capacity().unwrap();
        assert!(k.bind_capacity().is_err());
        assert!(k.reserve_output(64).is_err());
        assert!(k.emit_opcode().is_err());
        k.data.address += 256;
        assert_eq!(k.upload(root.as_flattened()), Err(-1));
        k.data.address -= 256;
        k.upload(root.as_flattened()).unwrap();
        k.uploaded().unwrap();
        assert_eq!(k.upload(root.as_flattened()), Err(-1));
        assert!(k.emit_opcode().is_err());
        assert!(k.reserve_output(63).is_err());
        k.reserve_output(64).unwrap();
        assert_eq!(k.upload(root.as_flattened()), Err(-1));
        k.emit_opcode().unwrap();
        k.uploaded().unwrap();
        assert!(k.emit_opcode().is_err());
        assert_eq!(calls_named("upload"), [(BASE, 512), (BASE + 8, 4)]);
        assert_eq!(k.release(), 0);
    });
}
