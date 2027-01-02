//! One externally observed month and a separate test of causality. Only the
//! device chooses jobs, transactions, sources, listeners and appointments.
use hermeneutic_core::{
    LocalGpu,
    households::{Day, Market, Response, Terms},
    repair::month::Month,
};
use std::fmt::Write;

#[path = "../check_calibration/audit.rs"]
pub mod audit;
#[path = "../check_calibration/evidence.rs"]
mod evidence;
#[path = "../check_calibration/indicators.rs"]
pub mod indicators;

#[path = "autonomy/activity.rs"]
pub(crate) mod activity;
#[path = "autonomy/choice.rs"]
pub(crate) mod choice;
#[path = "autonomy/news.rs"]
pub(crate) mod news;
const TERMS: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: true,
};
const CRISIS: u64 = 98641;
const CONFIRMATION: u64 = 98713;

fn prefix(short: &Month, long: &Month) {
    let n = short.days().len();
    assert!(n > 0 && n <= long.days().len());
    assert!(short.days() == &long.days()[..n]);
    assert!(short.accounts() == &long.accounts()[..n]);
    assert_eq!(short.terms(), long.terms());
    let a = short.guild();
    let b = long.guild();
    assert!(a.market() == long.closed(n - 1).unwrap());
    assert!(a.inspections() == &b.inspections()[..n]);
    assert!(a.history() == &b.history()[..n]);
    assert!(a.conversations() == &b.conversations()[..n]);
    for i in 0..n {
        assert!(short.food(i) == long.food(i));
        assert!(short.closed(i) == long.closed(i));
    }
}

fn calendar(start: &Market, opening: &Month, end: &Month) {
    assert_eq!(start.schedule().clock().seed, CONFIRMATION);
    assert_eq!(start.schedule().clock().now, 0);
    assert_eq!(opening.days().len(), 1);
    assert_eq!(end.days().len(), 30);
    assert_eq!(end.accounts().len(), 30);
    let guild = end.guild();
    assert_eq!(guild.history().len(), 30);
    assert_eq!(guild.inspections().len(), 30);
    assert_eq!(guild.conversations().len(), 30);
    assert_eq!(guild.market().schedule().clock().now, 2_592_000);
    prefix(opening, end);
}

pub(super) fn prove(
    gpu: &LocalGpu,
    width: u32,
    start: &Market,
    opening: &Month,
    end: &Month,
) -> String {
    calendar(start, opening, end);
    let mut output = String::new();
    activity::audit_month(width, start, end, &mut output);
    news::contrast(gpu, width, opening, end, &mut output);
    output
}

fn row<const N: usize>(out: &mut String, name: &str, keys: &str, values: [u64; N]) {
    assert_eq!(keys.split_ascii_whitespace().count(), N);
    out.push_str(name);
    for (key, value) in keys.split_ascii_whitespace().zip(values) {
        write!(out, " {key}={value}").unwrap();
    }
    out.push('\n');
}
