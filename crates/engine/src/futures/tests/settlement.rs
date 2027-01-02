//! Frozen transport samples for VIV-01. No device equations are executed.
use super::*;
use crate::{
    clock::{Clock, Event, Resolution},
    delegation::{Finding, Receipt, Session},
    game::{ActionKey, WalkOutcome, WalkReply},
    pickup::{self, Claim, Entry, Stage, Status},
};

const ARRIVAL: u32 = 1_296_408;
const EVENT: Event = Event {
    id: 15021,
    actor: 7,
    phase: 0,
    priority: 0,
    resource: 0,
    start: 1_296_408,
    due: 1_296_409,
};

fn receipt() -> Receipt {
    let key = ActionKey {
        branch: 4,
        revision: 15403,
        id: 15408,
    };
    let outcome = WalkOutcome::Arrived { at: ARRIVAL.into() };
    Receipt {
        report: WalkReply { key, outcome },
        revision: 15405,
        finding: Finding::Door,
        place: 1,
        collection: pickup::Receipt {
            id: 15040,
            actor: 7,
            at: ARRIVAL,
            entry: Entry::Collect(15030),
            status: Status::Obstructed,
            claim: None,
        },
        next: EVENT,
    }
}

fn waiting() -> Claim {
    Claim {
        stage: Stage::Paid,
        amount: 0,
        changed_at: ARRIVAL + 1,
        pending: Some(Event {
            id: 15041,
            start: EVENT.due,
            due: EVENT.due + 1,
            ..EVENT
        }),
    }
}

#[test]
fn given_a_pass_ending_on_arrival_when_continuing_then_refuse_the_profile() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/missing-test-worker", root).unwrap();
    let prior = census(15, Some(market(Policy::Retain)));
    let reserved = Session::recorded_door(receipt(), Some(ARRIVAL));
    let before = reserved.clone();
    assert!(matches!(
        prior.after_pickup(&gpu, &reserved, Order::Forward, 64),
        Err(SocietyError::Refused(Refusal::Invalid))
    ));
    assert_eq!(reserved, before);
    let plain = Session::recorded_door(receipt(), None);
    assert!(matches!(
        prior.after_pickup(&gpu, &plain, Order::Forward, 64),
        Err(BAD)
    ));
}

#[test]
fn given_a_confirmed_door_when_transferred_then_bind_the_next_event_and_receipt() {
    let input = settlement::request(receipt(), waiting(), 9, ARRIVAL + 1).unwrap();
    assert_eq!(
        input,
        [
            3,
            7,
            9,
            1,
            15030,
            15040,
            ARRIVAL,
            ARRIVAL + 1,
            ARRIVAL + 1,
            2,
            2,
            ARRIVAL + 2
        ]
    );
}

#[test]
fn given_a_consumed_order_when_transferred_then_there_is_no_future_authorization() {
    let mut r = receipt();
    r.finding = Finding::Collected;
    r.collection.status = Status::Applied;
    let eaten = Claim {
        stage: Stage::Eaten,
        pending: None,
        ..waiting()
    };
    let input = settlement::request(r, eaten, 9, ARRIVAL + 1).unwrap();
    assert_eq!(input[9..], [1, 1, 0]);
}

#[test]
fn given_an_unrelated_collection_when_handed_off_then_reject_the_envelope() {
    let mut r = receipt();
    r.collection.entry = Entry::Eat(15030);
    assert_eq!(settlement::request(r, waiting(), 9, ARRIVAL + 1), Err(BAD));
    let mut stale = receipt();
    stale.report.outcome = WalkOutcome::Blocked { at: ARRIVAL.into() };
    assert_eq!(
        settlement::request(stale, waiting(), 9, ARRIVAL + 1),
        Err(BAD)
    );
}

#[test]
fn given_a_foreign_status_or_stage_when_handed_off_then_refuse_before_dispatch() {
    let mut r = receipt();
    r.collection.status = Status::Applied;
    assert_eq!(settlement::request(r, waiting(), 9, ARRIVAL + 1), Err(BAD));
    let held = Claim {
        stage: Stage::Reserved,
        ..waiting()
    };
    assert_eq!(
        settlement::request(receipt(), held, 9, ARRIVAL + 1),
        Err(BAD)
    );
}

