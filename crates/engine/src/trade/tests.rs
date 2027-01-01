//! Frozen device rows. The host may reject a receipt, never settle a claim.
use super::*;
use crate::resident::Traits;

const CASH: [u32; 25] = [
    0, 4, 21599, 0, 42, 1, 0, 260, 7, 250, 12, 0, 10, 21600, 0, 0, 0, 4, 7, 1, 7, 21600, 0, 42, 4,
];
const PAID: [u32; 17] = [
    0, 5, 21600, 0, 42, 0, 0, 270, 7, 240, 12, 0, 10, 0, 0, 10, 0,
];
const CREDIT: [u32; 25] = [
    1, 4, 21599, 0, 42, 1, 0, 260, 7, 250, 12, 0, 10, 21600, 0, 22000, 0, 4, 7, 1, 7, 21600, 0, 42,
    4,
];
const OWED: [u32; 17] = [
    1, 5, 21600, 0, 42, 0, 0, 260, 7, 250, 12, 0, 10, 22000, 0, 0, 10,
];
const PAY: [u32; 24] = [
    2, 5, 21600, 0, 42, 0, 0, 260, 7, 250, 12, 0, 10, 22010, 0, 22000, 0, 42, 7, 21600, 0, 21601,
    0, 10,
];
const SETTLED: [u32; 17] = [
    2, 6, 22010, 0, 42, 0, 0, 270, 7, 240, 12, 0, 10, 22000, 0, 10, 0,
];
const EAT: [u32; 12] = [3, 12, 0, 7, 21600, 0, 1, 7, 21601, 0, 1500, 250];
const EATEN: [u32; 9] = [3, 12, 0, 7, 21601, 0, 0, 300, 250];

fn call(words: &[u32]) -> Call {
    Call::new(Rule::Trade, words).unwrap()
}

fn person() -> Resident {
    Resident::new(7, 21601, Traits::default()).with_hunger(Need {
        points: 1500,
        remainder: 250,
    })
}

#[test]
fn given_a_single_cash_sale_when_read_then_bind_both_accounts_to_the_event() {
    assert!(valid_reply(&call(&CASH), &PAID));
    let t = Trade::read(&PAID, None).unwrap();
    assert_eq!(t.buyer, Worker { id: 7, cash: 240 });
    assert_eq!((t.workshop.cash, t.workshop.food.portions), (270, 0));
    assert_eq!(
        (t.sale.event(), t.sale.price(), t.sale.owner()),
        (12, 10, 7)
    );
    assert_eq!((t.sale.paid_at(), t.sale.due()), (Some(21600), None));
    assert_eq!((t.sale.debt(), t.sale.consumed_at()), (0, None));
}

#[test]
fn given_a_denied_or_unrelated_order_when_presented_then_reject_a_balanced_sale() {
    for index in [17, 18, 19, 20, 21, 23, 24] {
        let mut bad = CASH;
        bad[index] ^= 1;
        assert!(!valid_reply(&call(&bad), &PAID));
    }
}

#[test]
fn given_a_changed_transfer_when_checked_then_reject_every_damaged_field() {
    let order = call(&CASH);
    for index in 0..PAID.len() {
        let mut bad = PAID;
        bad[index] ^= 1;
        assert!(!valid_reply(&order, &bad), "word {index}");
    }
    let mut wrong = PAID;
    wrong[7] = 269;
    wrong[9] = 241;
    wrong[15] = 9;
    assert!(!valid_reply(&order, &wrong));
}

#[test]
fn given_a_purchased_meal_when_consumed_then_change_only_hunger_and_keep_the_debt() {
    assert!(valid_reply(&call(&CREDIT), &OWED));
    assert!(!valid_reply(&call(&CREDIT), &PAID));
    let t = Trade::read(&OWED, None).unwrap();
    assert_eq!((t.sale.debt(), t.sale.paid_at()), (10, None));
    let p = person();
    let request = t.sale.meal(&p).unwrap();
    assert_eq!(request, call(&EAT));
    assert!(valid_reply(&request, &EATEN));
    let result = Meal::read(&EATEN, t.sale, &p).unwrap();
    let hunger = Need {
        points: 300,
        remainder: 250,
    };
    assert_eq!(result.resident, p.with_hunger(hunger));
    assert_eq!(result.sale.consumed_at(), Some(21601));
    assert_eq!(result.sale.debt(), 10);
    assert_eq!(result.sale.meal(&result.resident).unwrap().fields[8], 0);
}

