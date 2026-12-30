//! Driver events are fabricated. No transfers or device resources are required.

use super::*;
use crate::MIB;
use Direction::{DtoH, HtoD};

fn pair() -> Ring {
    Ring::new(2, 4096).unwrap()
}

fn ready(ring: &mut Ring, revision: u64, event: u64) -> Transfer {
    let transfer = ring.start(DtoH, revision, event, 40).unwrap();
    assert_eq!(ring.complete(transfer, event), Ok(Completion::Ready));
    transfer
}

#[test]
fn given_two_borrowed_blocks_when_data_is_full_then_control_can_still_complete() {
    let mut ring = pair();
    let a = ready(&mut ring, 41, 11);
    let b = ready(&mut ring, 42, 12);
    let left = ring.borrow(a).unwrap();
    let right = ring.borrow(b).unwrap();

    assert_eq!(
        ring.start(DtoH, 43, 13, 40),
        Err(Error::Full { cursor: 40 })
    );
    let control = ring.control(HtoD, 41, 14).unwrap();
    assert_eq!([a.slot(), b.slot(), control.slot()], [0, 1, 2]);
    assert_eq!(ring.complete(control, 14), Ok(Completion::Released));
    assert_eq!(ring.read(&left), Ok(a));
    assert_eq!(ring.read(&right), Ok(b));
}

#[test]
fn given_two_loans_on_one_revision_when_the_first_returns_then_the_second_keeps_its_block() {
    let mut ring = Ring::new(1, 4096).unwrap();
    let a = ready(&mut ring, 41, 11);
    let mut first = ring.borrow(a).unwrap();
    let mut second = ring.borrow(a).unwrap();
    assert_eq!(ring.loans(a), Ok(2));

    ring.release(&mut first).unwrap();
    assert_eq!(ring.release(&mut first), Err(Error::Released));
    assert_eq!(ring.read(&first), Err(Error::Released));
    assert_eq!(ring.cancel(a), Err(Error::State));
    assert_eq!(
        ring.start(HtoD, 42, 12, 41),
        Err(Error::Full { cursor: 41 })
    );
    assert_eq!(ring.loans(a), Ok(1));
    assert_eq!(ring.read(&second), Ok(a));

    ring.release(&mut second).unwrap();
    let next = ring.start(HtoD, 42, 12, 41).unwrap();
    assert_eq!(next.slot(), a.slot());
    assert_eq!(next.generation(), a.generation() + 1);
    assert_eq!(ring.loans(a), Err(Error::Stale));
}

#[test]
fn given_reverse_completion_when_consuming_then_each_loan_names_its_revision_and_gaps_are_visible()
{
    let mut ring = pair();
    let a = ring.start(DtoH, 41, 11, 40).unwrap();
    let b = ring.start(DtoH, 42, 12, 40).unwrap();
    assert_eq!(ring.complete(a, b.event()), Err(Error::Event));
    assert_eq!(ring.complete(b, 12), Ok(Completion::Ready));
    assert_eq!(ring.borrow(a).unwrap_err(), Error::State);
    let second = ring.borrow(b).unwrap();
    let late = ring.read(&second).unwrap();
    assert_eq!((late.revision(), late.direction()), (42, DtoH));
    assert_eq!(late.next(40), Err(Error::Gap { cursor: 40 }));

    assert_eq!(ring.complete(a, 11), Ok(Completion::Ready));
    let first = ring.borrow(a).unwrap();
    let cursor = ring.read(&first).unwrap().next(40).unwrap();
    assert_eq!(cursor, 41);
    assert_eq!(late.next(cursor), Ok(42));
    assert_eq!(a.next(u64::MAX), Err(Error::Gap { cursor: u64::MAX }));
}

#[test]
fn given_a_cancelled_copy_when_a_delayed_event_arrives_then_only_the_old_generation_is_returned() {
    let mut ring = Ring::new(1, 4096).unwrap();
    let a = ring.start(DtoH, 41, 11, 40).unwrap();
    ring.cancel(a).unwrap();
    assert_eq!(ring.cancel(a), Err(Error::State));
    assert_eq!(ring.complete(a, 12), Err(Error::Event));
    assert_eq!(
        ring.start(DtoH, 42, 12, 40),
        Err(Error::Full { cursor: 40 })
    );
    assert_eq!(ring.complete(a, 11), Ok(Completion::Released));
    assert_eq!(ring.complete(a, 11), Err(Error::Stale));

    let b = ring.start(DtoH, 42, 11, 40).unwrap();
    assert_eq!(ring.complete(a, 11), Err(Error::Stale));
    assert_eq!(ring.borrow(a).unwrap_err(), Error::Stale);
    assert_eq!(ring.complete(b, 11), Ok(Completion::Ready));
    assert_eq!(ring.complete(b, 11), Err(Error::State));
}

