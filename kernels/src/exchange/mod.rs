//! DIL-01. Bind the decision to its independent scene and archive proofs.
//! Public views can only be derived from a receipt at or before the cut.
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
mod content;
mod issue;
mod proof;
#[path = "../ray.rs"]
mod ray;
mod read;
use content::{Content, Intent, Label};
use proof::{Decision, Scene, Source};
fn fixed<const N: usize>(c: &mut Call) -> Check<[u32; N]> {
    let mut words = [0; N];
    for value in &mut words {
        *value = c.next()?
    }
    Ok(words)
}
fn same(a: List, b: List) -> bool {
    a.n == b.n && (0..a.n).all(|i| a.at(i, 0) == b.at(i, 0))
}
fn write(c: &mut Call, t: List) -> Check {
    c.put(t.n)?;
    for i in 0..t.n {
        c.put(t.at(i, 0))?
    }
    Ok(())
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Exchange => issue::emit(c),
        Rule::Interpret => read::view(c),
        Rule::Disburse => read::loan(c),
        _ => Err(Fault::Unknown),
    }
}
