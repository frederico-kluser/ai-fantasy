use super::*;

fn forecast(cash: u32, affordable: u32) -> Forecast {
    Forecast {
        values: settings(cash),
        by_time: 180,
        by_material: 4096,
        by_cash: affordable,
        potential: 180,
        payroll: 10800,
    }
}

fn pair() -> [Forecast; 2] {
    [forecast(43_200, 720), forecast(1_000_000, 16666)]
}

#[test]
fn given_too_little_payroll_when_screening_then_retain_the_failed_attempt_and_its_limit() {
    let s = Screening::read(Goal::Production, pair()).unwrap();
    assert_eq!(s.attempts()[0].refusal, Some(Limit::Payroll));
    assert_eq!(s.attempts()[0].forecast.by_cash, 720);
    assert_eq!(s.attempts()[1].refusal, None);
    assert_eq!(s.approved().unwrap().values(), pair()[1].values);
}

#[test]
fn given_fifteen_thousand_meals_when_exhausted_then_neither_trial_creates_a_world() {
    let s = Screening::read(Goal::FullMeals, pair()).unwrap();
    assert_eq!(s.attempts().map(|a| a.refusal), [Some(Limit::Stock); 2]);
    assert!(s.approved().is_none());
    assert_eq!(s.attempts().map(|a| a.forecast), pair());
}

#[test]
fn given_a_swapped_order_when_reading_then_reject_the_entire_screening() {
    let [poor, rich] = pair();
    assert_eq!(Screening::read(Goal::Production, [rich, poor]), Err(BAD));
}

#[test]
fn given_another_wage_when_checking_the_budget_then_reject_the_change() {
    let mut data = pair();
    data[1].values.wage_per_second = 2;
    assert_eq!(Screening::read(Goal::Production, data), Err(BAD));
}

#[test]
fn given_a_shortage_when_forming_then_only_the_stock_and_seed_can_change() {
    let approval = Screening::read(Goal::Production, pair())
        .unwrap()
        .approved()
        .unwrap();
    let first = approval.design(98639, false);
    let next = approval.design(98641, true);
    let crisis = Values {
        portions: 60,
        ..approval.values()
    };
    assert_eq!(first.settings, Settings::Explicit(approval.values()));
    assert_eq!(next.settings, Settings::Explicit(crisis));
    assert_eq!((first.workshop, next.workshop), (80, 80));
    assert_eq!((first.seed, next.seed), (98639, 98641));
}

#[test]
fn given_a_changed_material_ceiling_when_screening_then_refuse_a_new_stock() {
    let mut data = pair();
    data[1].by_material = 1470;
    assert_eq!(Screening::read(Goal::Production, data), Err(BAD));
}

#[test]
fn given_a_forged_cash_ceiling_when_a_candidate_seems_affordable_then_reject_it() {
    let mut data = pair();
    data[0].by_cash = 1440;
    assert_eq!(Screening::read(Goal::Production, data), Err(BAD));
}

#[test]
fn given_an_unchanged_calendar_when_a_cycle_disappears_then_refuse_both_trials() {
    let mut data = pair();
    data[1].by_time = 179;
    assert_eq!(Screening::read(Goal::Production, data), Err(BAD));
}

#[test]
fn given_both_queues_when_checking_a_quota_then_allow_only_enough_material_for_all() {
    let mut f = pair()[1];
    f.by_material = 1470;
    assert_eq!(Goal::Production.check(f), Some(Limit::Stock));
    f.by_material = 1471;
    assert_eq!(Goal::Production.check(f), None);
}

#[test]
fn given_a_cash_receipt_near_the_word_limit_when_screening_then_refuse_without_overflow() {
    let mut data = pair();
    data[1].by_cash = u32::MAX;
    assert_eq!(Screening::read(Goal::Production, data), Err(BAD));
}

#[test]
fn given_an_incompatible_request_when_reading_the_report_then_keep_the_original_goal() {
    let result = Screening::read(Goal::FullMeals, pair()).unwrap();
    assert_eq!(result.goal(), Goal::FullMeals);
    assert_eq!(result.attempts()[1].forecast.values.cash, 1_000_000);
}