#[test]
fn given_a_failed_copy_when_the_event_is_confirmed_then_no_partial_result_is_readable() {
    let mut ring = pair();
    let failed = ring.start(DtoH, 41, 11, 40).unwrap();
    assert_eq!(ring.fail(failed, 12), Err(Error::Event));
    assert_eq!(ring.fail(failed, 11), Ok(Completion::Released));
    assert_eq!(ring.borrow(failed).unwrap_err(), Error::Stale);
    let next = ring.start(HtoD, 42, 12, 41).unwrap();
    assert_eq!(next.slot(), failed.slot());
    assert_eq!(ring.fail(failed, 11), Err(Error::Stale));
    assert_eq!(ring.complete(next, 12), Ok(Completion::Released));
}

#[test]
fn given_two_identical_rings_when_a_ticket_or_loan_crosses_then_neither_ring_changes() {
    let mut left = pair();
    let mut right = pair();
    let a = ready(&mut left, 41, 11);
    let b = ready(&mut right, 41, 11);
    let mut loan = left.borrow(a).unwrap();
    assert_ne!(a, b);
    assert_eq!(right.borrow(a).unwrap_err(), Error::Foreign);
    assert_eq!(right.read(&loan), Err(Error::Foreign));
    assert_eq!(right.release(&mut loan), Err(Error::Foreign));
    assert_eq!(right.loans(b), Ok(0));
    assert_eq!(left.loans(a), Ok(1));
    left.release(&mut loan).unwrap();
}

#[test]
fn given_repeated_events_when_submitting_then_no_in_flight_event_can_alias_another() {
    let mut ring = pair();
    assert_eq!(ring.start(HtoD, 41, 0, 40), Err(Error::Event));
    let upload = ring.start(HtoD, 41, 11, 40).unwrap();
    assert_eq!(ring.control(HtoD, 41, 11), Err(Error::Event));
    assert_eq!(ring.start(DtoH, 42, 11, 40), Err(Error::Event));
    assert_eq!(ring.complete(upload, 11), Ok(Completion::Released));
    assert_eq!(ring.borrow(upload).unwrap_err(), Error::Stale);
}

#[test]
fn given_a_page_and_one_byte_when_pricing_then_each_block_including_control_is_rounded() {
    let ring = Ring::new(2, 4097).unwrap();
    assert_eq!(ring.pinned_bytes(), 3 * 8192);
}

#[test]
fn given_the_exact_ceiling_when_pricing_then_the_reserved_lane_is_part_of_the_charge() {
    let ring = Ring::new(1, 128 * MIB).unwrap();
    assert_eq!(ring.pinned_bytes(), 256 * MIB);
    assert_eq!(Ring::new(1, 128 * MIB + 1).err(), Some(Error::Pinned));
}

#[test]
fn given_empty_or_overflowing_dimensions_when_pricing_then_allocation_is_refused() {
    assert_eq!(Ring::new(0, 4096).err(), Some(Error::Empty));
    assert_eq!(Ring::new(1, 0).err(), Some(Error::Empty));
    assert_eq!(Ring::new(usize::MAX, 1).err(), Some(Error::Overflow));
    assert_eq!(Ring::new(1, u64::MAX).err(), Some(Error::Overflow));
    assert_eq!(Ring::new(1, 1 << 63).err(), Some(Error::Overflow));
}

#[test]
fn given_the_last_generation_when_a_copy_finishes_then_the_data_slot_retires() {
    let mut ring = Ring::new(1, 4096).unwrap();
    ring.slots[0].generation = u64::MAX;
    let last = ring.start(HtoD, 41, 11, 40).unwrap();
    assert_eq!(last.generation(), u64::MAX);
    assert_eq!(ring.complete(last, 11), Ok(Completion::Released));
    assert_eq!(ring.complete(last, 11), Err(Error::Stale));
    assert_eq!(
        ring.start(HtoD, 42, 12, 41),
        Err(Error::Full { cursor: 41 })
    );
}

#[test]
fn given_repeated_reuse_when_the_cycle_ends_then_the_metadata_storage_is_unchanged() {
    let mut ring = pair();
    let before = (ring.slots.as_ptr(), ring.slots.capacity());
    let first = ready(&mut ring, 41, 11);
    let mut loan = ring.borrow(first).unwrap();
    ring.release(&mut loan).unwrap();
    let second = ring.start(HtoD, 42, 12, 41).unwrap();
    ring.complete(second, 12).unwrap();
    assert_eq!((ring.slots.as_ptr(), ring.slots.capacity()), before);
}
