//! Supervised scene transactions. Only the next module ID leaves the
//! device between launches. Invalid input drops all previously staged output.
mod choice;
mod commit;
mod events;
mod flow;
mod hear;
mod journal;
mod layout;
mod meeting;
mod split;
mod witness;
use hear::{Heard, Impact};
mod clock;
mod report;
use crate::frame::*;
use crate::tape::{Span, Tape};
use crate::{bus::Script, vars::*};
use crate::{
    device::Row,
    rules::{Check, Fault, NONE, Rule, require},
};
use hermeneutic_schema::{
    batch::{FENCE, Mode},
    program,
};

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
}

pub(crate) fn process(r: Row) {
    crate::bus::process(r, Script::advance)
}