#[test]
fn given_recorded_grants_when_archived_then_every_draw_and_the_ledger_are_bound() {
    let mut month = settlement::Month {
        census: census(30, Some(market(Policy::Retain))),
        ledger: pickup::paid(),
        clock: Clock {
            now: 2592322,
            seed: 91,
            cursor: 7,
            events: vec![],
        },
        draws: [2, 4, 6, 8],
        grants: vec![Resolution {
            event: EVENT,
            granted: true,
            draw: 77,
        }],
    };
    let bytes = month.trace();
    assert_eq!(bytes.get(..4), Some(b"HCX2".as_slice()));
    assert!(archive::parse(&bytes).is_err());
    let (body, tag) = bytes.split_last_chunk::<8>().unwrap();
    assert_eq!(checksum(body), u64::from_le_bytes(*tag));
    let journal = month.ledger.save();
    assert!(body.windows(journal.len()).any(|window| window == journal));
    month.draws[3] ^= 1;
    assert!(month.trace() != bytes);
    month.draws[3] ^= 1;
    month.grants[0].draw ^= 1;
    assert!(month.trace() != bytes);
}

fn clock() -> Clock {
    Clock {
        now: 13,
        seed: 91,
        cursor: 5,
        events: vec![],
    }
}

fn at_counter() -> Month {
    Month::start(
        &census(15, Some(market(Policy::Retain))),
        &pickup::paid(),
        &clock(),
        [7; 4],
    )
    .unwrap()
}

fn retry() -> crate::clock::Tick {
    crate::clock::Tick {
        clock: Clock {
            now: EVENT.due,
            cursor: 6,
            ..clock()
        },
        resolved: vec![Resolution {
            event: EVENT,
            granted: true,
            draw: 7,
        }],
        active: vec![],
        next: [8; 4],
    }
}

#[test]
fn given_a_displaced_or_busy_clock_when_preparing_then_require_a_synchronized_cut() {
    let prior = census(15, Some(market(Policy::Retain)));
    let late = Clock { now: 14, ..clock() };
    let busy = Clock {
        events: vec![EVENT],
        ..clock()
    };
    assert!(Month::start(&prior, &pickup::paid(), &late, [7; 4]).is_err());
    assert!(Month::start(&prior, &pickup::paid(), &busy, [7; 4]).is_err());
}

#[test]
fn given_the_only_grant_when_attached_then_record_the_decision_and_clock_together() {
    let mut month = at_counter();
    let planned = retry().resolved[0];
    assert_eq!(month.accept(EVENT, retry()), Ok(planned));
    assert_eq!(month.grants(), &[planned]);
    assert_eq!(month.clock(), &retry().clock);
    assert_eq!(month.draws, retry().next);
    assert_eq!(month.ledger(), &pickup::paid());
    assert_eq!(month.day(7, 15), Some(Day([0; WORDS])));
}

#[test]
fn given_a_changed_draw_when_attaching_the_only_grant_then_preserve_the_cut() {
    let mut month = at_counter();
    let original = month.trace();
    let mut changed = retry();
    changed.resolved[0].draw = 70;
    assert_eq!(month.accept(EVENT, changed), Err(BAD));
    assert!(month.trace() == original);
}

#[test]
fn given_a_foreign_or_refused_grant_when_attaching_then_preserve_the_last_clock() {
    let mut month = at_counter();
    let original = month.trace();
    let mut refused = retry();
    refused.resolved[0].granted = false;
    assert_eq!(month.accept(EVENT, refused), Err(BAD));
    assert_eq!(month.accept(Event { id: 41, ..EVENT }, retry()), Err(BAD));
    let mut missing = retry();
    missing.resolved.clear();
    assert_eq!(month.accept(EVENT, missing), Err(BAD));
    assert!(month.trace() == original);
}

#[test]
fn given_an_idle_clock_when_closed_then_no_grants_or_draws_can_be_invented() {
    let mut month = at_counter();
    let mut idle = crate::clock::Tick {
        clock: Clock {
            now: 2_592_322,
            ..clock()
        },
        resolved: vec![],
        active: vec![],
        next: [7; 4],
    };
    assert_eq!(month.close(retry()), Err(BAD));
    idle.next[0] ^= 1;
    assert_eq!(month.close(idle.clone()), Err(BAD));
    idle.next[0] ^= 1;
    assert_eq!(month.close(idle), Ok(()));
    assert_eq!(month.clock().now, 2_592_322);
    assert!(month.grants().is_empty());
}

#[test]
fn given_a_reported_door_when_the_device_verified_obstruction_then_continue_the_same_order() {
    let mut door = receipt();
    door.report.outcome = WalkOutcome::DoorLocked { at: ARRIVAL.into() };
    assert_eq!(
        settlement::request(door, waiting(), 9, ARRIVAL + 1).unwrap(),
        [
            3,
            7,
            9,
            1,
            15030,
            15040,
            ARRIVAL,
            ARRIVAL + 1,
            ARRIVAL + 1,
            2,
            2,
            ARRIVAL + 2
        ]
    );
}

