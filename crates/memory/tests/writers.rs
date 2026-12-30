//! HCVM global writer and column boundary controls. No device execution.

#[path = "writers/map.rs"]
mod map;

use hermeneutic_memory::probe::{INDEX, NEXT, PUBLISHED, QUEUE, ROOT, SCRATCH};
use map::{Fault, Map, Pass, Write};
use std::thread;

const WIDTHS: [u32; 3] = [64, 128, 256];
const OUTPUTS: [(usize, Pass, &[u64]); 4] = [
    (INDEX, Pass::Index, &[4]),
    (SCRATCH, Pass::Step, &[8]),
    (NEXT, Pass::Step, &[1, 8, 2]),
    (QUEUE, Pass::Read, &[1, 8, 2]),
];

// Supply physical marks from block and lane, independently of the
// audit, which decodes a stamp and checks its logical destination.
fn mark(row: u32, width: u32) -> u64 {
    let block = row / width;
    let lane = row % width;
    u64::from(width) << 48 | u64::from(block) << 16 | u64::from(lane)
}

fn complete(slot: usize, pass: Pass, columns: &[u64], rows: u32, width: u32) {
    let map = Map::new(slot, rows, width, true).unwrap();
    assert_eq!(map.columns.len(), columns.len());
    for (field, &bytes) in columns.iter().enumerate() {
        let col = &map.columns[field];
        assert_eq!(col.span.bytes, bytes * u64::from(rows));
        for row in (0..rows).rev() {
            let at = col.span.offset + u64::from(row) * bytes;
            let claim = Write {
                pass,
                at,
                bytes,
                owner: mark(row, width),
            };
            map.record(field, &col.key, claim).unwrap();
        }
    }
    assert_eq!(map.verify(), Ok(()));
}

fn suite(rows: u32) {
    for width in WIDTHS {
        for (slot, pass, columns) in OUTPUTS {
            complete(slot, pass, columns, rows, width);
        }
    }
}

#[test]
fn given_partial_and_whole_blocks_when_every_writer_is_present_then_all_columns_match() {
    [1, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257, 258]
        .into_iter()
        .for_each(suite);
}

#[test]
fn given_a_disabled_queue_empty_batch_or_unreviewed_width_when_mapping_then_refuse() {
    assert_eq!(Map::new(QUEUE, 1, 64, false).err(), Some(Fault::Disabled));
    assert_eq!(Map::new(INDEX, 0, 64, true).err(), Some(Fault::Geometry));
    assert_eq!(Map::new(NEXT, 1, 32, true).err(), Some(Fault::Geometry));
}

fn boundary(reader: bool, capacity: u32) {
    let map = Map::new(NEXT, capacity, 128, reader).unwrap();
    let column = &map.columns[1];
    let mut last = Write {
        pass: Pass::Step,
        at: column.span.offset + 8 * u64::from(capacity - 1),
        bytes: 8,
        owner: mark(capacity - 1, 128),
    };
    assert_eq!(map.record(1, &column.key, last), Ok(()));
    last.at += 8;
    assert_eq!(map.record(1, &column.key, last), Err(Fault::Range));
    assert_eq!(
        Map::new(NEXT, capacity + 1, 128, reader).err(),
        Some(Fault::Capacity)
    );
}

#[test]
fn given_the_priced_maxima_when_addressing_one_more_row_then_fail_before_a_claim() {
    boundary(true, 190_649);
    boundary(false, 381_300);
}

fn ranges(slot: usize) -> Vec<(&'static str, u64, u64)> {
    let map = Map::new(slot, 257, 128, true).unwrap();
    map.columns
        .iter()
        .map(|col| {
            let span = col.span;
            (span.field, span.offset, span.offset + span.bytes)
        })
        .collect()
}

#[test]
fn given_257_rows_when_resolving_the_price_then_reproduce_the_hand_checked_intervals() {
    let fact = [("tag", 0, 257), ("epoch", 264, 2320), ("level", 2320, 2834)];
    assert_eq!(ranges(ROOT), [("word", 0, 112)]);
    assert_eq!(ranges(PUBLISHED), fact);
    assert_eq!(ranges(INDEX), [("row", 0, 1028)]);
    assert_eq!(ranges(SCRATCH), [("mixed", 0, 2056)]);
    assert_eq!(ranges(NEXT), fact);
    assert_eq!(ranges(QUEUE), fact);
}

fn index(row: u32, width: u32) -> Write {
    Write {
        pass: Pass::Index,
        at: u64::from(row) * 4,
        bytes: 4,
        owner: mark(row, width),
    }
}

fn penultimate(width: u32) -> Map {
    let map = Map::new(INDEX, 257, width, true).unwrap();
    for row in 0..256 {
        map.record(0, &map.columns[0].key, index(row, width))
            .unwrap();
    }
    map
}

#[test]
fn given_an_unclaimed_last_lane_when_verifying_then_reject_the_incomplete_map() {
    let map = penultimate(64);
    assert_eq!(map.verify(), Err(Fault::Missing(256)));
}

#[test]
fn given_the_same_lane_twice_when_the_first_mark_is_intact_then_the_duplicate_still_fails() {
    let map = penultimate(128);
    let key = &map.columns[0].key;
    map.record(0, key, index(256, 128)).unwrap();
    assert_eq!(
        map.record(0, key, index(256, 128)),
        Err(Fault::Duplicate(256))
    );
    assert_eq!(map.verify(), Err(Fault::Duplicate(256)));
}

