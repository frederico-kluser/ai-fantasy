//! Fixed oracles for interleaving, exact capacity, completion and steady reuse.

use hermeneutic_memory::arena::{Arena, Class, Error, Region, State, Usage};

fn region(offset: u64, bytes: u64, state: State) -> Region {
    Region {
        offset,
        bytes,
        state,
    }
}

#[test]
fn given_interleaved_sizes_when_aligned_then_each_live_range_has_one_owner() {
    let mut arena = Arena::<3>::new(Class::Persistent, 1024);
    let a = arena.reserve(1, 1).unwrap();
    let b = arena.reserve(255, 8).unwrap();
    let c = arena.reserve(257, 256).unwrap();

    assert_eq!([a.offset(), b.offset(), c.offset()], [0, 8, 512]);
    assert_eq!([a.bytes(), b.bytes(), c.bytes()], [1, 255, 257]);
    assert_eq!(arena.class(), Class::Persistent);
    assert_eq!(arena.capacity(), 1024);
    assert_eq!(
        arena.map().collect::<Vec<_>>(),
        [
            region(0, 1, State::Live),
            region(1, 7, State::Padding),
            region(8, 255, State::Live),
            region(263, 249, State::Padding),
            region(512, 257, State::Live),
            region(769, 255, State::Free),
        ]
    );
    assert_eq!(
        arena.usage(),
        Usage {
            useful: 513,
            alignment: 256,
            fragmentation: 0,
            free: 255
        }
    );
}

#[test]
fn given_the_last_byte_when_another_is_requested_then_the_existing_map_is_untouched() {
    let mut arena = Arena::<3>::new(Class::Transfer, 256);
    let first = arena.reserve(255, 1).unwrap();
    let last = arena.reserve(1, 1).unwrap();
    let before = arena.map().collect::<Vec<_>>();

    assert_eq!(arena.reserve(1, 1).unwrap_err(), Error::Full);
    assert_eq!(arena.map().collect::<Vec<_>>(), before);
    assert_eq!((first.offset(), last.offset()), (0, 255));
    assert_eq!(arena.usage().free, 0);
}

#[test]
fn given_a_pending_slice_when_another_event_finishes_then_the_region_stays_occupied() {
    let mut arena = Arena::<1>::new(Class::Temporary, 257);
    let slice = arena.reserve(257, 256).unwrap();
    arena.retire(slice, 17).unwrap();
    arena.complete(18);

    assert_eq!(arena.reserve(1, 1).unwrap_err(), Error::Full);
    assert_eq!(
        arena.map().collect::<Vec<_>>(),
        [region(0, 257, State::Waiting(17))]
    );
    assert_eq!(arena.usage().useful, 257);
    arena.complete(17);
    assert_eq!(
        arena.map().collect::<Vec<_>>(),
        [region(0, 257, State::Free)]
    );
}

#[test]
fn given_a_completed_middle_slice_when_reused_then_the_first_fitting_hole_is_used() {
    let mut arena = Arena::<3>::new(Class::Persistent, 64);
    let a = arena.reserve(1, 1).unwrap();
    let b = arena.reserve(8, 8).unwrap();
    let c = arena.reserve(16, 16).unwrap();
    arena.retire(b, 4).unwrap();
    arena.complete(4);

    assert_eq!(
        arena.usage(),
        Usage {
            useful: 17,
            alignment: 0,
            fragmentation: 15,
            free: 32
        }
    );
    let replacement = arena.reserve(4, 4).unwrap();
    assert_eq!([a.offset(), replacement.offset(), c.offset()], [0, 4, 16]);
    assert_eq!(
        arena.usage(),
        Usage {
            useful: 21,
            alignment: 3,
            fragmentation: 8,
            free: 32
        }
    );
}

#[test]
fn given_two_arenas_of_the_same_class_when_retiring_a_foreign_slice_then_neither_is_changed() {
    let mut a = Arena::<1>::new(Class::Transfer, 8);
    let mut b = Arena::<1>::new(Class::Transfer, 8);
    let first = a.reserve(8, 8).unwrap();
    let second = b.reserve(8, 8).unwrap();

    let returned = b.retire(first, 7).unwrap_err();
    b.complete(7);
    assert_eq!(b.reserve(1, 1).unwrap_err(), Error::Full);
    a.retire(returned, 9).unwrap();
    b.retire(second, 9).unwrap();
    a.complete(9);
    assert_eq!((a.usage().free, b.usage().free), (8, 0));
}

#[test]
fn given_a_fixed_slot_limit_when_bytes_remain_then_the_map_refuses_to_grow() {
    let mut arena = Arena::<1>::new(Class::Temporary, 64);
    let first = arena.reserve(1, 1).unwrap();

    assert_eq!(arena.reserve(1, 1).unwrap_err(), Error::Slots);
    assert_eq!((first.offset(), arena.usage().free), (0, 63));
}

#[test]
fn given_invalid_requests_when_placed_then_no_metadata_is_consumed() {
    let mut arena = Arena::<1>::new(Class::Persistent, 16);
    assert_eq!(arena.reserve(0, 1).unwrap_err(), Error::Empty);
    assert_eq!(arena.reserve(1, 0).unwrap_err(), Error::Alignment);
    assert_eq!(arena.reserve(1, 3).unwrap_err(), Error::Alignment);
    assert_eq!(arena.reserve(16, 16).unwrap().offset(), 0);
}

#[test]
fn given_a_nearly_full_address_space_when_alignment_overflows_then_no_range_wraps() {
    let mut arena = Arena::<2>::new(Class::Persistent, u64::MAX);
    let first = arena.reserve(u64::MAX - 1, 1).unwrap();
    assert_eq!(arena.reserve(1, 8).unwrap_err(), Error::Full);
    assert_eq!(arena.reserve(2, 1).unwrap_err(), Error::Full);
    assert_eq!(arena.reserve(1, 1).unwrap().offset(), first.bytes());
    assert_eq!(arena.usage().useful, u64::MAX);
}

fn cycle(arena: &mut Arena<2>, event: u64) {
    let a = arena.reserve(1, 1).unwrap();
    let b = arena.reserve(257, 256).unwrap();
    assert_eq!((a.offset(), b.offset()), (0, 256));
    arena.retire(a, event).unwrap();
    arena.retire(b, event).unwrap();
    arena.complete(event);
}

#[test]
fn given_a_warm_temporary_arena_when_reused_ten_thousand_times_then_the_map_stays_bounded() {
    let mut arena = Arena::<2>::new(Class::Temporary, 513);
    cycle(&mut arena, 0);
    (1..=10_000).for_each(|event| cycle(&mut arena, event));

    assert_eq!(
        arena.map().collect::<Vec<_>>(),
        [region(0, 513, State::Free)]
    );
}
