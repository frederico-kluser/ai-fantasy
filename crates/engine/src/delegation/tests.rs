//! Fixed protocol samples. No device or CPU simulation.
use super::*;
mod session;
mod storage_cases;
mod transition;
use crate::{
    pickup,
    world_map::{Building, Itinerary, Route, Scenario},
};
use wire::{Effect, advance, command, decode, report};

const KEY: ActionKey = ActionKey {
    branch: 2,
    revision: 9,
    id: 0x1_0000_0005,
};
const PASS: Reservation = Reservation {
    id: 6,
    actor: 7,
    offer: 40,
    until: 20,
};
const DOOR: WalkReply = WalkReply {
    key: KEY,
    outcome: WalkOutcome::DoorLocked { at: 17 },
};
const A: Frame = Frame([
    2,
    0,
    9,
    0,
    5,
    1,
    9,
    0,
    7,
    3,
    11,
    13,
    17,
    5,
    40,
    6,
    6,
    20,
    1,
    0,
    0,
    13,
    0,
    0,
    0,
    3,
    0,
    2,
    0,
    9,
    0,
    8,
    50,
    0x8000_0000,
    7,
    0,
]);
const ARRIVAL: Frame = Frame([
    2,
    0,
    9,
    0,
    5,
    1,
    10,
    0,
    7,
    3,
    11,
    13,
    17,
    5,
    40,
    6,
    6,
    20,
    1,
    0,
    0,
    17,
    3,
    17,
    0,
    3,
    0,
    2,
    0,
    9,
    0,
    8,
    50,
    0x8000_0000,
    7,
    0,
]);
const CLOSED: Frame = Frame([
    2,
    0,
    9,
    0,
    5,
    1,
    10,
    0,
    7,
    3,
    11,
    13,
    17,
    5,
    40,
    6,
    6,
    20,
    1,
    0,
    0,
    17,
    3,
    17,
    3,
    11,
    18,
    2,
    0,
    9,
    0,
    8,
    50,
    0x8000_0000,
    7,
    2,
]);
const POST: [u32; 12] = [2, 17, 3, 0, 5, 1, 7, 5, 0, 0, 13, 17];
const COLLECT: [u32; 12] = [6, 17, 3, 8, 1, 50, 7, 0, 0, 0, 17, 18];
const G: [u32; 10] = [6, 1, 1, 5, 1, 7, 17, 0x8000_0000, 7, 7];

fn agenda() -> Clock {
    Clock {
        now: 13,
        seed: 91,
        cursor: 7,
        events: vec![],
    }
}

fn origin<'a>(ledger: &'a Ledger, clock: &'a Clock) -> Origin<'a> {
    const SHOP: [Building; 1] = [Building {
        id: 1,
        place: 11,
        capacity: 4,
    }];
    const EDGE: [Route; 1] = [Route {
        id: 1,
        from: 3,
        to: 11,
        seconds: 4,
    }];
    let s = Scenario {
        population: 10,
        crisis: false,
    };
    let map = WorldMap::import(&[3, 11], &SHOP, &EDGE, s).unwrap();
    Origin {
        key: KEY,
        order: 6,
        operation: 8,
        objective: 50,
        from: 3,
        map,
        pass: Some(PASS),
        control: Control::Delegated,
        ledger,
        clock,
    }
}

fn packet(frame: Frame, tail: &[u32]) -> Vec<u32> {
    let mut w = frame.0.to_vec();
    w.extend(tail);
    w
}

fn local() -> Event {
    pickup::paid()
        .receipt(6)
        .unwrap()
        .claim
        .unwrap()
        .pending
        .unwrap()
}

#[test]
fn given_a_paid_cut_when_framed_then_bind_both_clocks_and_the_pass() {
    let ledger = pickup::paid();
    let clock = agenda();
    let o = origin(&ledger, &clock);
    let itinerary = Itinerary {
        from: 3,
        to: 11,
        departure: 13,
        arrival: 17,
        routes: vec![1],
    };
    assert_eq!(Frame::initial(o, &itinerary, 7, local()), Ok(A));
    let cmd = wire::opening(o, local()).unwrap();
    assert_eq!(cmd, [0, 13, 7, 13, 14, 1, 7, 40, 0, 0]);
    let row = A.request(&clock, cmd);
    assert_eq!(row[46..], [13, 0, 13, 0, 91, 0, 7, 0, 0]);
    assert_eq!(
        decode(A, cmd, &packet(A, &[0; 4])).unwrap().effect,
        Effect::Still
    );
    assert_eq!(A.order(), 6);
    assert_eq!(A.objective(), 50);
    assert_eq!(A.local(), local().id);
    assert_eq!(A.pending().unwrap().key(), KEY);
    assert_eq!(CLOSED.pending(), None);
    assert_eq!(CLOSED.place(), 11);
}

#[test]
fn given_large_inputs_when_narrowed_then_fail_closed() {
    let ledger = pickup::paid();
    let clock = agenda();
    let mut o = origin(&ledger, &clock);
    let overflow = Err(SocietyError::Refused(Refusal::Range));
    o.operation = u32::MAX;
    assert_eq!(wire::opening(o, local()), overflow);
    let trip = Itinerary {
        from: 3,
        to: 11,
        departure: 13,
        arrival: u64::MAX,
        routes: vec![1],
    };
    assert!(Frame::initial(o, &trip, 7, local()).is_err());
    let mut bad = A;
    bad.0[12] = 13;
    assert_eq!(bad.walk(), Err(Reply));
    bad.0[12] = 12;
    assert_eq!(bad.walk(), Err(Reply));
}