#[test]
fn given_an_eaten_meal_when_repaid_late_then_preserve_consumption_and_deadline() {
    let t = Trade::read(&OWED, None).unwrap();
    let meal = Meal::read(&EATEN, t.sale, &person()).unwrap();
    let debt = Trade {
        sale: meal.sale,
        ..t
    };
    let request = debt.payment(22010).unwrap();
    assert_eq!(request, call(&PAY));
    assert!(valid_reply(&request, &SETTLED));
    let paid = Trade::read(&SETTLED, Some(debt.sale)).unwrap();
    assert_eq!(paid.sale.paid_at(), Some(22010));
    assert_eq!(paid.sale.due(), Some(22000));
    assert_eq!(
        (paid.sale.consumed_at(), paid.sale.debt()),
        (Some(21601), 0)
    );
    assert_eq!((paid.sale.place(), paid.sale.bought_at()), (42, 21600));
    assert_eq!((paid.buyer.cash, paid.workshop.cash), (240, 270));
    assert_eq!(paid.payment(22011).unwrap().fields.last(), Some(&0));
}

#[test]
fn given_a_bad_receipt_when_eating_then_refuse_a_reused_or_forged_portion() {
    let sale = Trade::read(&OWED, None).unwrap().sale;
    for index in [0, 1, 2, 3, 4, 5, 6, 7, 8] {
        let mut bad = EATEN;
        bad[index] = u32::MAX;
        assert!(!valid_reply(&call(&EAT), &bad));
    }
    assert!(!valid_reply(&call(&EAT[..11]), &EATEN));
    assert_eq!(Meal::read(&EATEN[..8], sale, &person()), Err(Error::Reply));
}

#[test]
fn given_incomplete_records_when_checked_then_refuse_partial_publication() {
    assert!(!valid_reply(&call(&CASH[..24]), &PAID));
    assert!(!valid_reply(&call(&[]), &PAID));
    assert!(!valid_reply(&call(&PAY), &SETTLED[..16]));
    assert_eq!(Trade::read(&PAID[..16], None), Err(Error::Reply));
    assert_eq!(Trade::read(&SETTLED, None), Err(Error::Reply));
    assert_eq!(
        TradeError::from(Error::Shape),
        TradeError::Transport(Error::Shape)
    );
}

#[test]
fn given_the_zero_place_when_identifying_a_slot_then_keep_clock_exclusivity() {
    assert_eq!(sale_slot(0), (3, 1));
    assert_eq!(sale_slot(1), (2, 1));
    assert_eq!(sale_slot(u32::MAX), (2, u32::MAX));
}

#[test]
fn given_one_refusal_when_reading_then_propagate_it_without_values() {
    let row = Decision {
        rule: Rule::Trade,
        refusal: Some(Refusal::Missing),
        values: vec![],
    };
    assert_eq!(
        result(vec![row]),
        Err(TradeError::Refused(Refusal::Missing))
    );
    assert_eq!(result(vec![]), Err(TradeError::Transport(Error::Reply)));
    let paid = Decision {
        rule: Rule::Trade,
        refusal: None,
        values: PAID.to_vec(),
    };
    assert_eq!(result(vec![paid]).unwrap(), PAID);
}

#[test]
fn given_a_credit_deadline_when_replayed_as_zero_then_reject_the_false_cash_label() {
    let mut request = CREDIT;
    let mut reply = OWED;
    request[15] = 0;
    reply[13] = 0;
    assert!(!valid_reply(&call(&request), &reply));
}

#[test]
fn given_fractional_hunger_when_receiving_a_meal_then_preserve_the_remainder_until_saturation() {
    let mut forged = EATEN;
    forged[8] = 249;
    assert!(!valid_reply(&call(&EAT), &forged));
    let mut stale = EATEN;
    stale[7] = 1500;
    assert!(!valid_reply(&call(&EAT), &stale));
}

const REVIEW: [u32; 22] = [
    4, 12, 0, 7, 42, 21600, 0, 22000, 0, 0, 0, 21600, 0, 7, 42, 1, 8, 42, 22001, 0, 0, 1,
];
const BROKEN: [u32; 9] = [4, 12, 0, 8, 7, 3, (-3000i32) as u32, 12, 1];

