//! ARQ-01..03. Pure history operations. Transport persists only sealed bytes.
mod projection;
mod revisions;
use crate::rules::{Call, Check, Fault, Rule};
pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    match rule {
        Rule::Project => projection::project(c),
        Rule::Publish => revisions::publish(c),
        Rule::Record => revisions::replay(c),
        Rule::Digest => revisions::digest(c),
        _ => Err(Fault::Unknown),
    }
}
