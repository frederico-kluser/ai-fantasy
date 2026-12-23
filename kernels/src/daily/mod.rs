//! Private contact discovery, daily allocations and resource queues.
mod contacts;
mod queue;
mod routine;
mod schedule;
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
        _ => Err(Fault::Unknown),
    }
}