#[test]
fn given_a_witness_when_reading_a_broken_promise_then_bind_the_private_result() {
    assert!(valid_reply(&call(&REVIEW), &BROKEN));
    let mut wrong = BROKEN;
    wrong[3] = 7;
    assert!(!valid_reply(&call(&REVIEW), &wrong));
}

#[test]
fn given_a_fragment_when_sent_the_payment_status_then_reject_the_disclosure() {
    let mut fragment = REVIEW;
    fragment[15] = 2;
    assert!(!valid_reply(&call(&fragment), &BROKEN));
}

#[test]
fn given_a_public_question_when_reviewing_the_sale_then_send_the_actual_hearing() {
    let turn = crate::encounter::tests::market_fixture();
    let reader = crate::planning::tests::reader_fixture();
    let sale = Trade::read(&OWED, None).unwrap().sale;
    let request = sale.review(&turn, &reader).unwrap();
    assert_eq!(&request.fields[2..], &REVIEW);
    let other = Sale {
        bought_at: 21400,
        ..sale
    };
    assert!(matches!(other.review(&turn, &reader), Err(Error::Shape)));
}

#[test]
fn given_a_negative_answer_when_decoding_then_preserve_the_source_and_reader() {
    let review = CreditReview::read(&BROKEN, 42, 22001).unwrap();
    let copy = review.memory.unwrap();
    assert_eq!(review.trust, -3000);
    assert_eq!(review.promise, Promise::Broken);
    assert_eq!(review.answer, crate::scene::Act::Refuse);
    assert_eq!((copy.id, copy.recipient, copy.source), (12, 8, Some(7)));
    assert_eq!((copy.subject, copy.at), (42, 22001));
    assert_eq!(copy.signal, crate::resident::Signal::Threat);
}

#[test]
fn given_a_reader_elsewhere_when_returning_no_evidence_then_keep_the_baseline() {
    let mut away = REVIEW;
    away[17] = 77;
    let withheld = [4, 12, 0, 8, 7, 0, 0, 11, 0];
    assert!(valid_reply(&call(&away), &withheld));
    assert!(!valid_reply(&call(&away), &BROKEN));
    let review = CreditReview::read(&withheld, 77, 22001).unwrap();
    assert_eq!(review.promise, Promise::Unknown);
    assert_eq!(review.memory, None);
}

#[test]
fn given_a_malformed_credit_reply_when_checked_then_reject_partial_or_foreign_fields() {
    let request = call(&REVIEW);
    assert!(!valid_reply(&request, &BROKEN[..8]));
    assert!(!valid_reply(&call(&REVIEW[..21]), &BROKEN));
    for i in [0, 1, 2, 3, 4, 5, 6, 7, 8] {
        let mut bad = BROKEN;
        bad[i] = 50000;
        assert!(!valid_reply(&request, &bad));
    }
}

#[test]
fn given_a_payment_confirmed_later_when_reading_an_earlier_cut_then_refuse_the_reply() {
    let mut future = REVIEW;
    future[9] = 22002;
    future[11] = 22002;
    assert!(!valid_reply(&call(&future), &BROKEN));
}

#[test]
fn given_no_payment_when_the_response_claims_settlement_then_reject_the_receipt() {
    let mut late = BROKEN;
    late[5] = 4;
    assert!(!valid_reply(&call(&REVIEW), &late));
}

#[test]
fn given_payment_at_the_deadline_when_reported_late_then_reject_the_timestamp() {
    let mut paid = REVIEW;
    paid[9] = 22000;
    paid[11] = 22000;
    let mut late = BROKEN;
    late[5] = 4;
    assert!(!valid_reply(&call(&paid), &late));
    assert!(valid_reply(
        &call(&paid),
        &[4, 12, 0, 8, 7, 2, 1000, 11, 10]
    ));
}

#[test]
fn given_an_absent_reader_when_only_the_answer_changes_then_reject_the_leak() {
    let mut absent = REVIEW;
    absent[15] = 0;
    assert!(!valid_reply(&call(&absent), &[4, 12, 0, 8, 7, 0, 0, 12, 0]));
}
