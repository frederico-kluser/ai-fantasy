//! Supervised scene transactions. Only the next module ID leaves the
//! device between launches. Invalid input drops all previously staged output.
mod bus;
mod choice;
mod commit;
mod events;
mod flow;
mod hear;
mod journal;
mod layout;
mod meeting;
mod split;
mod vars;
mod witness;
use hear::{Heard, Impact};
mod clock;
mod report;
use crate::frame::*;
use crate::tape::{Span, Tape};
use crate::{
    device::Row,
    rules::{Check, Fault, NONE, Rule, require},
};
use hermeneutic_schema::{
    batch::{CANARY, DONE, FENCE, Mode},
    program,
};
use vars::*;

#[derive(Clone, Copy)]
struct Script(Row);

impl Script {
    fn advance(self, prior: u32) -> Check {
        self.set(MOVES, 0);
        self.set(ZIP, 0);
        if prior == 0 {
            return self.open();
        }
        let (rule, t) = self.accept()?;
        match rule {
            Rule::Window => self.scheduled(t),
            Rule::Minutes => self.deposited(t),
            Rule::Create | Rule::Recast => self.generated_cast(t),
            Rule::Begin => self.entered(t),
            Rule::Legality => self.legal(t),
            _ => self.resolve(rule, t),
        }
    }
    fn resolve(self, rule: Rule, t: Tape) -> Check {
        match rule {
            Rule::Reply => self.answered(t),
            Rule::Insight => self.consulted(t),
            Rule::Candidates => self.generated(t),
            Rule::Utility => self.graded(t),
            Rule::Verdict => self.selected(t),
            _ => self.apply(rule, t),
        }
    }
    fn apply(self, rule: Rule, t: Tape) -> Check {
        match rule {
            Rule::Hearing => self.heard(t),
            Rule::Reaction => self.appraised(t),
            Rule::Heading => self.directed(t),
            Rule::Remember => self.remembered(t),
            Rule::Tick => self.moved(t),
            _ => Err(Fault::Unknown),
        }
    }
    fn report(self, result: Check) {
        if let Err(code) = result {
            self.0.put(STATUS, code as u32);
            self.0.put(STATUS + 1, 0);
            self.0.put(HEADER, 0)
        }
    }
}

pub(crate) fn process(r: Row) {
    let prior = r.get(HEADER);
    if prior == DONE {
        return;
    }
    r.sync();
    let s = Script(r);
    if r.lane == 0 {
        s.report(s.advance(prior))
    }
    r.sync();
    if r.get(HEADER) == 0 {
        s.finish(r.get(STATUS))
    } else {
        s.dispatch()
    }
}
