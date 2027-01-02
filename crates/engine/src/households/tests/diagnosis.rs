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
