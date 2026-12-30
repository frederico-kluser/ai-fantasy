//! Numeric GPU addresses and host pages exist only for these callbacks.

use super::*;
use hermeneutic_memory::arena::Class;
use mock::{Call, calls, fail};

fn exercise(run: impl FnOnce(&mut Ring<'_>)) {
    let mut memory = Arena::<1>::new(Class::Transfer, 2 << 20);
    let root = memory.reserve(112, 8).unwrap();
    memory.bind(mock::BASE).unwrap();
    let mut ring = Ring::new(&memory, root.handle(), mock::BASE, mock::table());
    run(&mut ring);
}

#[test]
fn given_a_pinned_copy_in_flight_when_reading_or_reusing_then_the_position_stays_exclusive() {
    exercise(|ring| {
        ring.open().unwrap();
        assert!(ring.read(0).is_err());
        assert!(ring.download(2, 0).is_err());
        assert!(ring.upload(3, &[1; 16]).is_err());
        ring.upload(0, &[7; 16]).unwrap();
        assert!(ring.read(0).is_err());
        assert!(ring.upload(0, &[9; 16]).is_err());
        assert!(ring.download(2, 0).is_err());
        ring.wait(0).unwrap();
        assert!(ring.wait(0).is_err());
        ring.download(2, 0).unwrap();
        assert!(ring.upload(0, &[9; 16]).is_err());
        assert!(ring.read(2).is_err());
        ring.wait(2).unwrap();
        assert_eq!(ring.read(2), Ok([7; 16]));
        assert_eq!(ring.close(), Ok(12_288));
        assert!(ring.read(2).is_err());
    });
}

#[test]
fn given_independent_pinned_streams_when_waiting_in_reverse_then_each_reads_its_own_bytes() {
    exercise(|ring| {
        ring.open().unwrap();
        ring.upload(0, &[41; 16]).unwrap();
        ring.upload(1, &[42; 16]).unwrap();
        ring.wait(1).unwrap();
        ring.wait(0).unwrap();
        ring.download(0, 1).unwrap();
        ring.download(1, 0).unwrap();
        ring.wait(1).unwrap();
        assert_eq!(ring.read(1), Ok([41; 16]));
        assert!(ring.read(0).is_err());
        ring.wait(0).unwrap();
        assert_eq!(ring.read(0), Ok([42; 16]));
        assert_eq!(ring.close(), Ok(12_288));
        assert_eq!(calls(Call::Wait), [1, 0, 1, 0]);
        assert_eq!(calls(Call::Finish), [1, 0, 1, 0]);
        assert_eq!(calls(Call::Release), [2, 1, 0]);
    });
}

#[test]
fn given_a_partial_pinned_reservation_when_event_creation_fails_then_only_owned_handles_close() {
    exercise(|ring| {
        fail(Call::Create, 1);
        assert_eq!(ring.open(), Err(73));
    });
    assert_eq!(calls(Call::Destroy), [0]);
    assert_eq!(calls(Call::Close), [1, 0]);
    assert_eq!(calls(Call::Release), [1, 0]);
    assert!(calls(Call::Drain).is_empty());
}

#[test]
fn given_a_pinned_record_failure_after_submission_when_aborting_then_drain_before_cleanup() {
    exercise(|ring| {
        ring.open().unwrap();
        fail(Call::Record, 0);
        assert_eq!(ring.upload(0, &[7; 16]), Err(73));
        assert!(ring.wait(0).is_err());
        assert!(ring.read(0).is_err());
        assert!(ring.upload(0, &[9; 16]).is_err());
    });
    assert!(mock::drained_before_release());
    assert_eq!(calls(Call::Release), [2, 1, 0]);
}

#[test]
fn given_a_failed_pinned_event_when_waiting_then_no_reply_or_uncertain_release_is_allowed() {
    exercise(|ring| {
        ring.open().unwrap();
        ring.upload(1, &[1; 16]).unwrap();
        fail(Call::Wait, 1);
        assert_eq!(ring.wait(1), Err(73));
        assert!(ring.read(1).is_err());
        assert!(ring.wait(1).is_err());
        fail(Call::Drain, 0);
        assert_eq!(ring.close(), Err(73));
    });
    assert_eq!(calls(Call::Drain), [0]);
    assert!(calls(Call::Release).is_empty());
    assert!(calls(Call::Close).is_empty());
}

#[test]
fn given_a_failed_pinned_free_when_closing_then_all_other_resources_are_still_released() {
    exercise(|ring| {
        ring.open().unwrap();
        fail(Call::Release, 1);
        assert_eq!(ring.close(), Err(73));
    });
    assert_eq!(calls(Call::Destroy), [2, 1, 0]);
    assert_eq!(calls(Call::Close), [2, 1, 0]);
    assert_eq!(calls(Call::Release), [2, 1, 0]);
}

#[test]
fn given_a_missing_pinned_symbol_when_loading_then_no_alternative_allocator_is_used() {
    assert!(matches!(
        Copies::load(Library::system().unwrap()),
        Err(Error::MissingSymbol)
    ));
}

#[test]
fn given_a_failed_pinned_download_when_the_command_may_have_reached_the_stream_then_drain() {
    exercise(|ring| {
        ring.open().unwrap();
        ring.upload(1, &[42; 16]).unwrap();
        ring.wait(1).unwrap();
        fail(Call::Download, 0);
        assert_eq!(ring.download(0, 1), Err(73));
        assert!(ring.read(0).is_err());
        assert!(ring.upload(1, &[9; 16]).is_err());
        assert_eq!(calls(Call::Record), [1]);
    });
    assert!(mock::drained_before_release());
    assert_eq!(calls(Call::Release), [2, 1, 0]);
}

#[test]
fn given_a_failed_pinned_stream_after_event_success_when_reading_then_no_bytes_are_exposed() {
    exercise(|ring| {
        ring.open().unwrap();
        ring.upload(1, &[42; 16]).unwrap();
        ring.wait(1).unwrap();
        ring.download(0, 1).unwrap();
        fail(Call::Finish, 0);
        assert_eq!(ring.wait(0), Err(73));
        assert!(ring.read(0).is_err());
        assert!(ring.download(0, 1).is_err());
        assert_eq!(calls(Call::Wait), [1, 0]);
    });
    assert!(mock::drained_before_release());
    assert_eq!(calls(Call::Release), [2, 1, 0]);
}
