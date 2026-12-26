//! ECO-05. Reconcile wages and market evidence, then commit housing
//! before servicing debts in obligation order.
mod dues;
mod income;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
fn find(t: List, id: u32) -> Option<u32> {
    (0..t.n).find(|&i| t.at(i, 0) == id)
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Income => income::run(c),
        Rule::Dues => dues::run(c),
        _ => Err(Fault::Unknown),
    }
}
