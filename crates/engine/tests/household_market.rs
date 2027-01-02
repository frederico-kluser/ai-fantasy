//! Public boundary of the private coordinator, without executing a simulation.
use hermeneutic_core::{
    LocalGpu,
    households::{Day, Error, Market, Pending, Response, Terms},
    shifts::{Offer, Schedule},
    society::Program,
};

#[test]
fn given_a_day_when_reserving_then_no_order_names_a_trader_or_a_price() {
    let _: fn(&Market, &LocalGpu, Terms, u32) -> Result<Pending, Error> = Market::reserve;
    type Close = fn(Pending, &LocalGpu, Response, u32) -> Result<(Market, Day), Error>;
    let _: Close = Pending::close;
    assert_eq!(Program::Households as u32, 23);
}

#[test]
fn given_a_longer_shift_when_settling_then_keep_the_single_cycle_entry() {
    let _: fn(
        &Schedule,
        &LocalGpu,
        Offer,
        u32,
        u32,
    ) -> Result<Schedule, hermeneutic_core::shifts::Error> = Schedule::run_cycles;
    let _: fn(
        &Schedule,
        &LocalGpu,
        Offer,
        u32,
    ) -> Result<Schedule, hermeneutic_core::shifts::Error> = Schedule::step;
}

#[path = "../examples/check_households/periods.rs"]
mod periods;

#[test]
fn given_an_optional_report_when_parsing_then_only_the_explicit_switch_changes_stdout() {
    use std::ffi::OsString;
    assert_eq!(periods::requested(Vec::<OsString>::new()), Some(false));
    assert_eq!(periods::requested(["--periods".into()]), Some(true));
    assert_eq!(periods::requested(["--other".into()]), None);
    assert_eq!(
        periods::requested(["--periods".into(), "extra".into()]),
        None
    );
}

#[test]
fn given_a_home_without_bids_when_exporting_then_distinguish_absence_from_zero() {
    use periods::Period;
    let p = Period {
        home: 3,
        start: 86400,
        people: 2,
        bids: 0,
        low: None,
        high: None,
        refused: 1,
        meals: 2,
        stock: 1,
        delinquent: 2,
        foodless: 1,
        deficit: 1,
        produced: 16,
        wages: 960,
        coin: 510,
        debt: 4,
        paid: 2,
        lost: 1,
        purchases: 1,
    };
    assert_eq!(periods::HEADER.split(',').count(), 21);
    assert_eq!(
        p.row(128, false),
        "128,fixo,2,3,2,0,,,1,2,1,2,1,1,16,960,510,4,2,1,1"
    );
    let bid = Period {
        low: Some(0),
        high: Some(5),
        bids: 2,
        ..p
    };
    assert!(bid.row(64, true).starts_with("64,aprendido,2,3,2,2,0,5,"));
}