#[test]
fn given_a_foreign_binding_when_addresses_coincide_then_require_the_original_arena() {
    let local = penultimate(64);
    let other = penultimate(64);
    assert_eq!(
        local.record(0, &other.columns[0].key, index(256, 64)),
        Err(Fault::Foreign)
    );
    assert!(local.verify().is_err());
}

#[test]
fn given_a_foreign_operation_when_using_a_live_token_then_refuse_the_writer() {
    let map = penultimate(256);
    let wrong = Write {
        pass: Pass::Read,
        ..index(256, 256)
    };
    assert_eq!(
        map.record(0, &map.columns[0].key, wrong),
        Err(Fault::Foreign)
    );
}

fn foreign(owner: u64) {
    let map = penultimate(64);
    let wrong = Write {
        owner,
        ..index(256, 64)
    };
    let result = map.record(0, &map.columns[0].key, wrong);
    assert_eq!(result.and_then(|()| map.verify()), Err(Fault::Foreign));
}

#[test]
fn given_a_misdirected_inactive_or_wrong_width_lane_when_reading_marks_then_reject_it() {
    foreign(mark(255, 64));
    foreign(mark(257, 64));
    foreign(mark(256, 128));
    foreign(0x0040_0000_0003_0040);
}

fn race(width: u32) {
    let map = penultimate(width);
    let key = &map.columns[0].key;
    let last = index(256, width);
    let other = Write {
        owner: mark(255, width),
        ..last
    };
    let (a, b) = thread::scope(|scope| {
        let a = scope.spawn(|| map.record(0, key, last));
        let b = scope.spawn(|| map.record(0, key, other));
        (a.join().unwrap(), b.join().unwrap())
    });
    let collision = Err(Fault::Concurrent(256));
    assert!((a == Ok(()) && b == collision) || (a == collision && b == Ok(())));
    assert_eq!(map.verify(), collision);
}

#[test]
fn given_two_lanes_claiming_the_same_partial_tail_when_racing_then_preserve_the_conflict() {
    WIDTHS.into_iter().for_each(race);
}

#[test]
fn given_partial_misaligned_or_overflowing_writes_when_claiming_then_no_row_is_accepted() {
    let map = penultimate(64);
    let key = &map.columns[0].key;
    let last = index(256, 64);
    assert_eq!(
        map.record(0, key, Write { at: 1, ..last }),
        Err(Fault::Range)
    );
    assert_eq!(
        map.record(0, key, Write { bytes: 2, ..last }),
        Err(Fault::Range)
    );
    assert_eq!(
        map.record(
            0,
            key,
            Write {
                at: u64::MAX,
                ..last
            }
        ),
        Err(Fault::Range)
    );
    assert_eq!(map.record(0, key, index(257, 64)), Err(Fault::Range));
}

#[test]
fn given_contiguous_columns_when_using_the_next_field_token_then_reject_cross_column_aliasing() {
    let map = Map::new(NEXT, 32, 64, true).unwrap();
    let first = Write {
        pass: Pass::Step,
        at: 0,
        bytes: 1,
        owner: mark(0, 64),
    };
    assert_eq!(
        map.record(0, &map.columns[1].key, first),
        Err(Fault::Foreign)
    );
    assert_eq!(
        map.record(0, &map.columns[0].key, Write { at: 32, ..first }),
        Err(Fault::Range)
    );
}

fn immutable(slot: usize) {
    let map = Map::new(slot, 33, 64, true).unwrap();
    assert_eq!(map.verify(), Ok(()));
    let write = Write {
        pass: Pass::Step,
        at: 0,
        bytes: if slot == ROOT { 4 } else { 1 },
        owner: mark(0, 64),
    };
    assert_eq!(
        map.record(0, &map.columns[0].key, write),
        Err(Fault::ReadOnly)
    );
}

#[test]
fn given_the_root_and_published_state_when_a_device_writer_appears_then_refuse() {
    immutable(ROOT);
    immutable(PUBLISHED);
}

fn guards(slot: usize, rows: u32) {
    let mut map = Map::new(slot, rows, 64, true).unwrap();
    for column in &mut map.columns {
        let end = 8 + column.span.bytes as usize;
        column.image[8..end].fill(0x7a);
        assert_eq!(column.check_guards(), Ok(()));
        for at in (0..8).chain(end..end + 8) {
            column.image[at] ^= 1;
            assert_eq!(column.check_guards(), Err(Fault::Guard(at)));
            column.image[at] ^= 1;
        }
        column.image.pop();
        assert_eq!(column.check_guards(), Err(Fault::Range));
    }
}

fn all_guards(rows: u32) {
    for slot in [ROOT, PUBLISHED, INDEX, SCRATCH, NEXT, QUEUE] {
        guards(slot, rows);
    }
}

#[test]
fn given_every_field_including_adjacent_ones_when_either_guard_changes_then_name_the_byte() {
    [1, 31, 32, 33, 257].into_iter().for_each(all_guards);
}

#[test]
fn given_equally_sized_fields_when_the_mirrors_are_exchanged_then_reject_the_foreign_guards() {
    let mut next = Map::new(NEXT, 33, 64, true).unwrap();
    let mut queue = Map::new(QUEUE, 33, 64, true).unwrap();
    std::mem::swap(&mut next.columns[0].image, &mut queue.columns[0].image);
    assert_eq!(next.columns[0].check_guards(), Err(Fault::Guard(4)));
    assert_eq!(queue.columns[0].check_guards(), Err(Fault::Guard(4)));
}
