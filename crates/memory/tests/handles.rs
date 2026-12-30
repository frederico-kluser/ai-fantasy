//! Stale access, checked ranges, permission narrowing and generation exhaustion.

use hermeneutic_memory::arena::{
    Access::{Read, Write},
    Arena, Class, Error,
};
use std::num::NonZeroU64;

const BASE: u64 = 0x1_0000_0000;

#[test]
fn given_a_retiring_range_when_an_unrelated_event_completes_then_no_new_access_is_granted() {
    let mut arena = Arena::<1>::new(Class::Temporary, 8);
    arena.bind(BASE).unwrap();
    let a = arena.reserve(8, 8).unwrap();
    let key = a.handle();
    arena.retire(a, 7).unwrap();
    arena.complete(8);

    assert_eq!(arena.typed::<u64>(&key, Read, 0, BASE), Err(Error::Waiting));
    assert_eq!(
        arena.address(&key, Write, (0, 8), BASE),
        Err(Error::Waiting)
    );
    assert_eq!(arena.reserve(8, 8).unwrap_err(), Error::Full);
}

#[test]
fn given_a_reused_range_when_forwarding_old_keys_then_only_the_new_generation_resolves() {
    let mut arena = Arena::<1>::new(Class::Temporary, 8);
    arena.bind(BASE).unwrap();
    let a = arena.reserve(8, 8).unwrap();
    let key = a.handle();
    let old = key.clone();
    let original = arena.address(&key, Write, (0, 8), BASE).unwrap();
    arena.retire(a, 1).unwrap();
    arena.complete(1);
    assert_eq!(arena.address(&key, Write, (0, 8), BASE), Err(Error::Stale));
    let b = arena.reserve(8, 8).unwrap();
    let fresh = b.handle();

    assert_eq!((key.slot(), key.generation()), (0, 1));
    assert_eq!((fresh.slot(), fresh.generation()), (0, 2));
    assert_eq!(arena.address(&key, Write, (0, 8), BASE), Err(Error::Stale));
    assert_eq!(
        arena.address(&old.read_only(), Read, (0, 1), BASE),
        Err(Error::Stale)
    );
    assert_eq!(arena.typed::<u32>(&key, Read, 1, BASE), Err(Error::Stale));
    assert_eq!(
        arena.typed::<u64>(&old, Write, u64::MAX, BASE),
        Err(Error::Stale)
    );
    assert_eq!(arena.typed::<u64>(&fresh, Write, 0, BASE), Ok(original));
}

#[test]
fn given_a_compacted_map_when_a_gap_is_split_then_surviving_slots_retain_their_generation() {
    let mut arena = Arena::<3>::new(Class::Persistent, 32);
    arena.bind(BASE).unwrap();
    let a = arena.reserve(16, 8).unwrap();
    let b = arena.reserve(16, 8).unwrap();
    let key = b.handle();
    arena.retire(a, 5).unwrap();
    arena.complete(5);
    assert_eq!(arena.typed::<u64>(&key, Read, 1, BASE), Ok(BASE + 24));
    let c = arena.reserve(8, 8).unwrap();
    let d = arena.reserve(8, 8).unwrap();

    assert_eq!((c.handle().slot(), d.handle().slot()), (0, 2));
    assert_eq!((key.slot(), key.generation(), key.bytes()), (1, 1, 16));
    assert_eq!(arena.typed::<u64>(&key, Read, 0, BASE), Ok(BASE + 16));
    arena.retire(b, 6).unwrap();
    arena.complete(6);
    assert_eq!(arena.typed::<u64>(&key, Read, 0, BASE), Err(Error::Stale));
    assert_eq!(arena.typed::<u64>(&d.handle(), Read, 0, BASE), Ok(BASE + 8));
}

