//! Frozen decision packets. Alter one field at a time to isolate a broken binding.
use super::*;

fn reject(old: Frame, input: Command, packet: &[u32], field: usize, value: u32) {
    let mut damaged = packet.to_vec();
    damaged[field] = value;
    assert_eq!(decode(old, input, &damaged), Err(Reply), "word {field}");
}

fn barrier() -> Frame {
    let mut f = A;
    f.0[6] = 10;
    f.0[21] = 17;
    f.0[35] = 1;
    f
}

fn retried() -> Frame {
    let mut f = CLOSED;
    f.0[6] = 11;
    f.0[21] = 18;
    f.0[35] = 3;
    f
}

#[test]
fn given_an_open_arrival_second_when_waiting_then_no_time_or_posting_can_escape() {
    let f = barrier();
    let input = advance(21, Filter::None);
    let w = packet(f, &[0, 0, 2, 0]);
    let d = decode(f, input, &w).unwrap();
    assert_eq!(d.effect, Effect::Still);
    assert_eq!(d.reason, Reason::Awaiting);
    assert_eq!(d.frame.pending(), A.pending());
    reject(f, input, &w, 37, 17);
    reject(f, input, &w, 38, 1);
    reject(f, input, &w, 39, 8);
    reject(f, input, &w, 6, 11);
    reject(f, input, &w, 36, 1);
    assert_eq!(decode(CLOSED, input, &packet(CLOSED, &[0; 4])), Err(Reply));
}

#[test]
fn given_a_condition_when_closing_then_keep_the_original_pending_walk() {
    let input = advance(20, Filter::Actor(7));
    let mut w = packet(A, &[1, 14, 1, 0]);
    w[6] = 10;
    w[21] = 14;
    assert_eq!(decode(A, input, &w).unwrap().frame.pending(), A.pending());
    reject(A, input, &w, 21, 12);
    reject(A, input, &w, 22, 1);
    reject(A, input, &w, 35, 1);
    reject(A, input, &w, 37, 15);
    reject(A, input, &w, 38, 3);
    reject(A, input, &w, 39, 8);
}

#[test]
fn given_an_issued_key_when_cutting_then_bind_action_parent_and_order() {
    let input = advance(17, Filter::None);
    let w = packet(barrier(), &[1, 16, 2, 0]);
    assert_eq!(decode(A, input, &w).unwrap().until, 16);
    reject(A, input, &w, 5, 2);
    reject(A, input, &w, 28, 1);
    reject(A, input, &w, 31, 9);
    reject(A, input, &w, 34, 8);
    reject(A, input, &w, 35, 0);
}

#[test]
fn given_a_child_when_reissuing_then_change_only_the_key_and_revision() {
    let fork = command(4, &[7, 1]);
    let mut child = packet(A, &[0; 4]);
    child[..4].copy_from_slice(&[7, 1, 10, 0]);
    child[6] = 10;
    assert_eq!(decode(A, fork, &child).unwrap().frame.parent(), Some(KEY));
    reject(A, fork, &child, 1, 0);
    reject(A, fork, &child, 2, 9);
    reject(A, fork, &child, 21, 14);
    reject(A, fork, &child, 30, 1);
    reject(A, fork, &child, 35, 1);
}

#[test]
fn given_a_door_command_when_confirmed_then_it_cannot_move_the_buyer() {
    let lock = command(3, &[5, 11, 15, 20]);
    let mut w = packet(A, &[0; 4]);
    w[6] = 10;
    w[19..21].copy_from_slice(&[15, 20]);
    assert_eq!(decode(A, lock, &w).unwrap().frame.place(), 3);
    reject(A, lock, &w, 25, 11);
    reject(A, lock, &w, 21, 15);
    reject(A, lock, &w, 20, 19);
}

#[test]
fn given_an_engine_arrival_when_decoded_then_bind_the_physical_second() {
    let mut start = A;
    start.0[18] = 0;
    let input = advance(20, Filter::None);
    let mut w = packet(ARRIVAL, &POST);
    w[18] = 0;
    w[22] = 1;
    w[44] = 40;
    let d = decode(start, input, &w).unwrap();
    assert_eq!(d.event.unwrap().resource, 40);
    assert_eq!(
        d.frame.accepted().unwrap().outcome,
        WalkOutcome::Arrived { at: 17 }
    );
    assert_eq!(d.frame.pending(), None);
    reject(start, input, &w, 22, 0);
    reject(start, input, &w, 23, 16);
    reject(start, input, &w, 24, 1);
    reject(start, input, &w, 37, 16);
    reject(start, input, &w, 39, 8);
}

