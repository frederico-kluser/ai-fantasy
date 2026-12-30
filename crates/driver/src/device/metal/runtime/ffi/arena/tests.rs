//! Host-only cases. Device tags are compared only, never passed to Metal.
use super::*;
use crate::device::probe::Probe;
use hermeneutic_schema::memory::Operation::{Index, Read, Step};

fn device() -> Id {
    std::ptr::without_provenance_mut(1)
}

fn other() -> Id {
    std::ptr::without_provenance_mut(2)
}

fn pages() -> [Page; 3] {
    [0x1_0000_0000, 0x2_0000_0000, 0x3_0000_0000].map(|base| Page {
        owner: device(),
        base,
        len: PAGE as usize,
    })
}

#[test]
fn given_exact_pages_when_building_the_record_then_all_columns_match_the_common_layout() {
    let [root, persistent, temporary] = pages().map(|page| page.base);
    let bases = [
        root,
        persistent,
        persistent + 48,
        persistent + 24,
        temporary + 776,
        0,
    ];
    for block in [64, 128, 256] {
        let probe = Probe::arenas(block).unwrap();
        for op in [Index, Step] {
            let expected = probe
                .record(op, |slot| bases[slot])
                .unwrap()
                .map(u32::to_le_bytes);
            let actual = header(pages(), op, block).unwrap();
            assert_eq!(actual.as_slice(), expected.as_flattened());
        }
    }
}

#[test]
fn given_an_unplanned_operation_or_geometry_when_building_then_no_root_is_returned() {
    assert_eq!(header(pages(), Read, 64), Err(Error::Input));
    assert_eq!(header(pages(), Step, 0), Err(Error::Input));
    assert_eq!(header(pages(), Index, 63), Err(Error::Input));
    assert_eq!(header(pages(), Step, 512), Err(Error::Input));
}

#[test]
fn given_each_page_when_its_extent_or_origin_is_invalid_then_refuse_the_whole_set() {
    for slot in 0..3 {
        let mut pages = pages();
        pages[slot].len -= 1;
        assert_eq!(header(pages, Step, 64), Err(Error::Input));
        pages[slot].len += 2;
        assert_eq!(header(pages, Step, 64), Err(Error::Input));
        pages[slot].len -= 1;
        for base in [0, 8, u64::MAX - 255] {
            pages[slot].base = base;
            assert_eq!(header(pages, Step, 64), Err(Error::Input));
        }
    }
}

#[test]
fn given_three_independent_page_orders_when_ranges_overlap_then_refuse_even_one_alignment_unit() {
    for (left, right) in [(0, 1), (0, 2), (1, 2)] {
        let mut pages = pages();
        pages[left].base = pages[right].base + PAGE;
        assert!(header(pages, Index, 128).is_ok());
        pages[left].base -= 256;
        assert_eq!(header(pages, Index, 128), Err(Error::Input));
        pages[left].base = pages[right].base;
        assert_eq!(header(pages, Index, 128), Err(Error::Input));
    }
}

#[test]
fn given_a_foreign_buffer_when_encoding_then_refuse_even_if_numeric_addresses_are_valid() {
    for slot in 0..3 {
        let mut pages = pages();
        pages[slot].owner = other();
        assert_eq!(header(pages, Index, 128), Err(Error::Input));
    }
}

#[test]
fn given_wrong_queue_or_pipeline_when_selecting_a_width_then_require_the_bound_memory_kernel() {
    let me = device();
    assert_eq!(geometry(me, me, me, Some(128)), Ok(128));
    assert_eq!(geometry(me, other(), me, Some(128)), Err(Error::Input));
    assert_eq!(geometry(me, me, other(), Some(128)), Err(Error::Pipeline));
    assert_eq!(geometry(me, me, me, None), Err(Error::Pipeline));
    assert_eq!(geometry(me, me, me, Some(63)), Err(Error::Pipeline));
}

#[test]
fn given_a_stale_or_modified_root_when_declaring_indirect_resources_then_refuse_every_byte() {
    let expected = header(pages(), Step, 256).unwrap();
    let stale = header(pages(), Index, 256).unwrap();
    assert_eq!(access(Step, &expected, &stale), Err(Error::Verification));
    for i in 0..112 {
        let mut changed = expected;
        changed[i] ^= 1;
        assert_eq!(access(Step, &expected, &changed), Err(Error::Verification));
    }
}

#[test]
fn given_valid_roots_when_binding_then_only_step_may_write_the_temporary_page() {
    let index = header(pages(), Index, 128).unwrap();
    let step = header(pages(), Step, 128).unwrap();
    assert_eq!(access(Index, &index, &index), Ok([3, 1]));
    assert_eq!(access(Step, &step, &step), Ok([3, 3]));
}

#[test]
fn given_independent_allocation_counts_when_submitting_then_no_attempt_can_wrap_or_reset() {
    use super::super::record_allocation;
    use std::cell::Cell;
    let a = Cell::new(0);
    let b = Cell::new(u64::MAX - 1);
    record_allocation(&a).unwrap();
    record_allocation(&a).unwrap();
    record_allocation(&b).unwrap();
    assert_eq!(record_allocation(&b), Err(Error::Budget));
    assert_eq!((a.get(), b.get()), (2, u64::MAX));
}
