//! Consumer-side checks for the physical walk contract.
use hermeneutic_core::game::{ActionKey, PendingWalk, WalkError, WalkOutcome, WalkReply};

const KEY: ActionKey = ActionKey {
    branch: 2,
    revision: 17,
    id: 41,
};
const ARRIVAL: WalkOutcome = WalkOutcome::Arrived { at: 690 };

fn walk() -> PendingWalk {
    PendingWalk::new(KEY, 43, 9, 600, 90).unwrap()
}

fn arrival(key: ActionKey) -> WalkReply {
    WalkReply {
        key,
        outcome: ARRIVAL,
    }
}

#[test]
fn given_a_pending_walk_when_read_then_identity_destination_and_times_survive() {
    let pending = walk();
    assert_eq!(pending.key(), KEY);
    assert_eq!(pending.actor(), 43);
    assert_eq!(pending.destination(), 9);
    assert_eq!(pending.departure(), 600);
    assert_eq!(pending.expected_duration(), 90);
    assert_eq!(pending.expected_arrival(), 690);
}

#[test]
fn given_an_arrival_when_correlated_then_the_report_keeps_its_time() {
    assert_eq!(walk().correlate(arrival(KEY)), Ok(ARRIVAL));
}

#[test]
fn given_a_blocked_road_when_correlated_then_the_attempt_is_unchanged() {
    let pending = walk();
    let outcome = WalkOutcome::Blocked { at: 615 };
    assert_eq!(
        pending.correlate(WalkReply { key: KEY, outcome }),
        Ok(outcome)
    );
    assert_eq!(pending, walk());
}

#[test]
fn given_a_different_branch_when_correlated_then_reject_the_reply() {
    let reply = arrival(ActionKey { branch: 3, ..KEY });
    assert_eq!(walk().correlate(reply), Err(WalkError::WrongBranch));
}

#[test]
fn given_a_different_revision_when_correlated_then_reject_the_reply() {
    let reply = arrival(ActionKey {
        revision: 18,
        ..KEY
    });
    assert_eq!(walk().correlate(reply), Err(WalkError::WrongRevision));
}

#[test]
fn given_a_different_action_when_correlated_then_reject_the_reply() {
    let reply = arrival(ActionKey { id: 42, ..KEY });
    assert_eq!(walk().correlate(reply), Err(WalkError::WrongAction));
}

#[test]
fn given_a_report_before_departure_when_correlated_then_reject_the_time() {
    let reply = WalkReply {
        key: KEY,
        outcome: WalkOutcome::Blocked { at: 599 },
    };
    assert_eq!(walk().correlate(reply), Err(WalkError::BeforeDeparture));
}

#[test]
fn given_zero_duration_when_forming_a_walk_then_reject_the_interval() {
    assert_eq!(
        PendingWalk::new(KEY, 43, 9, 600, 0),
        Err(WalkError::ZeroDuration)
    );
}

#[test]
fn given_an_overflow_when_forming_a_walk_then_never_wrap_time() {
    assert_eq!(
        PendingWalk::new(KEY, 43, 9, u64::MAX - 89, 90),
        Err(WalkError::TimeOverflow)
    );
}

#[test]
fn given_the_last_second_when_reachable_then_preserve_the_full_interval() {
    let walk = PendingWalk::new(KEY, 43, 9, u64::MAX - 90, 90).unwrap();
    assert_eq!(walk.expected_arrival(), u64::MAX);
    assert_eq!(walk.expected_duration(), 90);
}

#[test]
fn given_a_locked_door_when_correlated_then_distinguish_it_from_a_road_obstacle() {
    let outcome = WalkOutcome::DoorLocked { at: 695 };
    assert_eq!(
        walk().correlate(WalkReply { key: KEY, outcome }),
        Ok(outcome)
    );
}
