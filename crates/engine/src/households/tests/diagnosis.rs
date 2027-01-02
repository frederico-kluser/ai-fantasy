use super::*;

fn sample() -> (Investigation, Day) {
    let mut trace = Investigation::new(fixture().0);
    let (next, day) = pending().read(Response::Arrived, 11, &closing()).unwrap();
    trace.retain(next, day.clone()).unwrap();
    (trace, day)
}

#[test]
fn given_a_real_payment_when_a_copy_changes_then_find_the_parties_and_original_values() {
    let (trace, mut day) = sample();
    assert_eq!(trace.first(std::slice::from_ref(&day)), None);
    day.receipts[1].payment += 1;
    let error = trace.first(&[day]).unwrap();
    assert_eq!((error.index, error.start), (0, Some(0)));
    assert_eq!(
        error.issue,
        Issue::Payment {
            buyer: 1,
            seller: 0,
            cash_before: 5,
            cash_after: 0,
            expected: 5,
            observed: 6,
        }
    );
    assert_eq!(trace.days()[0].receipts[1].payment, 5);
}

#[test]
fn given_untrusted_rows_when_the_id_changes_then_do_not_attribute_the_payment() {
    let (trace, mut day) = sample();
    day.receipts[1].payment = 0;
    day.receipts[1].book.actor = 2;
    assert_eq!(trace.first(&[day]).unwrap().issue, Issue::Record);
}

#[test]
fn given_a_new_header_when_a_later_row_differs_then_report_the_interval_first() {
    let (trace, mut day) = sample();
    day.start += DAY;
    day.receipts[1].payment = 1;
    assert_eq!(trace.first(&[day]).unwrap().issue, Issue::Interval);
}

#[test]
fn given_a_missing_or_extra_day_when_compared_then_report_the_first_boundary() {
    let (trace, day) = sample();
    assert_eq!(trace.first(&[]).unwrap().issue, Issue::Missing);
    let extra = trace.first(&[day.clone(), day]).unwrap();
    assert_eq!(
        extra,
        Divergence {
            index: 1,
            start: None,
            issue: Issue::Extra
        }
    );
}

#[test]
fn given_a_forged_origin_when_appending_then_keep_the_previous_checkpoint() {
    let (mut trace, day) = sample();
    let previous = trace.closed().clone();
    assert!(trace.retain(previous.clone(), day).is_err());
    assert!(trace.closed() == &previous);
    assert_eq!(trace.days().len(), 1);
}

#[test]
fn given_an_integral_trace_when_a_cut_is_swapped_then_deny_its_witness() {
    let (trace, _) = sample();
    let mut bytes = trace.witness(1).unwrap();
    assert!(trace.confirm(1, &bytes).is_ok());
    assert!(trace.confirm(2, &bytes).is_err());
    assert!(trace.confirm(1, &bytes[1..]).is_err());
    assert!(trace.witness(0).is_err());
    bytes[24] ^= 1;
    assert!(trace.confirm(1, &bytes).is_err());
}

#[test]
fn given_a_trace_before_the_first_close_when_checking_then_refuse_an_unrelated_cut() {
    let (trace, _) = sample();
    let empty = Investigation::new(fixture().0);
    assert_eq!(empty.first(&[]), None);
    assert!(empty.confirm(1, &trace.witness(1).unwrap()).is_err());
    assert!(trace.confirm(1, &empty.witness(1).unwrap()).is_err());
}

#[test]
fn given_a_nonbuyer_when_the_copy_adds_a_payment_then_avoid_inventing_a_seller() {
    let (trace, mut day) = sample();
    day.receipts[0].payment = 1;
    assert_eq!(trace.first(&[day]).unwrap().issue, Issue::Record);
}

#[test]
fn given_a_short_table_when_auditing_then_report_malformed_receipts() {
    let (trace, mut day) = sample();
    day.receipts.pop();
    assert_eq!(trace.first(&[day]).unwrap().issue, Issue::Record);
}

#[test]
fn given_a_capped_need_without_carry_when_checking_ranges_then_accept_it() {
    let (_, mut day) = sample();
    day.receipts[0].hunger = Need {
        points: 10_000,
        remainder: 0,
    };
    assert_eq!(day.audit(), Ok(()));
}

#[test]
fn given_a_copied_day_when_a_tool_is_introduced_without_origin_then_reject_it() {
    mutate(|d| d.receipts[1].book.wear = Some(Need::default()));
}

#[test]
fn given_a_copied_day_when_the_elapsed_fraction_reaches_an_hour_then_refuse_it() {
    mutate(|d| d.receipts[1].quote.resident.calendar.hunger.remainder = 3600);
}

