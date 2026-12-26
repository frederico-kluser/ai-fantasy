//! PSI-05 and PSI-06. Only the resident's own projections can enter
//! an assessment. Material objectives can finish before the next review.
mod benefits;
mod choice;
mod material;
mod values;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
fn bits(set: u64) -> impl Iterator<Item = u32> {
    let mut m = set;
    core::iter::from_fn(move || {
        if m == 0 {
            return None;
        }
        let first = m.trailing_zeros();
        m &= m - 1;
        Some(first)
    })
}
fn mask(n: u32) -> Check<u64> {
    require(n <= 63, Fault::Capacity)?;
    Ok((1u64 << n) - 1)
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Values => values::run(c),
        Rule::Benefits => benefits::run(c),
        Rule::Material => material::run(c),
        _ => Err(Fault::Unknown),
    }
}
