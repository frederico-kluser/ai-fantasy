//! Host-only tests of the Metal laboratory ledger.
#[path = "balance_book.rs"]
mod book;
use book::{Book, Class::*, Op::*};

#[test]
fn given_queue_when_retained_then_two_releases_are_required() {
    let mut b = Book::default();
    b.observe(7, Take(Queue)).unwrap();
    b.observe(7, Take(Retain)).unwrap();
    b.observe(7, Release).unwrap();
    assert_eq!(b.summary(false), Err("live"));
    b.observe(7, Release).unwrap();
    assert!(b.summary(false).unwrap().contains("queue=1/1 retain=1/1"));
}

#[test]
fn given_unknown_queue_when_retained_then_refuse() {
    assert_eq!(Book::default().observe(7, Take(Retain)), Err("retain"));
}

#[test]
fn given_device_when_reused_after_release_then_accept_only_two_returns() {
    let mut b = Book::default();
    b.observe(7, Take(Device)).unwrap();
    b.observe(7, Release).unwrap();
    b.observe(7, Take(Bytes)).unwrap();
    b.observe(7, Release).unwrap();
    assert_eq!(b.observe(7, Release), Err("identity"));
}

#[test]
fn given_dispatch_data_when_released_via_objc_then_refuse() {
    let mut b = Book::default();
    b.observe(8, Take(Data)).unwrap();
    assert_eq!(b.observe(8, Release), Err("api"));
}

#[test]
fn given_nested_pools_when_outer_is_popped_first_then_refuse() {
    let mut b = Book::default();
    b.observe(4, Take(Pool)).unwrap();
    b.observe(8, Take(Pool)).unwrap();
    assert_eq!(b.observe(4, Pop), Err("lifo"));
}

#[test]
fn given_borrowed_encoder_when_commit_precedes_end_then_refuse() {
    let mut b = Book::default();
    b.observe(2, Take(Command)).unwrap();
    b.observe(3, Begin(Compute, 2)).unwrap();
    assert_eq!(b.observe(2, Commit), Err("commit"));
}

#[test]
fn given_blit_when_end_is_not_for_its_identity_then_refuse() {
    let mut b = Book::default();
    b.observe(2, Take(Command)).unwrap();
    b.observe(3, Begin(Blit, 2)).unwrap();
    assert_eq!(b.observe(4, End), Err("encoder"));
}

#[test]
fn given_committed_command_when_completed_then_allow_release() {
    let mut b = Book::default();
    b.observe(2, Take(Command)).unwrap();
    b.observe(3, Begin(Blit, 2)).unwrap();
    b.observe(3, End).unwrap();
    b.observe(2, Commit).unwrap();
    b.observe(2, Done).unwrap();
    b.observe(2, Release).unwrap();
    assert!(
        b.summary(false)
            .unwrap()
            .contains("submitted=1 completed=1")
    );
}

#[test]
fn given_committed_command_when_released_before_completion_then_refuse() {
    let mut b = Book::default();
    b.observe(2, Take(Command)).unwrap();
    b.observe(3, Begin(Compute, 2)).unwrap();
    b.observe(3, End).unwrap();
    b.observe(2, Commit).unwrap();
    assert_eq!(b.observe(2, Release), Err("inflight"));
}

#[test]
fn given_prepared_command_when_denied_before_commit_then_report_discard() {
    let mut b = Book::default();
    b.observe(2, Take(Command)).unwrap();
    b.observe(3, Begin(Compute, 2)).unwrap();
    b.observe(3, End).unwrap();
    b.observe(2, Release).unwrap();
    assert!(b.summary(false).unwrap().contains("discarded=1"));
}

#[test]
fn given_held_worker_when_snapshot_then_distinguish_live_resources() {
    let mut b = Book::default();
    b.observe(1, Take(Pool)).unwrap();
    b.observe(2, Take(Device)).unwrap();
    b.observe(3, Take(Pipeline)).unwrap();
    b.observe(4, Take(Bytes)).unwrap();
    assert!(b.summary(true).unwrap().contains("open=4"));
    assert_eq!(b.summary(false), Err("live"));
}

#[test]
fn given_released_worker_when_reported_held_then_refuse() {
    let mut b = Book::default();
    b.observe(1, Take(Data)).unwrap();
    b.observe(1, Dispatch).unwrap();
    assert_eq!(b.summary(true), Err("held"));
}

#[test]
fn given_partial_reservation_when_released_then_keep_factories_distinct() {
    let mut b = Book::default();
    b.observe(1, Take(Library)).unwrap();
    b.observe(2, Take(Function)).unwrap();
    b.observe(3, Take(Length)).unwrap();
    b.observe(2, Release).unwrap();
    b.observe(1, Release).unwrap();
    b.observe(3, Release).unwrap();
    assert!(b.summary(false).unwrap().contains("bytes=0/0 length=1/1"));
}
