//! LAR-07. The directed experiment of the former engine has two households,
//! one rental contract and a choice of when a single wage is paid. Every
//! transfer, stay and right goes through its ordinary independent rule.
use crate::draws::Key;
use crate::{
    bus::Script,
    device::Row,
    rules::{Check, Fault, NONE, Rule, require},
    tape::{Span, Tape},
    vars::*,
};
use hermeneutic_schema::batch::{FENCE, Mode};
mod agenda;
mod cash;
mod link;
mod log;
mod plans;

pub(crate) fn process(row: Row) {
    crate::bus::process(row, advance)
}
fn advance(s: Script, prior: u32) -> Check {
    s.set(MOVES, 0);
    s.set(ZIP, 0);
    if prior == 0 {
        let r = s.0;
        let n = r.arg(1);
        require(r.arg(0) == Rule::Month as u32, Fault::Unknown)?;
        require(n <= Mode::Month.inputs() as u32 - 2, Fault::Invalid)?;
        return Month(s).begin(s.reserve(FENCE as u32 + 2, n));
    }
    let (rule, t) = s.accept()?;
    Month(s).follow(rule, t)
}
const DAY: u32 = 86_400;
const DUE: u32 = 15 * DAY - 1;
const MEET: u32 = DUE + 1 + 37_800;
const LAST: u32 = 30 * DAY;

// These words and the ledger page are temporary. The controller never
// copies a host address or a caller-provided index into this register set.
const FRAME: u32 = 64;
const CURRENT: u32 = 65;
const INSTANT: u32 = 66;
const ISSUED: u32 = 67;
const ENTRIES: u32 = 68;
const HELP: u32 = 69;
const MISSED: u32 = 70;
const ASKED: u32 = 71;
const GIFT: u32 = 72;
const YES: u32 = 73;
const MET: u32 = 74;
const DAYS: u32 = 75;
const BEFORE: u32 = 76;
const INDEX: u32 = 77;
const STOP: u32 = 78;
const ACTIVE: u32 = 79;
const COLLECTED: u32 = 80;
const CALLS: u32 = 81;
const TODAY: u32 = 82;
const PENDING: u32 = A + 96;
const GROUP: u32 = A + 110;
const AGENDA: u32 = A + 128;
const ROLLS: u32 = A + 256;
const PLANS: u32 = A + 272;
const LOAN: u32 = A;
const TRADE: u32 = A + 32;
const HSIZE: u32 = 22;

#[derive(Clone, Copy)]
pub(super) struct Month(pub Script);
impl Month {
    fn flag(self, bit: u32) -> bool {
        self.0.0.arg(3) & bit != 0
    }
    fn due(self) -> u32 {
        self.0.0.arg(6)
    }
    fn wage(self) -> u32 {
        self.0.0.arg(7)
    }
    fn mode(self) -> u32 {
        self.0.0.arg(8)
    }
    fn reg(self, field: u32) -> u32 {
        self.0.v(field)
    }
    fn set(self, field: u32, value: u32) {
        self.0.set(field, value)
    }
    fn get(self, i: u32) -> u32 {
        self.0.0.get(i)
    }
    fn put(self, i: u32, v: u32) {
        self.0.0.put(i, v)
    }
    fn copy(self, start: u32, capacity: u32) -> Tape {
        self.0.reserve(start, capacity)
    }
    fn book(self) -> [u32; 5] {
        [
            self.get(LOAN + 3),
            self.get(LOAN + 5),
            self.get(LOAN + 14),
            self.reg(MISSED),
            self.get(PENDING),
        ]
    }

    pub fn begin(self, mut src: Tape) -> Check {
        require(src.word()? == 1, Fault::Invalid)?;
        require(src.word()? < 32, Fault::Range)?;
        src.take(2)?;
        for _ in 0..2 {
            require((1..=10_000).contains(&src.word()?), Fault::Range)?;
        }
        let mode = src.word()?;
        let proof = src.sized()?;
        src.close()?;
        require(mode < 4 && (mode == 3) == (proof.n > 0), Fault::Invalid)?;
        require(proof.n <= 8192, Fault::Capacity)?;
        self.set(YES, 2);
        self.set(FRAME, OUTPUT);
        self.set(OUT, OUTPUT + HSIZE);
        self.calendar()?;
        self.title()
    }
    pub fn follow(self, rule: Rule, t: Tape) -> Check {
        match rule {
            Rule::Housing => self.rented(t),
            Rule::Ledger => self.posted(t),
            Rule::Routine => self.planned(t),
            Rule::Gather => self.gathered(t),
            Rule::Create => self.created(t),
            Rule::Adjourn => self.regroup(t),
            Rule::Recast => self.ready(t),
            _ => Err(Fault::Unknown),
        }
    }
}
