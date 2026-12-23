//! The isolated deterministic time, fact and reconstruction operations.
mod advance;
mod agenda;
mod bridge;
mod calendar;
mod identity;
mod random;
mod reconstruct;
use crate::rules::{Call, Check, Rule};
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Calendar => calendar::query(c),
        Rule::Draw => random::roll(c),
        Rule::Counter => random::block(c),
        Rule::Registry => identity::register(c),
        Rule::Agenda => agenda::run(c),
        Rule::Advance => advance::apply(c),
        Rule::LedgerOfDraws => identity::claims(c),
        Rule::Branch => identity::fork(c),
        Rule::Reconstruct => reconstruct::query(c),
        Rule::Join => reconstruct::join(c),
        Rule::Bridge => bridge::check(c),
        Rule::Reflection => bridge::reflect(c),
        _ => Err(crate::rules::Fault::Unknown),
    }
}
