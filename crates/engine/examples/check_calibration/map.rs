//! Calibration and formation share VIV-04's actual map, founders and calendars.
use hermeneutic_core::{
    LocalGpu,
    households::Market,
    parameters::calibration::{Approved, Goal, Limit, Screening},
    world_map::Readiness,
};

#[path = "../check_households/map.rs"]
pub mod reference;

/// Screen both author requests before opening any market.
pub fn calibrate(gpu: &LocalGpu, width: u32) -> Approved {
    let (houses, founders) = reference::layout();
    let village = reference::village(&houses, &founders, false);
    let fit = Screening::run(gpu, &village, Goal::Production, width).unwrap();
    let conflict = Screening::run(gpu, &village, Goal::FullMeals, width).unwrap();
    let jobs = fit.attempts();
    assert_eq!(fit.goal(), Goal::Production);
    assert_eq!(conflict.goal(), Goal::FullMeals);
    assert_eq!(jobs.map(|a| a.forecast.by_cash), [720, 16666]);
    assert_eq!(jobs.map(|a| a.refusal), [Some(Limit::Payroll), None]);
    assert_eq!(jobs.map(|a| a.forecast.by_material), [4096; 2]);
    assert_eq!(
        jobs.map(|a| a.forecast),
        conflict.attempts().map(|a| a.forecast)
    );
    assert_eq!(
        conflict.attempts().map(|a| a.refusal),
        [Some(Limit::Stock); 2]
    );
    assert!(conflict.approved().is_none());
    let frozen = fit.approved().unwrap();
    assert_eq!(frozen.values(), jobs[1].forecast.values);
    frozen
}

/// Verify the initial allocation before the first employment opportunity.
pub fn calibrated(
    gpu: &LocalGpu,
    width: u32,
    approval: Approved,
    seed: u64,
    crisis: bool,
) -> Market {
    let (houses, founders) = reference::layout();
    let village = reference::village(&houses, &founders, crisis);
    let base = approval.form(gpu, &village, seed, width).unwrap();
    let (status, stock) = if crisis {
        (Readiness::Crisis, 60)
    } else {
        (Readiness::Ready, 100)
    };
    let mut expected = approval.values();
    expected.portions = stock;
    assert_eq!(base.forecast.values, expected);
    assert_eq!(base.seed, seed);
    assert_eq!(base.settlement.readiness, status);
    assert_eq!(base.settlement.distributed, stock);
    assert_eq!(base.settlement.remaining, 0);
    assert_eq!(base.settlement.shortage, 100 - stock);
    assert!(base.settlement.initial.people == founders);
    let market = reference::open_books(gpu, width, &village, &base);
    assert_eq!(market.books().iter().map(|b| b.food).sum::<u32>(), stock);
    assert_eq!(market.schedule().station().cash, expected.cash);
    market
}
