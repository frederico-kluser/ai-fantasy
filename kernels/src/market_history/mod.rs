//! Each reviewed CUDA image exposes one market rule under the existing History ABI.
use crate::rules::{Call, Check, Fault, Rule};

#[cfg(feature = "encounter")]
#[path = "../history/encounter.rs"]
mod encounter;
#[cfg(feature = "geography")]
#[path = "../history/geography.rs"]
mod geography;
#[cfg(feature = "geography")]
#[path = "../history/occupation.rs"]
mod occupation;
#[cfg(feature = "planning")]
#[path = "../history/planning.rs"]
mod planning;
#[cfg(feature = "production")]
#[path = "../history/production.rs"]
mod production;
#[cfg(feature = "resident")]
#[path = "../history/resident.rs"]
mod resident;
#[cfg(feature = "trade")]
#[path = "../history/trade.rs"]
mod trade;
#[cfg(feature = "planning")]
#[path = "../history/walk.rs"]
mod walk;

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        #[cfg(feature = "geography")]
        Rule::Geography => geography::apply(c),
        #[cfg(feature = "resident")]
        Rule::Resident => resident::advance(c),
        #[cfg(feature = "planning")]
        Rule::Planning => planning::decide(c),
        #[cfg(feature = "production")]
        Rule::Production => production::settle(c),
        #[cfg(feature = "encounter")]
        Rule::Encounter => encounter::resolve(c),
        #[cfg(feature = "trade")]
        Rule::Trade => trade::settle(c),
        _ => Err(Fault::Unknown),
    }
}
