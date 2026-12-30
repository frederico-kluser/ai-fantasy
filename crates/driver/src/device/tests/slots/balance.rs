//! Compare owned heap blocks and byte counts independently of CUDA handles.
use super::*;
use crate::device::pressure::Action;
use crate::device::probe::{Progress, heap, memory::Trace};
use std::hint::black_box;
use std::io::{Cursor, Read};

#[test]
fn given_host_balance_when_one_buffer_is_retained_then_its_block_and_bytes_remain_visible() {
    let start = heap::totals();
    let held = black_box(vec![0u8; 257]);
    let delta = start.delta();
    assert_eq!((delta.allocations, delta.allocated), (1, 257));
    assert_eq!((delta.frees, delta.released), (0, 0));
    assert!(!delta.balanced());
    drop(held);
    assert!(start.delta().balanced());
}

#[test]
fn given_host_balance_when_equal_bytes_hide_an_extra_block_then_the_control_is_refused() {
    let entire = heap::totals();
    let old = black_box(vec![0u8; 32]);
    let start = heap::totals();
    drop(old);
    let pair = black_box([vec![0u8; 16], vec![0u8; 16]]);
    let delta = start.delta();
    assert_eq!((delta.allocated, delta.released), (32, 32));
    assert_eq!((delta.allocations, delta.frees), (2, 1));
    assert!(!delta.balanced());
    drop(pair);
    assert!(entire.delta().balanced());
}

#[test]
fn given_host_balance_when_hcvm_prices_its_limits_then_no_planning_blocks_survive() {
    for block in [64, 128, 256] {
        for (reader, limit) in [(false, 381_300), (true, 190_649)] {
            let start = heap::totals();
            assert!(Probe::new(0, block, reader).is_err());
            assert!(Probe::new(limit, block, reader).is_ok());
            assert!(Probe::new(limit + 1, block, reader).is_err());
            let delta = start.delta();
            assert!(delta.balanced(), "{delta:?}");
        }
    }
}

#[test]
fn given_host_balance_when_hcvm_closes_then_all_columns_are_freed_with_or_without_reader() {
    for block in [64, 128, 256] {
        for (reader, count) in [(false, 5), (true, 6)] {
            for rows in [1, 31, 32, 33] {
                let probe = Probe::new(rows, block, reader).unwrap();
                let launches = attempt(probe, |k| measure(k, probe, || true)).unwrap();
                assert_eq!(launches, probe.launches());
                paired(count);
            }
        }
    }
}

#[test]
fn given_host_balance_when_hcpr_runs_all_commands_then_the_single_root_is_released() {
    for block in [64, 128, 256] {
        let probe = Probe::publication(block).unwrap();
        let launches = attempt(probe, |k| dispatch::publication(k, probe, || true)).unwrap();
        assert_eq!(launches, 64);
        paired(1);
    }
}

#[test]
fn given_host_balance_when_hcq6_counts_or_emits_then_both_paths_return_the_page() {
    for block in [64, 128, 256] {
        for (items, limit) in [(63, 64), (64, 64), (65, 64), (65, 65)] {
            let probe = Probe::capacity(block, items, limit, 0).unwrap();
            let launches = attempt(probe, |k| dispatch::capacity(k, probe, || true)).unwrap();
            assert_eq!(launches, probe.launches());
            paired(1);
        }
    }
}

#[test]
fn given_host_balance_when_hcvm_reservation_fails_then_only_obtained_buffers_are_freed() {
    let probe = probe(true);
    let fault = attempt(probe, |k| {
        k.calls.allocate = fail_third;
        measure(k, probe, || true)
    })
    .unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Allocate, 41));
    closed(fault.progress);
    paired(2);
}

#[test]
fn given_host_balance_when_hcpr_is_cancelled_then_all_confirmed_frames_are_reclaimed() {
    let probe = Probe::publication(128).unwrap();
    let fault = attempt(probe, |k| {
        dispatch::pressure(k, probe, &mut |action| !matches!(action, Action::Grant(47)))
    })
    .unwrap_err();
    assert_eq!(fault.step, Stage::Permit);
    assert_eq!(fault.progress.program.launches, 46);
    closed(fault.progress);
    paired(1);
}

#[test]
fn given_host_balance_when_hcq6_is_interrupted_then_each_acquired_page_is_returned() {
    for injection in 1..=6 {
        let probe = Probe::capacity(128, 64, 64, injection).unwrap();
        let fault = attempt(probe, |k| dispatch::capacity(k, probe, || true)).unwrap_err();
        assert_eq!(fault.step, Stage::InjectedCapacity);
        assert_eq!(fault.code, -600 - injection as i32);
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(fault.progress.release, [0; 5]);
        assert_eq!(
            calls_named("closed_event").len(),
            2 * usize::from(injection >= 4)
        );
        assert_eq!(
            calls_named("closed_stream").len(),
            usize::from(injection >= 4)
        );
        paired(usize::from(injection != 1));
    }
}

#[test]
fn given_host_balance_when_an_event_fails_then_the_drain_precedes_release() {
    let probe = Probe::publication(128).unwrap();
    let fault = attempt(probe, |k| {
        k.calls.wait = fail_after_warmup;
        k.calls.drain = drained;
        dispatch::publication(k, probe, || true)
    })
    .unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Wait, 42));
    assert!(fault.progress.fallback);
    closed(fault.progress);
    paired(1);
    CALLS.with_borrow(|log| {
        let tail = log[log.len() - 6..].iter().map(|entry| entry.0);
        assert!(tail.eq([
            "wait",
            "drain",
            "closed_event",
            "closed_event",
            "closed_stream",
            "release"
        ]));
    });
}

