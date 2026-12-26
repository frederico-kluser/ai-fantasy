//! ECO-01. Physical inventory, custody, repair windows and provenance.
mod assets;
mod events;
mod lots;
mod tools;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use events::Event;
use lots::Lot;
use tools::Tool;
const ROOTS: usize = 10;
const LOTS: usize = 18;
const TOOLS: usize = 8;
const PEOPLE: usize = 32;
const STOCK: usize = 24;
const EVENTS: usize = 22;
struct Book {
    cut: u32,
    pop: u32,
    places: List,
    owners: List,
    goods: List,
    prior: List,
    occupied: List,
    rights: List,
    catalog: List,
    buildings: List,
    clock: u32,
    free: [u32; STOCK],
    events: List,
    order: [u32; EVENTS],
    count: usize,
    grants: u32,
    versions: [u32; EVENTS],
    receipts: [u32; EVENTS],
    posted: usize,
    roots: List,
    lots: [Lot; LOTS],
    used: usize,
    losses: [Lot; EVENTS],
    lost: usize,
    implements: List,
    tools: [Tool; TOOLS],
    repairs: [u32; PEOPLE],
}

impl Book {
    #[inline(never)]
    fn execute(c: &mut Call) -> Check {
        let mut b = Self {
            cut: c.next()?,
            pop: c.range(1, PEOPLE as u32)?,
            places: c.table(3)?,
            owners: c.table(4)?,
            goods: c.table(4)?,
            prior: c.table(1)?,
            occupied: c.table(1)?,
            rights: c.table(8)?,
            catalog: c.table(2)?,
            roots: c.table(9)?,
            implements: c.table(7)?,
            buildings: c.table(4)?,
            events: c.table(9)?,
            clock: 0,
            free: [0; STOCK],
            order: [0; EVENTS],
            count: 0,
            grants: 0,
            versions: [0; EVENTS],
            receipts: [0; EVENTS],
            posted: 0,
            lots: [Lot::empty(); LOTS],
            used: 0,
            losses: [Lot::empty(); EVENTS],
            lost: 0,
            tools: [Tool::empty(); TOOLS],
            repairs: [0; PEOPLE],
        };
        b.initial()?;
        b.open_lots()?;
        b.open_tools()?;
        b.places_valid()?;
        b.sort()?;
        b.run(c)
    }
    #[inline(never)]
    fn run(&mut self, c: &mut Call) -> Check {
        for j in 0..self.count {
            let i = self.order[j];
            let e = self.event(i);
            require(
                !(0..self.occupied.n).any(|k| self.occupied.at(k, 0) == e.fact()),
                Fault::Duplicate,
            )?;
            require(
                !(0..j).any(|k| self.event(self.order[k]).fact() == e.fact()),
                Fault::Duplicate,
            )?;
            self.apply(e)?;
        }
        c.put(self.clock)?;
        self.balances(c)?;
        c.put(self.posted as u32)?;
        for &id in &self.receipts[..self.posted] {
            c.put(id)?
        }
        c.put(self.count as u32)?;
        for &id in &self.order[..self.count] {
            c.put(self.event(id).fact())?
        }
        self.emit_catalog(c)?;
        self.emit_lots(c)?;
        self.emit_tools(c)?;
        self.emit_buildings(c)
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Inventory => Book::execute(c),
        _ => Err(Fault::Unknown),
    }
}
fn unique(t: List, k: u32) -> Check {
    for i in 0..t.n {
        require(!(0..i).any(|j| t.at(i, k) == t.at(j, k)), Fault::Duplicate)?
    }
    Ok(())
}
fn ordered(t: List, k: u32) -> impl Iterator<Item = u32> {
    let mut after = None;
    (0..t.n).filter_map(move |_| {
        let next = (0..t.n)
            .filter(|&i| after.is_none_or(|a| t.at(i, k) > a))
            .min_by_key(|&i| t.at(i, k))?;
        after = Some(t.at(next, k));
        Some(next)
    })
}
fn index(t: List, id: u32) -> Check<u32> {
    (0..t.n).find(|&i| t.at(i, 0) == id).ok_or(Fault::Missing)
}
