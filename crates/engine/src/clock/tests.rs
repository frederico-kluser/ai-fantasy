//! Exercise the wire contract with recorded values only.
use super::*;

const EVENT: Event = Event {
    id: 0x1_0000_0002,
    actor: 3,
    phase: 4,
    resource: 5,
    priority: 6,
    start: 0x7_0000_0008,
    due: 0x9_0000_000a,
};

fn clock() -> Clock {
    Clock {
        now: 0x2_0000_0001,
        seed: 0x6_0000_0005,
        cursor: 0x8_0000_0007,
        events: vec![EVENT],
    }
}

const UNTIL: u64 = 0x4_0000_0003;
const RECORD: [u32; 21] = [
    3, 4, 7, 8, 12, 13, 14, 15, 1, 2, 1, 3, 4, 5, 6, 8, 7, 10, 9, 0, 0,
];

#[test]
fn given_distinct_halves_when_packing_then_each_low_word_comes_first() {
    let row = clock().request(UNTIL).unwrap();
    assert_eq!(
        &*row.fields,
        &[
            14, 19, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 1, 3, 4, 5, 6, 8, 7, 10, 9
        ]
    );
}

#[test]
fn given_sixteen_events_when_packing_then_the_entire_payload_fits() {
    let input = Clock {
        events: vec![EVENT; 16],
        ..clock()
    };
    assert_eq!(input.request(UNTIL).unwrap().fields.len(), 171);
}

#[test]
fn given_seventeen_events_when_packing_then_refuse_without_submission() {
    let input = Clock {
        events: vec![EVENT; 17],
        ..clock()
    };
    assert_eq!(input.request(UNTIL), Err(Error::Shape));
}

#[test]
fn given_a_valid_reply_when_checking_then_only_echo_and_structure_matter() {
    let request = clock().request(UNTIL).unwrap();
    assert!(valid_reply(&request, &RECORD));
}

#[test]
fn given_a_device_refusal_when_unpacking_then_keep_its_code() {
    let decision = Decision {
        rule: Rule::Timeline,
        refusal: Some(Refusal::Time),
        values: vec![],
    };
    assert_eq!(
        clock().tick(&[decision]),
        Err(ClockError::Refused(Refusal::Time))
    );
}

#[test]
fn given_a_missing_reply_when_unpacking_then_publish_nothing() {
    assert_eq!(clock().tick(&[]), Err(ClockError::Transport(Error::Reply)));
}

#[test]
fn given_a_truncated_reply_when_checking_then_reject_it() {
    assert!(!valid_reply(
        &clock().request(UNTIL).unwrap(),
        &RECORD[..20]
    ));
}

#[test]
fn given_a_changed_due_time_when_checking_then_reject_it() {
    let mut bad = RECORD;
    bad[18] ^= 1;
    assert!(!valid_reply(&clock().request(UNTIL).unwrap(), &bad));
}

#[test]
fn given_an_unknown_state_when_checking_then_reject_it() {
    let mut bad = RECORD;
    bad[19] = 4;
    assert!(!valid_reply(&clock().request(UNTIL).unwrap(), &bad));
}

#[test]
fn given_a_pending_draw_when_checking_then_reject_it() {
    let mut bad = RECORD;
    bad[19] = 1;
    bad[20] = 42;
    assert!(!valid_reply(&clock().request(UNTIL).unwrap(), &bad));
}

fn mixed_reply() -> Decision {
    Decision {
        rule: Rule::Timeline,
        refusal: None,
        values: vec![
            12, 0, 3, 0, 81, 82, 83, 84, 4, // cut
            2, 0, 22, 0, 4, 5, 0, 0, 10, 0, 2, 47, // granted
            1, 0, 22, 0, 4, 5, 0, 0, 10, 0, 3, 54, // refused
            4, 0, 22, 0, 4, 5, 0, 0, 17, 0, 1, 0, // active
            3, 0, 22, 0, 4, 5, 15, 0, 18, 0, 0, 0, // future
        ],
    }
}

fn mixed_clock() -> Clock {
    let a = Event {
        id: 1,
        actor: 22,
        phase: 0,
        resource: 4,
        priority: 5,
        start: 0,
        due: 10,
    };
    let b = Event { id: 2, ..a };
    let c = Event {
        id: 3,
        start: 15,
        due: 18,
        ..a
    };
    let d = Event {
        id: 4,
        due: 17,
        ..a
    };
    Clock {
        now: 0,
        seed: 31,
        cursor: 1,
        events: vec![a, c, b, d],
    }
}

#[test]
fn given_a_permuted_reply_when_unpacking_then_keep_device_order_and_partition() {
    let input = mixed_clock();
    let [a, c, b, d] = *input.events.first_chunk().unwrap();
    let decision = mixed_reply();
    assert!(valid_reply(&input.request(12).unwrap(), &decision.values));
    let tick = input.tick(&[decision]).unwrap();
    assert_eq!(
        tick.clock,
        Clock {
            now: 12,
            seed: 31,
            cursor: 3,
            events: vec![d, c]
        }
    );
    assert_eq!(
        tick.resolved,
        [
            Resolution {
                event: b,
                granted: true,
                draw: 47
            },
            Resolution {
                event: a,
                granted: false,
                draw: 54
            },
        ]
    );
    assert_eq!(tick.active, [4]);
    assert_eq!(tick.next, [81, 82, 83, 84]);
}

#[test]
fn given_a_repeated_event_when_the_count_still_matches_then_reject_the_reply() {
    let mut reply = mixed_reply();
    reply.values[9] = 1;
    assert!(!valid_reply(
        &mixed_clock().request(12).unwrap(),
        &reply.values
    ));
}

#[test]
fn given_an_empty_schedule_when_unpacking_then_keep_the_full_clock() {
    let input = Clock {
        events: vec![],
        ..clock()
    };
    let decision = Decision {
        rule: Rule::Timeline,
        refusal: None,
        values: vec![3, 4, 7, 8, 12, 13, 14, 15, 0],
    };
    assert!(valid_reply(
        &input.request(UNTIL).unwrap(),
        &decision.values
    ));
    assert_eq!(
        input.tick(&[decision]).unwrap().clock,
        Clock {
            now: UNTIL,
            ..input
        }
    );
}

#[test]
fn given_a_spurious_cursor_advance_when_every_event_is_pending_then_reject_the_reply() {
    let mut bad = RECORD;
    bad[2] += 1;
    assert!(!valid_reply(&clock().request(UNTIL).unwrap(), &bad));
}

#[test]
fn given_a_missing_draw_for_a_losing_bid_when_reading_the_reply_then_reject_it() {
    let mut bad = mixed_reply();
    bad.values[2] -= 1;
    assert!(!valid_reply(
        &mixed_clock().request(12).unwrap(),
        &bad.values
    ));
}

#[test]
fn given_a_wrapped_cursor_when_reading_the_reply_then_reject_it() {
    let mut input = mixed_clock();
    input.cursor = u64::MAX;
    let mut bad = mixed_reply();
    bad.values[2] = 1;
    assert!(!valid_reply(&input.request(12).unwrap(), &bad.values));
}
