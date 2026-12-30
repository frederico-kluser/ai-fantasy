//! Extents, fill and single release of the secondary buffers. The callbacks
//! keep a call log and hand out tags that are never dereferenced.

use super::*;
use crate::device::probe::Probe;
use crate::device::probe::dispatch::{Slots, measure};
use crate::device::probe::memory::{INDEX, NEXT, PUBLISHED, QUEUE, ROOT};
use hermeneutic_schema::batch::CANARY;
use hermeneutic_schema::memory::{self as wire, Operation};
use std::cell::RefCell;

type Call = (&'static str, u64, usize);

thread_local! {
    static CALLS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
    static RECORD: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn note(name: &'static str, address: u64, bytes: usize) -> i32 {
    CALLS.with_borrow_mut(|calls| calls.push((name, address, bytes)));
    0
}

fn calls_named(name: &str) -> Vec<(u64, usize)> {
    CALLS.with_borrow(|calls| {
        let named = calls.iter().filter(|(kind, ..)| *kind == name);
        named
            .map(|(_, address, bytes)| (*address, *bytes))
            .collect()
    })
}

unsafe extern "C" fn allocate(address: *mut u64, bytes: usize) -> i32 {
    let tag = CALLS.with_borrow(|calls| (calls.len() as u64 + 1) << 32);
    // SAFETY: unique device-address slot supplied by the wrapper.
    unsafe { address.write(tag) };
    note("allocate", tag, bytes)
}
extern "C" fn release(address: u64) -> i32 {
    note("release", address, 0)
}
extern "C" fn fill(address: u64, value: u8, bytes: usize) -> i32 {
    note("fill", address, bytes) + i32::from(value != CANARY)
}
unsafe extern "C" fn upload(address: u64, host: *const c_void, bytes: usize) -> i32 {
    // SAFETY: the wrapper passes one initialized slice of this exact length.
    let data = unsafe { std::slice::from_raw_parts(host.cast::<u8>(), bytes) };
    RECORD.set(data.to_vec());
    note("upload", address, bytes)
}
extern "C" fn download(_: Raw, address: u64, bytes: usize) -> i32 {
    note("download", address, bytes)
}

fn probe(reader: bool) -> Probe {
    Probe::new(33, 128, reader).unwrap()
}

fn with_slots<T>(reader: bool, verify: impl FnOnce(&mut Kernel<'_, '_>) -> T) -> T {
    CALLS.set(Vec::new());
    with_kernel(|k, _| {
        k.session.job = Job::Memory(probe(reader));
        k.calls.allocate = allocate;
        k.calls.release = release;
        k.calls.fill = fill;
        k.calls.upload = upload;
        k.calls.download = download;
        verify(k)
    })
}

#[test]
fn given_a_plan_line_when_reserved_then_the_driver_receives_its_extent_and_the_fill_covers_it() {
    with_slots(true, |k| {
        k.reserve(INDEX).unwrap();
        k.reserve(NEXT).unwrap();

        // 33 indexes of four bytes and 376 bytes of padded rows.
        assert_eq!(calls_named("allocate"), [(1 << 32, 132), (3 << 32, 376)]);
        assert_eq!(calls_named("fill"), calls_named("allocate"));
    });
}

#[test]
fn given_an_occupied_or_unplanned_slot_when_reserved_then_the_driver_is_not_called() {
    with_slots(false, |k| {
        k.reserve(INDEX).unwrap();

        assert!(k.reserve(INDEX).is_err());
        assert!(k.reserve(QUEUE).is_err());
        assert!(k.reserve(QUEUE + 1).is_err());
        assert_eq!(calls_named("allocate").len(), 1);
    });
}

#[test]
fn given_a_wrong_extent_or_a_dead_slot_when_copying_then_no_address_reaches_the_driver() {
    with_slots(true, |k| {
        k.reserve(PUBLISHED).unwrap();

        assert!(k.write(PUBLISHED, &[0; 375]).is_err());
        assert!(k.read(PUBLISHED, &mut [0; 377]).is_err());
        assert!(k.write(NEXT, &[0; 376]).is_err());
        k.retire(PUBLISHED).unwrap();
        assert!(k.retire(PUBLISHED).is_err());
        assert!(k.write(PUBLISHED, &[0; 376]).is_err());
        assert!(calls_named("upload").is_empty());
        assert_eq!(calls_named("release"), [(1 << 32, 0)]);
    });
}

#[test]
fn given_live_and_released_buffers_when_pointing_then_only_the_live_ones_reach_the_record() {
    with_slots(true, |k| {
        k.allocate(probe(true).bytes(ROOT)).unwrap();
        k.reserve(PUBLISHED).unwrap();
        k.reserve(INDEX).unwrap();
        k.retire(INDEX).unwrap();
        k.point(Operation::Read).unwrap();

        let word = |at: usize| {
            RECORD.with_borrow(|r| u32::from_le_bytes(r[4 * at..4 * at + 4].try_into().unwrap()))
        };
        let high = |column: usize| word(wire::HEADER + 2 * column + 1);
        assert_eq!(calls_named("upload"), [(1 << 32, 112)]);
        assert_eq!(word(2), Operation::Read as u32);
        assert_eq!([high(wire::PUBLISHED), high(wire::INDEX)], [2, 0]);
    });
}

#[test]
fn given_an_interrupted_probe_when_released_then_each_buffer_is_freed_once_and_the_root_last() {
    with_slots(true, |k| {
        k.allocate(probe(true).bytes(ROOT)).unwrap();
        k.reserve(PUBLISHED).unwrap();
        k.reserve(INDEX).unwrap();

        assert_eq!(k.release(), 0);
        assert_eq!(
            calls_named("release"),
            [(2 << 32, 0), (4 << 32, 0), (1 << 32, 0)]
        );
        assert_eq!(k.release(), -1);
        assert_eq!(calls_named("release").len(), 3);
    });
}

/// Every buffer fails with its own code, the tag of its address.
extern "C" fn refuse(address: u64) -> i32 {
    release(address) + (address >> 32) as i32
}

#[test]
fn given_releases_that_fail_when_the_probe_closes_then_all_are_tried_and_the_first_code_is_kept() {
    with_slots(true, |k| {
        k.allocate(probe(true).bytes(ROOT)).unwrap();
        k.reserve(PUBLISHED).unwrap();
        k.reserve(INDEX).unwrap();
        k.calls.release = refuse;

        assert_eq!(k.release(), 2);
        assert_eq!(
            calls_named("release"),
            [(2 << 32, 0), (4 << 32, 0), (1 << 32, 0)]
        );
    });
}

#[test]
fn given_a_missing_rss_reading_when_measuring_then_no_allocation_is_attempted() {
    with_slots(false, |k| {
        k.rss = || None;
        let fault = measure(k, probe(false), || true).unwrap_err();
        assert_eq!((fault.step, fault.code), (Stage::Memory, -1));
        assert!(calls_named("allocate").is_empty());
    });
}

#[test]
fn given_a_whole_measurement_when_it_ends_then_every_allocation_was_released() {
    for (reader, buffers) in [(false, 5), (true, 6)] {
        with_slots(reader, |k| {
            let output = measure(k, probe(reader), || true).unwrap();
            let trace = probe(reader).trace(&output.bytes);
            assert_eq!(trace.resident, [4096; 6]);

            let base = |calls: Vec<(u64, usize)>| -> std::collections::BTreeSet<u64> {
                calls.into_iter().map(|(address, _)| address).collect()
            };
            assert_eq!(base(calls_named("allocate")).len(), buffers);
            assert_eq!(base(calls_named("allocate")), base(calls_named("release")));
            assert_eq!(calls_named("release").len(), buffers);
            assert_eq!(output.progress.live(), 0);
        });
    }
}

#[test]
fn given_another_job_when_a_slot_is_requested_then_it_is_refused() {
    with_kernel(|k, _| {
        assert!(k.reserve(INDEX).is_err());
        assert!(k.point(Operation::Index).is_err());
    });
}

#[test]
fn given_a_warm_arena_when_reused_then_only_three_bases_are_allocated_and_freed() {
    with_slots(false, |k| {
        let probe = Probe::arenas(64).unwrap();
        k.session.job = Job::Memory(probe);
        k.calls.fill = marked;
        let output = dispatch::arenas(k, probe, || true).unwrap();
        assert_eq!(output.progress.program.launches, 10_002);
        let allocated = calls_named("allocate");
        assert_eq!(allocated.len(), 3);
        assert!(allocated.iter().all(|(_, len)| *len == 2 << 20));
        let mut bases = calls_named("release");
        bases.sort();
        assert_eq!(
            bases,
            allocated
                .iter()
                .map(|(base, _)| (*base, 0))
                .collect::<Vec<_>>()
        );
    });
}

extern "C" fn marked(address: u64, value: u8, bytes: usize) -> i32 {
    note("marker", address, bytes) + i32::from(![CANARY, 0x11, 0x22, 0x33, 0x44].contains(&value))
}

unsafe extern "C" fn fail_third(address: *mut u64, bytes: usize) -> i32 {
    if calls_named("allocate").len() == 2 {
        return 41;
    }
    // SAFETY: forward the same exclusive output pointer to the test allocator.
    unsafe { allocate(address, bytes) }
}

extern "C" fn fail_after_warmup(_: Raw) -> i32 {
    note("wait", 0, 0);
    if calls_named("wait").len() == 3 {
        42
    } else {
        0
    }
}

extern "C" fn drained() -> i32 {
    note("drain", 0, 0)
}

#[test]
fn given_a_failed_arena_reservation_when_aborted_then_only_obtained_pages_are_released() {
    with_slots(false, |k| {
        let probe = Probe::arenas(64).unwrap();
        k.session.job = Job::Memory(probe);
        k.calls.allocate = fail_third;
        let fault = dispatch::arenas(k, probe, || true).unwrap_err();
        assert_eq!((fault.step, fault.code), (Stage::Allocate, 41));
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(calls_named("release").len(), 2);
    });
}

#[test]
fn given_a_failed_arena_event_when_aborted_then_drain_precedes_release_and_reuse_stops() {
    with_slots(false, |k| {
        let probe = Probe::arenas(64).unwrap();
        k.session.job = Job::Memory(probe);
        k.calls.fill = marked;
        k.calls.wait = fail_after_warmup;
        k.calls.drain = drained;
        let fault = dispatch::arenas(k, probe, || true).unwrap_err();
        assert_eq!((fault.step, fault.code), (Stage::Wait, 42));
        assert_eq!(fault.progress.program.launches, 2);
        assert_eq!(fault.progress.live(), 0);
        assert_eq!(calls_named("wait").len(), 3);
        assert!(calls_named("download").is_empty());
        let tail =
            CALLS.with_borrow(|log| log.iter().rev().take(5).map(|v| v.0).collect::<Vec<_>>());
        assert_eq!(tail, ["release", "release", "release", "drain", "wait"]);
    });
}

fn denied_page(permits: usize) -> usize {
    with_slots(false, |k| {
        let probe = Probe::arenas(64).unwrap();
        k.session.job = Job::Memory(probe);
        k.calls.fill = marked;
        let mut grants = 0..permits;
        let fault = dispatch::arenas(k, probe, || grants.next().is_some()).unwrap_err();
        assert_eq!(fault.step, Stage::Permit);
        assert_eq!(fault.progress.live(), 0);
        calls_named("allocate").len()
    })
}

#[test]
fn given_a_denied_arena_permit_when_reserving_then_no_later_page_is_obtained() {
    assert_eq!([0, 1, 2].map(denied_page), [0, 1, 2]);
}

#[test]
fn given_an_arena_column_when_outside_its_page_or_misaligned_then_no_pointer_is_issued() {
    use hermeneutic_memory::{
        arena::{Access::Write, Arena, Class},
        probe::PAGE,
    };
    let mut arena = Arena::<2>::new(Class::Temporary, PAGE);
    let leading = arena.reserve(1, 1).unwrap();
    let unaligned = arena.reserve(8, 1).unwrap();
    let mut oversized = Arena::<1>::new(Class::Temporary, PAGE + 8);
    let beyond = oversized.reserve(PAGE + 1, 1).unwrap();
    let page = Buffer {
        address: 256,
        len: PAGE as usize,
    };

    arena.bind(page.address).unwrap();
    oversized.bind(page.address).unwrap();
    assert!(
        page.column(&arena, &leading.handle(), Write, (8, 8))
            .is_err()
    );
    assert!(
        page.column(&arena, &unaligned.handle(), Write, (8, 8))
            .is_err()
    );
    assert!(page.view(&oversized, &beyond.handle(), Write).is_err());
}

#[test]
fn given_arena_reuse_when_the_last_slot_expires_then_the_ledger_proves_every_refusal() {
    with_slots(false, |k| {
        let probe = Probe::arenas(64).unwrap();
        k.session.job = Job::Memory(probe);
        k.calls.fill = marked;
        let output = dispatch::arenas(k, probe, || true).unwrap();
        let report = probe.arena_report(&output.bytes).unwrap();

        assert!(report.contains("slot=3 offset=776 first_generation=18446744073709541615 last_generation=18446744073709551615 refused=10000 retired=1"));
        assert!(report.ends_with("cycles=10000 allocations_before=3 allocations_after=3"));
        assert_eq!(calls_named("upload").len(), 4);
    });
}

#[test]
fn given_a_reused_arena_column_when_the_key_is_stale_or_narrowed_then_no_pointer_is_issued() {
    use hermeneutic_memory::{
        arena::{
            Access::{Read, Write},
            Arena, Class,
        },
        probe::PAGE,
    };
    let page = Buffer {
        address: 256,
        len: PAGE as usize,
    };
    let mut arena = Arena::<1>::new(Class::Temporary, PAGE);
    arena.bind(page.address).unwrap();
    let first = arena.reserve(8, 8).unwrap();
    let old = first.handle();
    let address = page.column(&arena, &old, Write, (8, 8)).unwrap();
    arena.retire(first, 7).unwrap();
    assert!(page.column(&arena, &old, Read, (8, 8)).is_err());
    arena.complete(7);
    let second = arena.reserve(8, 8).unwrap();
    let current = second.handle();

    assert_eq!(page.column(&arena, &current, Write, (8, 8)), Ok(address));
    assert!(page.column(&arena, &old, Write, (8, 8)).is_err());
    assert!(page.column(&arena, &old.read_only(), Read, (8, 8)).is_err());
    assert!(
        page.column(&arena, &current.write_only(), Read, (8, 8))
            .is_err()
    );
}

#[test]
fn given_a_valid_arena_key_when_the_backing_page_is_swapped_then_all_views_are_rejected() {
    use hermeneutic_memory::{
        arena::{
            Access::{Read, Write},
            Arena, Class,
        },
        probe::PAGE,
    };
    let actual = Buffer {
        address: PAGE,
        len: PAGE as usize,
    };
    let swapped = Buffer {
        address: 2 * PAGE,
        len: PAGE as usize,
    };
    let mut map = Arena::<1>::new(Class::Temporary, PAGE);
    let owner = map.reserve(8, 8).unwrap();
    let key = owner.handle();
    assert!(actual.view(&map, &key, Write).is_err());
    map.bind(actual.address).unwrap();

    assert_eq!(actual.view(&map, &key, Read), Ok(PAGE));
    assert!(swapped.view(&map, &key, Write).is_err());
    assert!(swapped.column(&map, &key, Read, (8, 8)).is_err());
    map.retire(owner, 1).unwrap();
    map.complete(1);
    assert_eq!(actual.page_base(&map), Ok(PAGE));
    assert!(swapped.page_base(&map).is_err());
}

unsafe extern "C" fn misaligned_page(address: *mut u64, bytes: usize) -> i32 {
    // SAFETY: unique output pointer supplied by the test allocator.
    unsafe { address.write(8) };
    note("allocate", 8, bytes)
}

#[test]
fn given_an_invalid_transfer_page_when_opening_an_arena_then_no_root_upload_occurs() {
    with_slots(false, |k| {
        let probe = Probe::arenas(64).unwrap();
        k.session.job = Job::Memory(probe);
        k.calls.allocate = misaligned_page;
        let fault = dispatch::arenas(k, probe, || true).unwrap_err();

        assert_eq!(fault.step, Stage::Allocate);
        assert!(calls_named("upload").is_empty());
        assert_eq!(calls_named("release"), [(8, 0)]);
    });
}

mod balance;
mod capacity;
mod publication;
