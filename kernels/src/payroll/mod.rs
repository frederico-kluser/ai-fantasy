//! ECO-03. A shift produces an opportunity to work, the production
//! journal proves service, and only that service creates entitlement.
mod contracts;
mod hours;
mod pay;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use contracts::Contract;
use hours::Shift;
const LIMIT: usize = 12;
const CASH: usize = 24;
struct Day {
    start: u32,
    end: u32,
    owners: List,
    places: List,
    busy: List,
    units: List,
    workers: List,
    offers: List,
    replies: List,
    exits: List,
    shifts: List,
    orders: List,
    health: List,
    care: List,
    contracts: [Contract; LIMIT],
    accepted: usize,
    activity: [Shift; LIMIT],
    n: usize,
}
impl Day {
    #[inline(never)]
    fn read(c: &mut Call) -> Check<Self> {
        let start = c.range(0, 4294943999)?;
        let mut day = Self {
            start,
            end: (start / 86400 + 1) * 86400,
            owners: c.table(4)?,
            places: c.table(5)?,
            busy: c.table(4)?,
            units: c.table(3)?,
            workers: c.table(8)?,
            offers: c.table(6)?,
            replies: c.table(4)?,
            exits: c.table(4)?,
            shifts: c.table(5)?,
            orders: c.table(4)?,
            health: c.table(4)?,
            care: c.table(11)?,
            contracts: [Contract::empty(); LIMIT],
            accepted: 0,
            activity: [Shift::empty(); LIMIT],
            n: 0,
        };
        let blocked = c.table(1)?;
        require(
            day.shifts.n <= LIMIT as u32 && day.replies.n <= LIMIT as u32,
            Fault::Capacity,
        )?;
        day.validate(blocked)?;
        day.contracts()?;
        day.hours()?;
        Ok(day)
    }
    fn service(&self, c: &mut Call) -> Check {
        c.emit([self.end, self.accepted as u32])?;
        for r in &self.contracts[..self.accepted] {
            c.emit(r.0)?
        }
        self.emit_activity(c)?;
        c.put(
            self.activity[..self.n]
                .iter()
                .filter(|r| r.effective())
                .count() as u32,
        )?;
        for s in &self.activity[..self.n] {
            if s.effective() {
                s.service(c)?
            }
        }
        Ok(())
    }
    fn emit_activity(&self, c: &mut Call) -> Check {
        c.put(self.n as u32)?;
        for s in &self.activity[..self.n] {
            s.emit(c)?
        }
        Ok(())
    }
    fn contract(&self, id: u32) -> Check<Contract> {
        self.contracts[..self.accepted]
            .iter()
            .find(|t| t.0[0] == id)
            .copied()
            .ok_or(Fault::Time)
    }
}
fn find(t: List, id: u32) -> Check<u32> {
    (0..t.n).find(|&i| t.at(i, 0) == id).ok_or(Fault::Missing)
}
fn ordered(t: List, at: u32) -> impl Iterator<Item = u32> {
    let mut seen = 0_u32;
    (0..t.n).filter_map(move |_| {
        let i = (0..t.n)
            .filter(|&i| seen & (1 << i) == 0)
            .min_by_key(|&i| (t.at(i, at), t.at(i, 0)))?;
        seen |= 1 << i;
        Some(i)
    })
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    let mut day = Day::read(c)?;
    match code {
        Rule::Service => day.service(c),
        Rule::Payroll => day.pay(c),
        _ => Err(Fault::Unknown),
    }
}