#[test]
fn given_a_copied_day_when_the_opening_tool_is_out_of_range_then_refuse_it() {
    mutate(|d| d.receipts[0].quote.opening.wear.as_mut().unwrap().points = 10_001);
}

#[test]
fn given_one_paid_repair_when_confirming_then_bind_both_cuts_and_keep_the_full_next_opening() {
    let (food, day) = bulletin_fixture();
    let paid = food.with_service(intervention(&food)).unwrap();
    let mut trace = Investigation::new(fixture().0);
    trace
        .retain_workshop(food.clone(), &paid, day.clone(), &[])
        .unwrap();
    assert_eq!(trace.food(0), Some(&food));
    assert_eq!(trace.closed(), &paid);
    assert_eq!(trace.first(std::slice::from_ref(&day)), None);
    let mut other = Investigation::new(fixture().0);
    other.retain(food, day).unwrap();
    assert!(trace.confirm(5, &other.witness(5).unwrap()).is_err());
    assert!(trace.confirm(5, &trace.witness(5).unwrap()).is_ok());
}

#[test]
fn given_an_incomplete_service_when_confirming_then_do_not_append_any_interval() {
    let (food, day) = bulletin_fixture();
    let mut paid = food.with_service(intervention(&food)).unwrap();
    paid.services.clear();
    let mut trace = Investigation::new(fixture().0);
    assert!(trace.retain_workshop(food, &paid, day, &[]).is_err());
    assert_eq!(trace.closed(), &fixture().0);
    assert!(trace.days().is_empty());
}

#[test]
fn given_the_same_total_cash_when_two_opening_balances_are_swapped_then_reject() {
    let (mut initial, _) = fixture();
    let (food, day) = bulletin_fixture();
    initial
        .schedule
        .service_accounts(
            day.before,
            Worker { id: 1, cash: 4 },
            Worker { id: 0, cash: 1 },
        )
        .unwrap();
    let mut trace = Investigation::new(initial);
    assert!(
        trace
            .retain_workshop(food.clone(), &food, day, &[])
            .is_err()
    );
    assert!(trace.days().is_empty());
}

#[test]
fn given_the_same_total_cash_when_a_hidden_transfer_changes_the_food_cut_then_reject() {
    let (mut food, day) = bulletin_fixture();
    food.schedule
        .service_accounts(
            day.after,
            Worker { id: 0, cash: 599 },
            Worker { id: 1, cash: 6 },
        )
        .unwrap();
    let mut trace = Investigation::new(fixture().0);
    assert!(
        trace
            .retain_workshop(food.clone(), &food, day, &[])
            .is_err()
    );
    assert!(trace.days().is_empty());
}

#[test]
fn given_two_individual_practices_when_importing_then_keep_both_station_cuts_in_order() {
    let (mut initial, _) = fixture();
    let (mut food, mut day) = bulletin_fixture();
    let tool = Some(Need::default());
    initial.books[1].wear = tool;
    food.books[1].wear = tool;
    day.receipts[1].book.wear = tool;
    day.receipts[1].quote.opening.wear = tool;
    let mut trace = Investigation::new(initial);
    let first = Workshop {
        revision: 3,
        inputs: 4,
        closed_at: 22521,
        ..day.after
    };
    let second = Workshop {
        revision: 4,
        inputs: 3,
        closed_at: 22541,
        ..day.after
    };
    let mut post = food.clone();
    post.exercise(0, 22501, first).unwrap();
    post.exercise(1, 22521, second).unwrap();
    let exercises = [(0, 22501, first), (1, 22521, second)];
    assert!(
        trace
            .retain_workshop(food.clone(), &post, day.clone(), &exercises[..1])
            .is_err()
    );
    let duplicate = [(0, 22501, first), (0, 22521, second)];
    assert!(
        trace
            .retain_workshop(food.clone(), &post, day.clone(), &duplicate)
            .is_err()
    );
    trace
        .retain_workshop(food.clone(), &post, day, &exercises)
        .unwrap();
    assert_eq!(trace.food(0), Some(&food));
    assert_eq!(trace.closed(), &post);
    assert_eq!(trace.closed().schedule().station().inputs, 3);
}

#[test]
fn given_a_day_without_commercial_use_when_indexing_then_keep_two_distinct_positions() {
    let (food, day) = bulletin_fixture();
    let mut trace = Investigation::new(fixture().0);
    trace
        .retain_workshop(food.clone(), &food, day, &[])
        .unwrap();
    let bytes = trace.witness(8).unwrap();
    let parts = crate::world::wire::sections(8, &bytes).unwrap();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[1], parts[2]);
    assert_eq!(trace.closed(), &food);
    assert_eq!(trace.food(0), Some(&food));
}
