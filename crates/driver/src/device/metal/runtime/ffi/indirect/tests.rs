//! Host-only examples for a five-row layout. No Objective-C calls.
use super::*;
use crate::device::probe::Probe;
use hermeneutic_schema::memory::Operation;

const INDEX: Ranges = [
    Some((4096, 112)),
    Some((8192, 64)),
    Some((12288, 20)),
    None,
    None,
    None,
];
const STEP: Ranges = [
    INDEX[0],
    INDEX[1],
    INDEX[2],
    Some((16384, 64)),
    Some((20480, 40)),
    None,
];
const READ: Ranges = [INDEX[0], INDEX[1], None, STEP[3], None, Some((24576, 64))];

fn record(op: Operation, slots: Ranges) -> [u32; WORDS] {
    Probe::new(5, 64, slots[5].is_some())
        .unwrap()
        .record(op, |i| slots[i].map_or(0, |r| r.0))
        .unwrap()
}

#[test]
fn given_an_index_when_encoding_then_only_the_permutation_is_writable() {
    assert_eq!(
        access(5, 64, INDEX, record(Operation::Index, INDEX)),
        Ok([0, 1, 2, 0, 0, 0])
    );
}

#[test]
fn given_two_reader_modes_when_stepping_then_only_scratch_is_read_and_written() {
    let mut queued = STEP;
    queued[5] = READ[5];
    assert_eq!(
        access(5, 64, STEP, record(Operation::Step, STEP)),
        Ok([0, 1, 1, 2, 3, 0])
    );
    assert_eq!(
        access(5, 64, queued, record(Operation::Step, queued)),
        Ok([0, 1, 1, 2, 3, 1])
    );
}

#[test]
fn given_a_reader_when_publishing_then_only_the_reader_queue_is_writable() {
    assert_eq!(
        access(5, 64, READ, record(Operation::Read, READ)),
        Ok([0, 1, 0, 1, 0, 2])
    );
}

#[test]
fn given_a_stale_or_forged_column_when_binding_then_refuse_the_header() {
    let mut stale = record(Operation::Read, READ);
    stale[18] += 8;
    assert!(access(5, 64, READ, stale).is_err());
    assert!(access(5, 64, READ, record(Operation::Step, READ)).is_err());
    assert!(access(5, 128, READ, record(Operation::Read, READ)).is_err());
}

#[test]
fn given_overlapping_ranges_when_the_header_matches_then_still_reject_the_alias() {
    let mut slots = STEP;
    slots[4] = Some((16384 + 56, 40));
    assert!(access(5, 64, slots, record(Operation::Step, slots)).is_err());
}

#[test]
fn given_misaligned_or_abandoned_storage_when_bound_then_no_gpu_access_is_allowed() {
    let mut slots = STEP;
    slots[4] = Some((20481, 40));
    assert!(access(5, 64, slots, record(Operation::Step, slots)).is_err());
    slots[4] = Some((0, 40));
    assert!(access(5, 64, slots, record(Operation::Step, slots)).is_err());
    slots[4] = Some((u64::MAX - 7, 40));
    assert!(access(5, 64, slots, record(Operation::Step, STEP)).is_err());
}

#[test]
fn given_bad_geometry_when_binding_then_fail_before_dispatch() {
    let root = record(Operation::Index, INDEX);
    assert!(access(0, 64, INDEX, root).is_err());
    assert!(access(5, 32, INDEX, root).is_err());
    assert!(access(381301, 64, INDEX, root).is_err());
}

#[test]
fn given_a_missing_or_short_buffer_when_the_root_still_points_at_it_then_reject() {
    let mut slots = STEP;
    let root = record(Operation::Step, STEP);
    slots[4] = None;
    assert!(access(5, 64, slots, root).is_err());
    slots[4] = Some((20480, 39));
    assert!(access(5, 64, slots, root).is_err());
    slots[4] = STEP[4];
    slots[0] = None;
    assert!(access(5, 64, slots, root).is_err());
}

#[test]
fn given_shared_memory_when_sampling_then_preserve_the_three_counters_in_order() {
    let counters = [0, 4 << 30, 1 << 30];
    assert_eq!(usage(true, counters), Ok(counters));
    assert_eq!(usage(false, counters), Err(Error::Unavailable));
    assert_eq!(usage(true, [0, 4 << 30, 0]), Err(Error::Budget));
    assert_eq!(usage(true, [1, 2 << 30, 1]), Err(Error::Budget));
}

#[test]
fn given_a_buffer_when_pricing_then_the_backing_must_cover_the_whole_request() {
    assert_eq!(size(112, 16384), Ok(16384));
    assert!(size(0, 16384).is_err());
    assert!(size(112, 111).is_err());
    assert!(size((16 << 20) + 1, 17 << 20).is_err());
    assert!(size(112, 17 << 20).is_err());
}