#[test]
fn given_another_arena_at_the_same_base_when_resolving_then_identity_is_checked_first() {
    let mut one = Arena::<1>::new(Class::Temporary, 8);
    one.bind(BASE).unwrap();
    let mut other = Arena::<1>::new(Class::Temporary, 8);
    other.bind(BASE).unwrap();
    let a = one.reserve(8, 8).unwrap();
    let b = other.reserve(8, 8).unwrap();

    assert_eq!(
        other.address(&a.handle(), Read, (0, 8), BASE),
        Err(Error::Foreign)
    );
    assert_eq!(
        other.typed::<u64>(&a.handle(), Write, u64::MAX, BASE),
        Err(Error::Foreign)
    );
    assert_eq!(other.typed::<u64>(&b.handle(), Write, 0, BASE), Ok(BASE));
}

#[test]
fn given_narrowed_permissions_when_converting_then_no_lost_right_is_restored() {
    let mut arena = Arena::<1>::new(Class::Transfer, 8);
    arena.bind(BASE).unwrap();
    let owner = arena.reserve(8, 8).unwrap();
    let reader = owner.handle().read_only();
    let writer = owner.handle().write_only();

    assert_eq!(arena.typed::<u32>(&reader, Read, 1, BASE), Ok(BASE + 4));
    assert_eq!(
        arena.typed::<u32>(&reader, Write, 1, BASE),
        Err(Error::Permission)
    );
    assert_eq!(arena.address(&writer, Write, (7, 1), BASE), Ok(BASE + 7));
    assert_eq!(
        arena.address(&writer, Read, (7, 1), BASE),
        Err(Error::Permission)
    );
    assert_eq!(
        arena.typed::<u8>(&writer.read_only(), Read, 0, BASE),
        Err(Error::Permission)
    );
    assert_eq!(
        arena.typed::<u8>(&reader.write_only(), Write, 0, BASE),
        Err(Error::Permission)
    );
}

#[test]
fn given_a_range_at_the_limit_when_resolving_then_overflow_and_empty_or_spilling_access_fail() {
    let mut arena = Arena::<1>::new(Class::Persistent, 32);
    arena.bind(BASE).unwrap();
    let a = arena.reserve(8, 8).unwrap();
    let key = a.handle();
    assert_eq!(
        arena.address(&key, Write, (u64::MAX, 2), BASE),
        Err(Error::Overflow)
    );
    assert_eq!(arena.address(&key, Write, (8, 0), BASE), Err(Error::Empty));
    assert_eq!(arena.address(&key, Write, (7, 2), BASE), Err(Error::Bounds));
    assert_eq!(
        arena.typed::<u32>(&key, Read, u64::MAX, BASE),
        Err(Error::Overflow)
    );
    assert_eq!(arena.typed::<()>(&key, Read, 0, BASE), Err(Error::Empty));
    assert_eq!(arena.typed::<u16>(&key, Read, 4, BASE), Err(Error::Bounds));
    assert_eq!(arena.typed::<u16>(&key, Read, 3, BASE), Ok(BASE + 6));
}

#[test]
fn given_a_bad_device_base_when_forming_an_address_then_the_whole_reservation_must_fit() {
    let mut arena = Arena::<2>::new(Class::Persistent, 32);
    arena.bind(BASE).unwrap();
    let first = arena.reserve(1, 1).unwrap();
    let tail = arena.reserve(8, 1).unwrap();
    let key = first.handle();
    assert_eq!(arena.address(&key, Read, (0, 1), 0), Err(Error::Bounds));
    assert_eq!(
        arena.address(&key, Read, (0, 1), u64::MAX - 31),
        Err(Error::Overflow)
    );
    assert_eq!(
        arena.typed::<u64>(&tail.handle(), Write, 0, BASE),
        Err(Error::Alignment)
    );
    assert_eq!(
        arena.address(&tail.handle(), Write, (0, 8), BASE),
        Ok(BASE + 1)
    );
}

