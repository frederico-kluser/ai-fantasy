//! PSI-01 and PSI-02. The truth of an archived occurrence and its
//! technical id are never evidence available to a resident.
mod memory;
mod review;
mod timeline;
#[cfg(feature = "mind")]
use crate::rules::Rule;
use crate::rules::{Call, Check, Fault, List, NONE, require};
#[cfg(feature = "journey")]
pub(crate) use timeline::Journal;
const MAX: usize = 50;
fn indices(bits: u64) -> impl Iterator<Item = u32> {
    let mut left = bits;
    core::iter::from_fn(move || {
        if left == 0 {
            return None;
        }
        let i = left.trailing_zeros();
        left &= left - 1;
        Some(i)
    })
}
#[cfg(feature = "mind")]
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Episodes => memory::run(c),
        Rule::Claims => timeline::run(c),
        Rule::Evidence => review::run(c),
        _ => Err(Fault::Unknown),
    }
}
