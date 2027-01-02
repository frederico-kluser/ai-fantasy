//! Offline controls on measurements. No synthetic village or dispatch.
#[path = "../examples/check_calibration/indicators.rs"]
mod indicators;

use indicators::{Flows, Participation, Totals, requested};

fn floor() -> Totals {
    Totals {
        flows: Flows {
            people: 3000,
            hungry: 2500,
            shifts: 90,
            wages: 86400,
            produced: 1440,
            meals: 950,
            sales: 250,
            repairs: 10,
            rework: 1,
            heard: 1,
            ..Flows::default()
        },
        client_homes: 2,
        balances: 30,
    }
}

#[test]
fn given_no_extra_argument_when_qualifying_then_preserve_the_reference() {
    assert_eq!(requested(std::iter::empty()), Some(false));
    assert_eq!(requested(["--indicators".into()].into_iter()), Some(true));
    assert_eq!(requested(["--periods".into()].into_iter()), None);
    assert_eq!(
        requested(["--indicators".into(), "--indicators".into()].into_iter()),
        None
    );
}

#[test]
fn given_distinct_food_ranges_when_validating_then_enforce_each_bound() {
    let mut sample = floor();
    assert!(sample.accepts(false));
    sample.flows.meals = 900;
    assert!(sample.accepts(true));
    assert!(!sample.accepts(false));
    sample.flows.meals = 1501;
    assert!(sample.accepts(false));
    assert!(!sample.accepts(true));
    sample.flows.meals = 1541;
    assert!(!sample.accepts(false));
}

#[test]
fn given_a_missing_balance_or_listener_when_other_counts_pass_then_refuse() {
    let mut sample = floor();
    sample.balances -= 1;
    assert!(!sample.accepts(false));
    sample.balances += 1;
    sample.flows.heard = 0;
    assert!(!sample.accepts(false));
    sample.flows.heard = 1;
    sample.client_homes = 1;
    assert!(!sample.accepts(false));
}

#[test]
fn given_shared_roles_when_summing_income_then_count_each_person_once() {
    let mut p = Participation::default();
    p.wage(31, 5, 960);
    p.wage(31, 5, 960);
    p.wage(32, 5, 960);
    p.purchase(32, 5);
    p.purchase(32, 5);
    p.repair(32, 5, 31, 7);
    p.repair(36, 6, 31, 7);
    assert_eq!(p.distribution(), [2, 1, 1, 1, 2, 2, 1, 2, 1934]);
}

#[test]
fn given_a_flow_report_when_two_days_accumulate_then_keep_counts_in_csv_order() {
    let mut sample = Totals::default();
    sample.add(floor().flows);
    sample.add(floor().flows);
    assert_eq!(sample.balances, 2);
    assert_eq!(
        sample.flows.columns(),
        [
            6000, 5000, 180, 172800, 2880, 1900, 0, 500, 0, 0, 20, 0, 0, 0, 2, 2, 0
        ]
    );
}

#[test]
fn given_missing_work_or_pay_when_weighing_food_then_refuse_either() {
    let mut sample = floor();
    sample.flows.shifts = 89;
    assert!(!sample.accepts(false));
    sample.flows.shifts = 90;
    sample.flows.wages = 86399;
    assert!(!sample.accepts(false));
    sample.flows.wages = 86400;
    sample.flows.produced = 1439;
    assert!(!sample.accepts(false));
}

#[test]
fn given_paid_activity_when_hungry_counts_use_a_short_census_then_refuse() {
    let mut sample = floor();
    sample.flows.people = 2999;
    assert!(!sample.accepts(false));
    sample.flows.people = 3000;
    sample.flows.hungry = 2499;
    assert!(!sample.accepts(false));
    sample.flows.hungry = 3001;
    assert!(!sample.accepts(false));
}

#[test]
fn given_food_when_trade_or_paid_rework_is_missing_then_refuse() {
    let mut sample = floor();
    sample.flows.sales = 249;
    assert!(!sample.accepts(false));
    sample.flows.sales = 250;
    sample.flows.repairs = 9;
    assert!(!sample.accepts(false));
    sample.flows.repairs = 10;
    sample.flows.rework = 0;
    assert!(!sample.accepts(false));
}