#[test]
fn given_the_last_generation_when_completed_then_the_slot_cannot_wrap_or_be_reactivated() {
    let start = NonZeroU64::new(u64::MAX - 1).unwrap();
    let mut arena = Arena::<1>::with_generation(Class::Temporary, 8, start);
    arena.bind(BASE).unwrap();
    let penultimate = arena.reserve(8, 8).unwrap();
    assert_eq!(penultimate.handle().generation(), u64::MAX - 1);
    arena.retire(penultimate, 1).unwrap();
    arena.complete(1);
    let last = arena.reserve(8, 8).unwrap();
    let key = last.handle();
    assert_eq!(key.generation(), u64::MAX);
    assert_eq!(arena.address(&key, Write, (0, 8), BASE), Ok(BASE));
    arena.retire(last, 2).unwrap();
    assert_eq!(arena.typed::<u64>(&key, Read, 0, BASE), Err(Error::Waiting));
    arena.complete(2);
    arena.complete(2);

    assert_eq!(arena.address(&key, Write, (0, 8), BASE), Err(Error::Stale));
    assert_eq!(arena.reserve(8, 8).unwrap_err(), Error::Slots);
    assert_eq!(arena.usage().free, 8);
    let mut rebuilt = Arena::<1>::new(Class::Temporary, 8);
    rebuilt.bind(BASE).unwrap();
    let fresh = rebuilt.reserve(8, 8).unwrap();
    assert_eq!(
        rebuilt.typed::<u64>(&key, Read, 0, BASE),
        Err(Error::Foreign)
    );
    assert_eq!(
        rebuilt.typed::<u64>(&fresh.handle(), Read, 0, BASE),
        Ok(BASE)
    );
}

#[test]
fn given_an_exhausted_slot_when_other_slots_remain_then_ownership_moves_to_a_new_slot() {
    let mut arena = Arena::<2>::with_generation(Class::Temporary, 8, NonZeroU64::MAX);
    arena.bind(BASE).unwrap();
    let a = arena.reserve(8, 8).unwrap();
    let old = a.handle();
    arena.retire(a, 3).unwrap();
    arena.complete(3);
    let b = arena.reserve(8, 8).unwrap();

    assert_eq!((old.slot(), b.handle().slot()), (0, 1));
    assert_eq!(arena.address(&old, Read, (0, 8), BASE), Err(Error::Stale));
    assert_eq!(arena.address(&b.handle(), Write, (0, 8), BASE), Ok(BASE));
}

#[test]
fn given_an_unbound_map_when_resolving_then_no_read_or_write_can_select_a_page() {
    let mut arena = Arena::<1>::new(Class::Transfer, 8);
    let owner = arena.reserve(8, 8).unwrap();
    let handle = owner.handle();

    assert_eq!(
        arena.address(&handle, Write, (0, 8), BASE),
        Err(Error::Unbound)
    );
    assert_eq!(
        arena.typed::<u64>(&handle, Read, 0, BASE),
        Err(Error::Unbound)
    );
    assert_eq!(arena.check_base(BASE), Err(Error::Unbound));
    arena.bind(BASE).unwrap();
    assert_eq!(arena.address(&handle, Write, (0, 8), BASE), Ok(BASE));
}

#[test]
fn given_a_bound_map_when_offered_a_peer_page_then_valid_handles_cannot_change_backing() {
    let other = BASE + 8192;
    let mut first = Arena::<1>::new(Class::Persistent, 8192);
    let second = Arena::<1>::new(Class::Persistent, 8192);
    first.bind(BASE).unwrap();
    second.bind(other).unwrap();
    let owner = first.reserve(8, 8).unwrap();
    let key = owner.handle();

    assert_eq!(first.bind(other), Err(Error::Bound));
    assert_eq!(first.bind(BASE), Err(Error::Bound));
    assert_eq!(first.check_base(other), Err(Error::Foreign));
    assert_eq!(
        first.address(&key, Write, (0, 8), other),
        Err(Error::Foreign)
    );
    assert_eq!(
        first.typed::<u64>(&key, Read, 0, other),
        Err(Error::Foreign)
    );
    assert_eq!(first.typed::<u64>(&key, Read, 0, BASE), Ok(BASE));
    assert_eq!(second.check_base(other), Ok(()));
}

#[test]
fn given_a_null_or_wrapping_base_when_binding_then_the_arena_remains_unbound() {
    let arena = Arena::<1>::new(Class::Temporary, 32);
    assert_eq!(arena.bind(0), Err(Error::Bounds));
    assert_eq!(arena.bind(u64::MAX - 31), Err(Error::Overflow));
    assert_eq!(arena.check_base(BASE), Err(Error::Unbound));
    assert_eq!(arena.bind(BASE), Ok(()));
}