#[test]
fn given_a_door_when_encoded_then_keep_the_physical_grants_and_follow_up() {
    let d = decode(A, report(DOOR), &packet(ARRIVAL, &POST)).unwrap();
    assert_eq!(d.effect, Effect::Walk);
    assert_eq!(d.frame.accepted(), Ok(DOOR));
    let trip = Resolution {
        event: d.event.unwrap(),
        granted: true,
        draw: 4,
    };
    let shop = Resolution {
        event: local(),
        granted: true,
        draw: 2,
    };
    assert_eq!(wire::grants(trip, shop), Ok(G));
    let posted = decode(ARRIVAL, G, &packet(CLOSED, &COLLECT)).unwrap();
    assert_eq!(posted.event.unwrap().id, 0x32_0000_0001);
    assert_eq!(posted.frame.finding(), Ok(Finding::Door));
    let repeat = decode(CLOSED, report(DOOR), &packet(CLOSED, &[3, 0, 3, 0])).unwrap();
    assert_eq!(repeat.effect, Effect::Replay);
    let mut done = CLOSED;
    done.0[6] = 11;
    done.0[21] = 18;
    done.0[35] = 3;
    let next = command(5, &[]);
    assert_eq!(
        decode(CLOSED, next, &packet(done, &[4, 18, 3, 9]))
            .unwrap()
            .effect,
        Effect::Retry
    );
    assert_eq!(
        decode(CLOSED, next, &packet(done, &[4, 18, 3, 8])),
        Err(Reply)
    );
}

#[test]
fn given_a_foreign_reference_when_decoded_then_reject_the_entire_packet() {
    let i = report(DOOR);
    let mut w = packet(ARRIVAL, &POST);
    assert_eq!(decode(A, i, &w[..35]), Err(Reply));
    assert_eq!(decode(A, i, &w[..39]), Err(Reply));
    assert_eq!(decode(A, i, &w[..47]), Err(Reply));
    w[43] = 3;
    assert_eq!(decode(A, i, &w), Err(Reply));
    w[43] = 5;
    w[40] = 7;
    assert_eq!(decode(A, i, &w), Err(Reply));
    w[40] = 5;
    w[22] = 2;
    assert_eq!(decode(A, i, &w), Err(Reply));
    w[22] = 1;
    assert_eq!(decode(A, i, &w), Err(Reply));
    w[22] = 0;
    assert_eq!(decode(A, i, &w), Err(Reply));
    w[22] = 3;
    w[8] = 5;
    assert_eq!(decode(A, i, &w), Err(Reply));
    w[8] = 7;
    w[2] = 8;
    assert_eq!(decode(A, i, &w), Err(Reply));
}

#[test]
fn given_a_wrong_revision_or_missing_event_when_completed_then_reject_the_posting() {
    let mut w = packet(CLOSED, &COLLECT);
    assert_eq!(decode(ARRIVAL, G, &w[..40]), Err(Reply));
    w[41] = 0;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    w[41] = 50;
    w[6] = 13;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    w[6] = 8;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    w[6] = 10;
    w[19] = 15;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    w[19] = 0;
    w[35] = 4;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    w[35] = 2;
    w[36] = 5;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
    w[36] = 6;
    w[38] = 7;
    assert_eq!(decode(ARRIVAL, G, &w), Err(Reply));
}

#[test]
fn given_a_lock_or_child_when_acknowledged_then_preserve_the_issuing_key() {
    let mut w = packet(A, &[0; 4]);
    w[6] = 10;
    w[19..21].copy_from_slice(&[16, 21]);
    let gate = command(3, &[5, 11, 16, 21]);
    assert_eq!(decode(A, gate, &w).unwrap().frame.key(), KEY);
    w[20] = 22;
    assert_eq!(decode(A, gate, &w), Err(Reply));
    let fork = command(4, &[3, 1]);
    let mut child = packet(A, &[0; 4]);
    child[..4].copy_from_slice(&[3, 1, 10, 0]);
    child[6] = 10;
    let f = decode(A, fork, &child).unwrap().frame;
    assert_eq!(f.parent(), Some(KEY));
    assert_eq!(f.key().branch, 0x1_0000_0003);
    child[27] = 8;
    assert_eq!(decode(A, fork, &child), Err(Reply));
}

#[test]
fn given_barrier_and_deadline_packets_when_parsed_then_keep_the_closed_second() {
    let input = advance(20, Filter::First);
    let mut w = packet(A, &[1, 14, 1, 0]);
    w[6] = 10;
    w[21] = 14;
    assert_eq!(decode(A, input, &w).unwrap().reason, Reason::Condition);
    w[38] = 0;
    assert_eq!(decode(A, input, &w).unwrap().reason, Reason::Horizon);
    w[35] = 1;
    w[21] = 17;
    w[38] = 2;
    assert_eq!(decode(A, input, &w), Err(Reply));
    w[37] = 16;
    let d = decode(A, input, &w).unwrap();
    assert_eq!(d.reason, Reason::Awaiting);
    assert_eq!(d.frame.pending(), A.pending());
}

#[test]
fn given_a_projection_when_referenced_then_only_decode_the_original_person() {
    let mut w = packet(A, &[7, 13, 1, 7]);
    assert_eq!(wire::projection(A, &w).unwrap().person, Some(7));
    w[39] = 5;
    assert_eq!(wire::projection(A, &w), Err(Reply));
    w[38..].copy_from_slice(&[0, 0]);
    assert_eq!(wire::projection(A, &w).unwrap().person, None);
    w[37] = 14;
    assert_eq!(wire::projection(A, &w), Err(Reply));
    assert_eq!(wire::projection(CLOSED, &w), Err(Reply));
}
