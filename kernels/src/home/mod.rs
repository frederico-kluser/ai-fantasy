//! LAR-01, LAR-02 and LAR-05. Presence does not imply ownership,
//! residency or knowledge of an opportunity.
mod foundation;
mod housing;
mod visits;

use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};

fn mask(n: u32) -> u32 {
    if n >= 32 { NONE } else { (1 << n) - 1 }
}
fn ids(mut members: u32) -> impl Iterator<Item = u32> {
    core::iter::from_fn(move || {
        if members == 0 {
            return None;
        }
        let first = members.trailing_zeros();
        members &= members - 1;
        Some(first)
    })
}

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Foundation => foundation::query(c),
        Rule::Housing => housing::run(c),
        Rule::Visits => visits::run(c),
        Rule::Gather => visits::project(c),
        _ => Err(Fault::Unknown),
    }
}
