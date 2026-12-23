//! MEN-01 and MEN-03. Queries and future steps share one finite budget.
//! No request can inspect an unreported intention.
mod infer;
mod outcomes;
mod perspective;
mod project;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use perspective::{Estimates, Person, View};
const LIMIT: u32 = 64;
const BUDGET: u32 = 4;
const INVALID: u32 = 12;
type Attempt<T> = Result<T, u32>;
struct Budget {
    limit: u32,
    counts: [u32; 3],
    discarded: u32,
}
impl Budget {
    fn new(limit: u32) -> Self {
        Self {
            limit,
            counts: [0; 3],
            discarded: 0,
        }
    }
    fn used(&self) -> u32 {
        1 + self.counts.iter().sum::<u32>()
    }
    fn take(&mut self, kind: usize) -> Attempt<()> {
        if self.used() >= self.limit {
            return Err(BUDGET);
        }
        self.counts[kind] += 1;
        Ok(())
    }
    fn write(self, c: &mut Call) -> Check {
        let used = self.used();
        c.emit([
            self.limit,
            used,
            self.limit - used,
            self.counts[0],
            self.counts[1],
            self.counts[2],
            self.discarded,
        ])
    }
}
fn path_len(path: u32) -> Check<u32> {
    let mut n = 0;
    for i in 0..3 {
        let id = (path >> (10 * i)) & 1023;
        if id != 0 {
            require(i == n, Fault::Invalid)?;
            n += 1
        }
    }
    Ok(n)
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Infer => infer::run(c),
        Rule::Outlook => outcomes::run(c),
        _ => Err(Fault::Unknown),
    }
}
