//! VID-02/03. The interval, inventory and care ledger share a clock.
//! Paused requests consume no seconds. A collection alone does not wake
//! the resident, and a stopped work interval never earns the full wage.
mod book;
mod clocks;
mod health;
mod places;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use book::Stock;
use clocks::{Counters, Wake};
use health::{Clinic, Profile};
use places::Places;
const LIMIT: usize = 20;
const DAY: u32 = 86400;
const WAIT: u32 = 0;
const REST: u32 = 1;
const WORK: u32 = 2;
const LEISURE: u32 = 3;
const MEAL: u32 = 4;
const DRINK: u32 = 5;
const WASH: u32 = 6;
const CONTINUE: u32 = 7;
const URGENT: u32 = 7500;

#[derive(Clone, Copy, Default)]
struct Command {
    kind: u32,
    end: u32,
    place: u32,
    event: u32,
    op: u32,
    amount: u32,
    lead: u32,
    preference: u32,
    target: u32,
    paused: bool,
}
impl Command {
    fn read(l: List, i: u32) -> Check<Self> {
        let v = |k| l.at(i, k);
        require(
            v(0) <= CONTINUE && v(7) <= 10000 && v(9) <= 1,
            Fault::Invalid,
        )?;
        Ok(Self {
            kind: v(0),
            end: v(1),
            place: v(2),
            event: v(3),
            op: v(4),
            amount: v(5),
            lead: v(6),
            preference: v(7),
            target: v(8),
            paused: v(9) == 1,
        })
    }
}
#[derive(Clone, Copy, Default)]
struct Interval {
    action: Command,
    begin: u32,
    alarm: u32,
    booked: u32,
    restriction: u32,
    cause: u32,
    stop: Wake,
}
impl Interval {
    fn new(a: Command, begin: u32, alarm: u32, p: &Profile) -> Self {
        let affected = matches!(a.kind, WORK | LEISURE);
        let injury = if affected { p.injury } else { NONE };
        let care = if a.kind != WAIT { p.next } else { NONE };
        let limit = injury.min(care);
        let (restriction, cause) = if limit >= a.end {
            (NONE, 0)
        } else {
            (limit, 1 + u32::from(care < injury))
        };
        Self {
            action: a,
            begin,
            alarm,
            booked: a.end.min(alarm).min(care),
            restriction,
            cause,
            ..Self::default()
        }
    }
    fn write(self, c: &mut Call) -> Check {
        let w = self.stop;
        c.emit([
            self.action.kind,
            self.begin,
            w.at,
            self.action.event,
            w.urgent,
            w.alarm as u32,
            w.done as u32,
            w.reason,
        ])
    }
}

struct Body {
    now: u32,
    id: u32,
    n: u32,
    helpers: u32,
    dependency: u32,
    work: u32,
    past: u32,
    checked: bool,
    counters: Counters,
    stock: Stock,
    places: Places,
    clinic: Clinic,
    active: Option<Interval>,
    history: [Interval; LIMIT],
    closed: usize,
}
impl Body {
    fn read(c: &mut Call) -> Check<Self> {
        let now = c.next()?;
        let id = c.range(0, 31)?;
        let n = c.range(id + 1, 32)?;
        let helpers = c.next()?;
        let dependency = c.range(0, 2)?;
        let work = c.range(0, 10000)?;
        let past = c.next()?;
        let checked = c.range(0, 1)? == 1;
        let counters = Counters::read(c)?;
        let stock = Stock::read(c, now)?;
        let places = Places::read(c, n)?;
        let clinic = Clinic::read(c)?;
        let b = Self {
            now,
            id,
            n,
            helpers,
            dependency,
            work,
            past,
            checked,
            counters,
            stock,
            places,
            clinic,
            active: None,
            history: [Interval::default(); LIMIT],
            closed: 0,
        };
        b.validate()?;
        Ok(b)
    }
    fn past(&self) -> &[Interval] {
        &self.history[..self.closed]
    }
    fn used(&self, a: Command) -> Check {
        if a.kind == WAIT {
            return Ok(());
        }
        require(
            a.event != NONE && !self.clinic.contains(a.event),
            Fault::Duplicate,
        )?;
        require(
            !self.places.has(a.event) && self.past().iter().all(|r| r.action.event != a.event),
            Fault::Duplicate,
        )?;
        if a.kind == WORK || a.kind >= MEAL {
            require(a.op != NONE && !self.stock.contains(a.op), Fault::Duplicate)?;
            require(
                self.past().iter().all(|r| r.action.op != a.op),
                Fault::Duplicate,
            )?
        }
        Ok(())
    }
    fn start(&mut self, a: Command) -> Check {
        require(self.active.is_none(), Fault::Conflict)?;
        require(a.end > self.now, Fault::Time)?;
        self.used(a)?;
        let mut profile = Profile::empty(self.dependency);
        if self.checked {
            profile = self.profile()?;
            profile.allow(self, a.kind)?
        }
        if a.kind >= MEAL {
            require(self.dependency != 2 || profile.assisted(), Fault::Denied)?
        }
        if a.kind == WORK {
            require(self.work > 0, Fault::Denied)?
        }
        let alarm = self.plan(a)?;
        self.stock.consume(&mut self.counters, a)?;
        self.active = Some(Interval::new(a, self.now, alarm, &profile));
        Ok(())
    }
    fn finish(&mut self, mut r: Interval, w: Wake) -> Check {
        if w.done && r.action.kind == WORK {
            self.stock.wage(r.action.amount)?
        }
        require(self.closed < LIMIT, Fault::Capacity)?;
        r.stop = w;
        self.history[self.closed] = r;
        self.closed += 1;
        self.active = None;
        Ok(())
    }
    fn advance(&mut self, a: Command) -> Check {
        if a.kind != CONTINUE {
            self.start(a)?
        }
        require(a.target >= self.now, Fault::Time)?;
        if a.paused {
            return Ok(());
        }
        while self.now < a.target {
            let Some(r) = self.active else { break };
            let w = self.next(r);
            let to = w.at.min(a.target);
            require(to > self.now, Fault::Time)?;
            self.counters.step(to - self.now, r.action.kind == REST);
            self.now = to;
            if to < w.at {
                break;
            }
            if w.stop() {
                self.finish(r, w)?
            }
            if w.charge {
                self.stock.collect(to)?
            }
        }
        Ok(())
    }
    fn write(&self, c: &mut Call) -> Check {
        c.put(self.now)?;
        self.counters.write(c)?;
        self.stock.write(c)?;
        if let Some(r) = self.active {
            c.put(r.action.kind)?;
            self.next(r).write(c)?
        } else {
            c.emit([NONE, NONE, 0, 0, 0, 0, 0])?
        }
        c.put(self.closed as u32)?;
        for &r in self.past() {
            r.write(c)?
        }
        self.profile()?.write(c, self)
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(code == Rule::Activity, Fault::Unknown)?;
    let mut body = Body::read(c)?;
    let acts = c.table(10)?;
    for i in 0..acts.n {
        body.advance(Command::read(acts, i)?)?
    }
    body.write(c)
}
