//! The isolated deterministic time, fact and reconstruction operations.
mod advance;
mod agenda;
mod bridge;
use crate::rules::calendar;
mod encounter;
mod geography;
mod identity;
mod life;
mod occupation;
mod planning;
mod production;
mod random;
mod reconstruct;
mod resident;
mod timeline;
mod trade;
mod walk;
use crate::rules::{Call, Check, Rule};
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Calendar => calendar::query(c),
        Rule::Lifespan => life::advance(c),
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
        Rule::Timeline => timeline::advance(c),
        Rule::Geography => geography::apply(c),
        Rule::Resident => resident::advance(c),
        Rule::Planning => planning::decide(c),
        Rule::Production => production::settle(c),
        Rule::Encounter => encounter::resolve(c),
        Rule::Trade => trade::settle(c),
        _ => Err(crate::rules::Fault::Unknown),
    }
}
