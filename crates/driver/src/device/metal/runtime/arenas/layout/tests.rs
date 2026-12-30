// Test plan: require three disjoint whole pages, verify the full map while
// waiting, reject skipped or duplicate events and prove terminal exhaustion
// with an independent byte count across a warmup and 10,000 replacements.
use super::{Error, Layout, PAGE};
use hermeneutic_memory::arena::State;

// Intentionally adjacent and out of order. No class implies a physical order.
const BASES: [u64; 3] = [2 * PAGE, PAGE, 3 * PAGE];
const EXPECTED: [u64; 22] = [
    52,
    0,
    0,
    2_097_100,
    112,
    0,
    0,
    2_097_040,
    2_096_889,
    263,
    0,
    0,
    2_096_881,
    256,
    15,
    0,
    3,
    776,
    u64::MAX - 10_000,
    u64::MAX,
    10_000,
    1,
];

#[test]
fn given_an_invalid_page_when_binding_then_no_launch_can_use_it() {
    let invalid = |bases| matches!(Layout::new(bases), Err(Error::Input));
    assert!(invalid([0, PAGE, 3 * PAGE]));
    assert!(invalid([2 * PAGE, 8, 3 * PAGE]));
    assert!(invalid([2 * PAGE, PAGE, 3 * PAGE + 8]));
    assert!(invalid([2 * PAGE, PAGE, u64::MAX - 255]));
}

#[test]
fn given_intersecting_pages_when_binding_then_reject_even_unused_overlap() {
    let invalid = |bases| matches!(Layout::new(bases), Err(Error::Input));
    assert!(invalid([PAGE, PAGE, 3 * PAGE]));
    assert!(invalid([PAGE, 3 * PAGE, 2 * PAGE - 256]));
    assert!(invalid([PAGE, 2 * PAGE, 3 * PAGE - 256]));
}

#[test]
fn given_an_unconfirmed_scratch_when_the_wrong_event_arrives_then_keep_it_reserved() {
    let mut layout = Layout::new(BASES).unwrap();
    layout.begin(1).unwrap();
    assert_eq!(layout.begin(2), Err(Error::Verification));
    assert_eq!(layout.complete(2), Err(Error::Verification));
    let waiting = layout
        .temporary
        .arena
        .map()
        .find(|r| r.offset == 776)
        .unwrap();
    assert_eq!((waiting.bytes, waiting.state), (8, State::Waiting(1)));
    layout.complete(1).unwrap();
    assert_eq!(layout.temporary.arena.usage().fragmentation, 15);
    assert_eq!(layout.complete(1), Err(Error::Verification));
}

#[test]
fn given_a_gap_or_duplicate_when_starting_then_preserve_the_next_valid_event() {
    let mut layout = Layout::new(BASES).unwrap();
    assert_eq!(layout.begin(0), Err(Error::Verification));
    assert_eq!(layout.begin(2), Err(Error::Verification));
    assert_eq!(layout.complete(1), Err(Error::Verification));
    layout.begin(1).unwrap();
    layout.complete(1).unwrap();
    assert_eq!(layout.begin(1), Err(Error::Verification));
    assert_eq!(layout.begin(3), Err(Error::Verification));
    layout.begin(2).unwrap();
    layout.complete(2).unwrap();
    assert_eq!(layout.finish(), Err(Error::Verification));
}

#[test]
fn given_the_last_submission_when_unconfirmed_then_no_ledger_is_available() {
    let mut layout = warmed();
    layout.begin(10_001).unwrap();
    assert_eq!(layout.finish(), Err(Error::Verification));
}

fn warmed() -> Layout {
    let mut layout = Layout::new(BASES).unwrap();
    for event in 1..=10_000 {
        layout.begin(event).unwrap();
        layout.complete(event).unwrap();
    }
    layout
}

#[test]
fn given_ten_thousand_reuses_when_the_last_event_completes_then_retire_at_max() {
    let mut layout = warmed();
    layout.begin(10_001).unwrap();
    layout.complete(10_001).unwrap();
    assert_eq!(layout.begin(10_002), Err(Error::Verification));
    assert_eq!(layout.finish(), Ok(EXPECTED));
}
