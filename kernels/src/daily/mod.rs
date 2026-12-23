//! Private contact discovery, daily allocations and resource queues.
mod contacts;
mod leisure;
mod queue;
mod routine;
mod schedule;
mod tastes;
mod wages;
use crate::{
    draws::Key,
    rules::{Call, Check, Fault, List, NONE, Rule, require},
};

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Contacts => contacts::choose(c),
        Rule::Routine => routine::day(c),
        Rule::Queue => queue::run(c),
        Rule::Leisure => leisure::run(c),
        _ => Err(Fault::Unknown),
    }
}
