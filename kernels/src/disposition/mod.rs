//! PSI-03 and PSI-04. A momentary appraisal and a persistent
//! disposition have distinct clocks.
mod affect;
mod formation;
mod reflect;
mod reviews;
mod topic;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
const DAY: u32 = 86400;
fn justice(c: &mut Call) -> Check {
    let mut value = c.range(0, 10000)?;
    let rem = c.range(0, DAY - 1)?;
    let t = c.next()?;
    let partial = rem + t % DAY;
    let mut days = t / DAY + partial / DAY;
    while days != 0 && value >= 10 {
        value -= value / 10;
        days -= 1
    }
    c.emit([value, partial % DAY])
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Emotions => affect::run(c),
        Rule::Justice => justice(c),
        Rule::Formation => formation::run(c),
        Rule::Reflect => reflect::run(c),
        _ => Err(Fault::Unknown),
    }
}