#[test]
fn given_a_reported_door_when_the_record_says_collected_then_refuse() {
    let mut door = receipt();
    door.report.outcome = WalkOutcome::DoorLocked { at: ARRIVAL.into() };
    door.finding = Finding::Collected;
    door.collection.status = Status::Applied;
    let eaten = Claim {
        stage: Stage::Eaten,
        pending: None,
        ..waiting()
    };
    assert_eq!(settlement::request(door, eaten, 9, ARRIVAL + 1), Err(BAD));
}

#[test]
fn given_a_reported_door_when_the_clock_differs_then_refuse() {
    let mut door = receipt();
    door.report.outcome = WalkOutcome::DoorLocked {
        at: u64::from(ARRIVAL) + 1,
    };
    assert_eq!(
        settlement::request(door, waiting(), 9, ARRIVAL + 1),
        Err(BAD)
    );
}

#[test]
fn given_a_reported_door_when_the_order_was_already_consumed_then_refuse() {
    let mut door = receipt();
    door.report.outcome = WalkOutcome::DoorLocked { at: ARRIVAL.into() };
    let eaten = Claim {
        stage: Stage::Eaten,
        pending: None,
        ..waiting()
    };
    assert_eq!(settlement::request(door, eaten, 9, ARRIVAL + 1), Err(BAD));
}

fn locked() -> Receipt {
    let mut door = receipt();
    door.report.outcome = WalkOutcome::DoorLocked { at: ARRIVAL.into() };
    door
}

#[test]
fn given_a_door_when_the_follow_up_and_ledger_seconds_diverge_then_refuse() {
    let mut late = locked();
    late.next.due += 1;
    assert_eq!(
        settlement::request(late, waiting(), 9, ARRIVAL + 2),
        Err(BAD)
    );
    assert_eq!(
        settlement::request(locked(), waiting(), 9, ARRIVAL),
        Err(BAD)
    );
}

#[test]
fn given_a_door_when_the_retry_is_missing_or_delayed_then_refuse() {
    let mut claim = waiting();
    claim.pending.as_mut().unwrap().due += 1;
    assert_eq!(
        settlement::request(locked(), claim, 9, ARRIVAL + 1),
        Err(BAD)
    );
    claim.pending = None;
    assert_eq!(
        settlement::request(locked(), claim, 9, ARRIVAL + 1),
        Err(BAD)
    );
}

#[test]
fn given_a_retry_when_the_meal_has_no_duration_then_refuse_it() {
    let words = [15042, 15043, 1, 1296410, 1296410];
    assert_eq!(settlement::Retry::decode(&words, Some(1296410)), Err(BAD));
}

#[test]
fn given_an_incomplete_census_when_starting_then_require_the_visit_and_its_market() {
    let early = census(14, Some(market(Policy::Retain)));
    let absent = census(15, None);
    let expected = SocietyError::Refused(Refusal::Time);
    assert_eq!(
        Month::start(&early, &pickup::paid(), &clock(), [7; 4]).err(),
        Some(expected)
    );
    assert_eq!(
        Month::start(&absent, &pickup::paid(), &clock(), [7; 4]).err(),
        Some(expected)
    );
}

#[test]
fn given_an_unsettled_clock_when_attaching_a_grant_then_preserve_the_cut() {
    let mut month = at_counter();
    let original = month.trace();
    let mut busy = retry();
    busy.clock.events.push(EVENT);
    assert_eq!(month.accept(EVENT, busy), Err(BAD));
    let mut late = retry();
    late.clock.now += 1;
    assert_eq!(month.accept(EVENT, late), Err(BAD));
    let mut reused = retry();
    reused.clock.cursor -= 1;
    assert_eq!(month.accept(EVENT, reused), Err(BAD));
    assert!(month.trace() == original);
}

#[test]
fn given_an_unfinished_clock_when_closing_then_reject_pending_events_or_a_changed_cursor() {
    let mut month = at_counter();
    let original = month.trace();
    let mut tick = crate::clock::Tick {
        clock: Clock {
            now: 2_592_322,
            events: vec![EVENT],
            ..clock()
        },
        resolved: vec![],
        active: vec![],
        next: [7; 4],
    };
    assert_eq!(month.close(tick.clone()), Err(BAD));
    tick.clock.events.clear();
    tick.clock.now -= 1;
    assert_eq!(month.close(tick.clone()), Err(BAD));
    tick.clock.now += 1;
    tick.clock.cursor += 1;
    assert_eq!(month.close(tick), Err(BAD));
    assert!(month.trace() == original);
}
