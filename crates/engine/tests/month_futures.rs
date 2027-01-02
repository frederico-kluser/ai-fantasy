//! MVP-01 continuity checks on altered receipts. No simulated village is run.
#[path = "../examples/check_society/continuation/checks.rs"]
mod checks;

use checks::{Preview, arrival, journey, reclaimed};
use hermeneutic_core::{
    game::{ActionKey, PendingWalk},
    households::Custody,
};

fn pending(branch: u64, revision: u64) -> PendingWalk {
    let key = ActionKey {
        branch,
        revision,
        id: 16,
    };
    PendingWalk::new(key, 31, 42, 1_310_360, 40).unwrap()
}

#[test]
fn given_a_saved_pending_walk_when_the_game_replies_then_retain_the_exact_issued_key() {
    let path = journey(pending(1, 19), 1, false).unwrap();
    assert_eq!(path.walk, "WALK 1 19 16 31 1 42 1310360 1310400 3");
    assert_eq!(path.report, "REPORT 1 19 16 arrived 1310400");
    assert_eq!(path.event, "EVENT 1 19 16 2 arrived 31 42 1310400");
    assert_eq!(arrival(), 1_310_400);
}

#[test]
fn given_a_fork_when_the_way_is_blocked_then_keep_the_traveler_at_the_origin() {
    let path = journey(pending(2, 20), 1, true).unwrap();
    assert_eq!(path.walk, "WALK 2 20 16 31 1 42 1310360 1310400 3");
    assert_eq!(path.report, "REPORT 2 20 16 blocked 1310400");
    assert_eq!(path.event, "EVENT 2 20 16 2 blocked 31 1 1310400");
}

#[test]
fn given_a_foreign_branch_revision_or_route_when_correlating_then_reject_it() {
    assert!(journey(pending(1, 19), 1, true).is_none());
    assert!(journey(pending(2, 19), 1, true).is_none());
    assert!(journey(pending(1, 19), 0, false).is_none());
    assert!(journey(pending(1, 19), 42, false).is_none());
}

fn claim() -> Custody {
    Custody {
        day: 1_296_000,
        seller: 3,
        price: 6,
    }
}

#[test]
fn given_a_paid_portion_when_collecting_then_refuse_second_payment_or_a_changed_claim() {
    let paid = claim();
    let other = Custody { seller: 8, ..paid };
    assert!(reclaimed(paid, Some(paid), 0, true, None));
    assert!(!reclaimed(paid, Some(paid), 1, true, None));
    assert!(!reclaimed(paid, Some(other), 0, true, None));
    assert!(!reclaimed(paid, Some(paid), 0, false, None));
    assert!(!reclaimed(paid, Some(paid), 0, true, Some(paid)));
}

fn transaction<const N: usize>(words: [u32; N]) -> Vec<u8> {
    words.into_iter().flat_map(u32::to_le_bytes).collect()
}

fn grant(cursor: u32, draw: u32) -> Vec<u8> {
    transaction([
        3600, 0, cursor, 0, 18, 23, 41, 51, 1, 12, 0, 7, 1, 42, 0, 200, 0, 201, 0, 2, draw,
    ])
}

fn request() -> Vec<u8> {
    transaction([
        14, 19, 0, 0, 3600, 0, 98713, 0, 44, 0, 1, 12, 0, 7, 1, 42, 0, 200, 0, 201, 0,
    ])
}

#[test]
fn given_a_previous_preview_when_reading_the_following_grant_then_check_the_draw_and_cursor() {
    let before = Preview {
        seed: 98713,
        cursor: 44,
        next: [32, 41, 12, 7],
    };
    let expected = Preview {
        seed: 98713,
        cursor: 45,
        next: [18, 23, 41, 51],
    };
    assert_eq!(
        checks::grant(&request(), &grant(45, 32), Some(before)),
        Some(expected)
    );
    assert_eq!(
        checks::grant(&request(), &grant(45, 23), Some(before)),
        None
    );
    assert_eq!(
        checks::grant(&request(), &grant(46, 32), Some(before)),
        None
    );
    let changed = Preview {
        seed: 98711,
        ..before
    };
    assert_eq!(
        checks::grant(&request(), &grant(45, 32), Some(changed)),
        None
    );
}

#[test]
fn given_a_damaged_or_unrelated_grant_when_checking_the_next_draw_then_refuse() {
    let mut data = grant(45, 32);
    assert_eq!(checks::grant(&request(), &data[..83], None), None);
    assert_eq!(checks::grant(&request()[1..], &data, None), None);
    data[44] ^= 1;
    assert_eq!(checks::grant(&request(), &data, None), None);
}

#[test]
fn given_a_timeline_trace_when_the_rule_and_length_are_missing_then_reject_the_payload() {
    let mut frame = request();
    assert_eq!(checks::grant(&frame[8..], &grant(45, 32), None), None);
    frame[0] = 18;
    assert_eq!(checks::grant(&frame, &grant(45, 32), None), None);
    frame[0] = 14;
    frame[4] = 18;
    assert_eq!(checks::grant(&frame, &grant(45, 32), None), None);
}
