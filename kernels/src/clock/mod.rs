//! Specialize the existing History ABI for bounded clock and counter batches.
use crate::rules::{Call, Check, Fault, Rule};

#[path = "../history/random.rs"]
mod random;
#[path = "../history/timeline.rs"]
mod timeline;

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Counter => random::block(c),
        Rule::Timeline => timeline::advance(c),
        _ => Err(Fault::Unknown),
    }
}