#[test]
fn given_host_balance_when_drain_also_fails_then_deferred_cleanup_does_not_count() {
    let probe = Probe::publication(128).unwrap();
    let fault = attempt(probe, |k| {
        k.calls.wait = fail_after_warmup;
        k.calls.drain = fail_after_wait;
        dispatch::publication(k, probe, || true)
    })
    .unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Wait, 42));
    assert_eq!(fault.progress.release, [43, -2, -2, -2, -2]);
    assert_eq!(fault.progress.live(), 4);
    assert_eq!(calls_named("allocate").len(), 1);
    assert!(calls_named("release").is_empty());
    assert!(calls_named("closed_event").is_empty());
    assert!(calls_named("closed_stream").is_empty());
}

#[test]
fn given_host_balance_when_the_driver_refuses_to_free_then_the_buffer_remains_unconfirmed() {
    let probe = Probe::capacity(128, 64, 64, 0).unwrap();
    let fault = attempt(probe, |k| {
        k.calls.release = refuse;
        dispatch::capacity(k, probe, || true)
    })
    .unwrap_err();
    assert_eq!((fault.step, fault.code), (Stage::Free, 1));
    assert_eq!(fault.progress.release, [0, 0, 0, 0, 1]);
    assert_eq!(fault.progress.live(), 1);
    paired(1);
}

thread_local! {
    static READS: RefCell<Cursor<Vec<u8>>> = RefCell::default();
}

// Prepare the independent snapshots outside the measurement window.
fn snapshots(probe: Probe) -> Vec<u8> {
    let block = Job::Memory(probe).block();
    if probe.is_publication() {
        return publication::fixture::reference(block)
            .into_iter()
            .flatten()
            .flat_map(u32::to_le_bytes)
            .collect();
    }
    if let Some(c) = probe.capacity_job() {
        return (1..=probe.launches())
            .flat_map(|op| capacity::fixture::reference(block, c.items, c.limit, op))
            .flat_map(u32::to_le_bytes)
            .collect();
    }
    probe.answer(Trace::default())[Trace::BYTES..].to_vec()
}

unsafe extern "C" fn snapshot(host: Raw, _: u64, bytes: usize) -> i32 {
    if host.is_null() || bytes == 0 {
        return -1;
    }
    // SAFETY: the download wrapper passes one exclusive initialized output
    // slice with exactly this extent. No pointer survives the synchronous copy.
    let dest = unsafe { std::slice::from_raw_parts_mut(host.cast::<u8>(), bytes) };
    READS.with_borrow_mut(|input| i32::from(input.read_exact(dest).is_err()))
}

extern "C" fn discard(_: u64, host: *const c_void, bytes: usize) -> i32 {
    i32::from(host.is_null() || bytes == 0)
}

unsafe extern "C" fn handle(out: *mut Raw, flags: u32) -> i32 {
    let tag = CALLS.with_borrow(|log| log.len() + 1);
    // SAFETY: exclusive output supplied by stream/event creation. Opaque tags
    // are compared only and never dereferenced.
    unsafe { out.write(ptr::without_provenance_mut(tag)) };
    note("handle", tag as u64, 0) + i32::from(flags != 1)
}

extern "C" fn close_event(event: Raw) -> i32 {
    note("closed_event", event.addr() as u64, 0) + valid(event)
}

extern "C" fn close_stream(stream: Raw) -> i32 {
    note("closed_stream", stream.addr() as u64, 0) + valid(stream)
}

extern "C" fn fail_after_wait() -> i32 {
    i32::from(calls_named("wait").len() >= 3) * 43
}

fn attempt(
    probe: Probe,
    run: impl FnOnce(&mut Kernel<'_, '_>) -> Result<dispatch::Output, Fault>,
) -> Result<u32, Fault> {
    READS.set(Cursor::new(snapshots(probe)));
    let (start, result) = with_slots(false, |k| {
        // Neither the call log nor fixture bytes may affect the heap balance.
        CALLS.set(Vec::with_capacity(128));
        k.session.job = Job::Memory(probe);
        k.calls.create = handle;
        k.calls.stream_create = handle;
        k.calls.destroy = close_event;
        k.calls.stream_destroy = close_stream;
        k.calls.upload = discard;
        k.calls.download = snapshot;
        let start = heap::totals();
        let result = run(k).map(|output| {
            closed(output.progress);
            assert_eq!(probe.verify(&output.bytes), Ok(()));
            let held = start.delta();
            assert_eq!(held.allocations - held.frees, 1);
            assert_eq!(held.allocated - held.released, output.bytes.capacity());
            output.progress.program.launches
        });
        (start, result)
    });
    let delta = start.delta();
    assert!(delta.balanced(), "{delta:?}");
    READS.set(Cursor::default());
    result
}

fn closed(progress: Progress) {
    assert_eq!(progress.release, [0; 5]);
    assert_eq!(progress.live(), 0);
    assert_eq!(calls_named("closed_event").len(), 2);
    assert_eq!(calls_named("closed_stream").len(), 1);
}

// Check individual addresses as well as the aggregate Resource::Buffer bit.
fn paired(expected: usize) {
    let mut handles = calls_named("handle");
    handles.reverse();
    let removed = CALLS.with_borrow(|log| {
        log.iter()
            .filter(|entry| matches!(entry.0, "closed_event" | "closed_stream"))
            .map(|entry| (entry.1, entry.2))
            .collect::<Vec<_>>()
    });
    assert_eq!(handles, removed);
    let mut obtained = calls_named("allocate");
    let mut retired = calls_named("release");
    assert_eq!(obtained.len(), expected);
    obtained.sort();
    retired.sort();
    assert!(obtained.windows(2).all(|pair| pair[0].0 != pair[1].0));
    assert!(
        obtained
            .iter()
            .map(|entry| entry.0)
            .eq(retired.iter().map(|entry| entry.0))
    );
}
