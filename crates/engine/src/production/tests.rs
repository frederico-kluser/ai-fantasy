//! Frozen wire receipts only. The device resolves all work and payments.
use super::*;
use crate::clock::{Event, Resolution};

const REQUEST: [u32; 23] = [
    3, 80, 0, 42, 5, 12, 500, 7, 10, 3, 9, 0, 7, 1, 100, 0, 220, 0, 220, 0, 30, 3, 2,
];
const RECEIPT: [u32; 15] = [4, 220, 0, 42, 9, 0, 260, 7, 250, 9, 0, 120, 4, 12, 240];

fn workshop() -> Workshop {
    Workshop {
        revision: 3,
        closed_at: 80,
        food: FoodSupply {
            place: 42,
            portions: 5,
        },
        inputs: 12,
        cash: 500,
    }
}

fn shift() -> Shift {
    Shift {
        revision: 3,
        worker: Worker { id: 7, cash: 10 },
        work: Resolution {
            event: Event {
                id: 9,
                actor: 7,
                phase: 1,
                resource: 42,
                priority: 1,
                start: 100,
                due: 220,
            },
            granted: true,
            draw: 1713891541,
        },
        seconds_per_portion: 30,
        inputs_per_portion: 3,
        wage_per_second: 2,
    }
}

#[test]
fn given_a_resolved_shift_when_submitted_then_keep_the_order_and_cost_units() {
    let call = shift().encode(workshop(), 220).unwrap();
    assert_eq!(call.rule(), Rule::Production);
    assert_eq!(&call.fields[2..], REQUEST);
}

#[test]
fn given_a_frozen_receipt_when_read_then_preserve_food_and_both_accounts() {
    let call = Call::new(Rule::Production, &REQUEST).unwrap();
    assert!(valid_reply(&call, &RECEIPT));
    let receipt = Production::decode(&RECEIPT).unwrap();
    assert_eq!(
        receipt.workshop.food,
        FoodSupply {
            place: 42,
            portions: 9
        }
    );
    assert_eq!(receipt.worker, Worker { id: 7, cash: 250 });
    assert_eq!((receipt.workshop.cash, receipt.workshop.inputs), (260, 0));
    assert_eq!(
        (receipt.workshop.revision, receipt.workshop.closed_at),
        (4, 220)
    );
    assert_eq!(
        (receipt.event, receipt.seconds, receipt.produced),
        (9, 120, 4)
    );
    assert_eq!((receipt.consumed, receipt.paid), (12, 240));
}

#[test]
fn given_a_changed_receipt_when_checked_then_reject_any_corrupted_field() {
    let call = Call::new(Rule::Production, &REQUEST).unwrap();
    for index in 0..RECEIPT.len() {
        let mut bad = RECEIPT;
        bad[index] ^= 1;
        assert!(!valid_reply(&call, &bad), "word {index}");
    }
}

#[test]
fn given_a_balanced_but_wrong_transfer_when_checked_then_reject() {
    let call = Call::new(Rule::Production, &REQUEST).unwrap();
    let mut bad = RECEIPT;
    bad[6] = 250;
    bad[8] = 260;
    bad[14] = 250;
    assert!(!valid_reply(&call, &bad));
}

#[test]
fn given_a_truncated_row_when_checked_then_return_no_partial_workshop() {
    let short = Call::new(Rule::Production, &REQUEST[..22]).unwrap();
    let call = Call::new(Rule::Production, &REQUEST).unwrap();
    assert!(!valid_reply(&short, &RECEIPT));
    assert!(!valid_reply(&call, &RECEIPT[..14]));
    assert_eq!(Production::decode(&RECEIPT[..14]), Err(Error::Reply));
}

#[test]
fn given_a_late_event_when_encoded_then_preserve_all_time_and_id_bits() {
    let mut job = shift();
    job.work.event.id = (42_u64 << 32) + 9;
    job.work.event.start = (1_u64 << 32) + 100;
    job.work.event.due = (1_u64 << 32) + 220;
    let call = job.encode(workshop(), u64::MAX).unwrap();
    let mut answer = RECEIPT;
    answer[2] = 1;
    answer[10] = 42;
    assert_eq!(&call.fields[20..22], [u32::MAX, u32::MAX]);
    assert!(valid_reply(&call, &answer));
    let result = Production::decode(&answer).unwrap();
    assert_eq!(result.event, job.work.event.id);
    assert_eq!(result.workshop.closed_at, job.work.event.due);
}

#[test]
fn given_a_travel_phase_when_encoding_a_shift_then_reject_the_unrelated_event() {
    let mut trip = shift();
    trip.work.event.phase = 0;
    assert!(matches!(trip.encode(workshop(), 220), Err(Error::Shape)));
}

#[test]
fn given_another_station_when_encoding_a_shift_then_reject_the_unrelated_resource() {
    let mut other = shift();
    other.work.event.resource = 43;
    assert!(matches!(other.encode(workshop(), 220), Err(Error::Shape)));
}