#[test]
fn given_the_walk_event_when_decoded_then_bind_participant_and_interval() {
    let input = report(DOOR);
    let w = packet(ARRIVAL, &POST);
    reject(A, input, &w, 42, 8);
    reject(A, input, &w, 44, 41);
    reject(A, input, &w, 45, 1);
    reject(A, input, &w, 46, 14);
    reject(A, input, &w, 47, 13);
    reject(A, input, &w, 47, 18);
}

#[test]
fn given_a_collection_when_confirmed_then_bind_operation_phase_and_finding() {
    let w = packet(CLOSED, &COLLECT);
    reject(ARRIVAL, G, &w, 22, 1);
    reject(ARRIVAL, G, &w, 24, 6);
    reject(ARRIVAL, G, &w, 25, 12);
    reject(ARRIVAL, G, &w, 35, 1);
    reject(ARRIVAL, G, &w, 37, 18);
    reject(ARRIVAL, G, &w, 39, 9);
    assert_eq!(decode(CLOSED, G, &w), Err(Reply));
}

#[test]
fn given_a_review_event_when_confirmed_then_require_the_issued_deadline() {
    let w = packet(CLOSED, &COLLECT);
    let event = decode(ARRIVAL, G, &w).unwrap().event.unwrap();
    assert_eq!((event.phase, event.resource, event.due), (0, 0, 18));
    reject(ARRIVAL, G, &w, 43, 5);
    reject(ARRIVAL, G, &w, 44, 40);
    reject(ARRIVAL, G, &w, 46, 16);
    reject(ARRIVAL, G, &w, 47, 19);
    let idle = packet(A, &[0, 0, 0, 0, 1, 50, 7, 0, 0, 0, 17, 18]);
    assert_eq!(decode(A, advance(13, Filter::None), &idle), Err(Reply));
}

#[test]
fn given_carried_food_when_eating_then_use_the_follow_up_operation() {
    let mut taken = CLOSED;
    taken.0[22] = 1;
    taken.0[24] = 1;
    let mut end = retried();
    end.0[22] = 1;
    end.0[24] = 1;
    let w = packet(end, &[5, 18, 3, 9]);
    let input = command(5, &[]);
    let eaten = decode(taken, input, &w).unwrap();
    assert_eq!(eaten.effect, Effect::Eat);
    assert_eq!((eaten.until, eaten.operation, eaten.event), (18, 9, None));
    reject(taken, input, &w, 38, 2);
    reject(taken, input, &w, 39, 8);
}

#[test]
fn given_a_retry_when_acknowledged_then_preserve_the_original_attempt() {
    let input = command(5, &[]);
    let w = packet(retried(), &[4, 18, 3, 9]);
    let d = decode(CLOSED, input, &w).unwrap();
    assert_eq!(d.frame.accepted(), Ok(DOOR));
    reject(CLOSED, input, &w, 21, 19);
    reject(CLOSED, input, &w, 24, 1);
    reject(CLOSED, input, &w, 26, 19);
    reject(CLOSED, input, &w, 35, 2);
    reject(CLOSED, input, &w, 38, 0);
}

#[test]
fn given_an_old_report_when_replayed_then_keep_the_completed_retry() {
    let input = report(DOOR);
    let f = retried();
    let w = packet(f, &[3, 0, 3, 0]);
    let d = decode(f, input, &w).unwrap();
    assert_eq!((d.effect, d.frame), (Effect::Replay, f));
    reject(f, input, &w, 6, 12);
    reject(f, input, &w, 38, 2);
    assert_eq!(
        decode(ARRIVAL, input, &packet(ARRIVAL, &[3, 0, 3, 0])),
        Err(Reply)
    );
    assert_eq!(decode(f, input, &packet(f, &POST)), Err(Reply));
}
