//! MEN-07. A manual, a complete lesson, a partial demonstration and an
//! independent attempt leave distinguishable traces in private memory.
mod catalog;
mod contact;
mod exercise;
mod journal;
mod note;
#[cfg(feature = "milling")]
mod training;
#[cfg(feature = "milling")]
use crate::milling::Study;
#[cfg(not(feature = "milling"))]
type Study = ();
#[cfg(feature = "skill")]
use crate::rules::Rule;
use crate::rules::{Call, Check, Fault, List, NONE, require};
use catalog::{Catalog, Method};
use journal::{Event, Receipt};
use note::Note;
const PEOPLE: usize = 12;
const NOTES: usize = 12;
const EVENTS: usize = 24;
const METHODS: usize = 20;
const SUPPLY: usize = 32;
struct Workshop {
    cut: u32,
    time: u32,
    experiment: u32,
    people: List,
    until: [u32; PEOPLE],
    active: u32,
    stock: List,
    free: [u32; SUPPLY],
    stays: List,
    meetings: List,
    manuals: List,
    seen: u32,
    ledger: List,
    catalog: Catalog,
    notes: [Note; NOTES],
    count: usize,
    focus: (u32, u32),
}
impl Workshop {
    #[inline(never)]
    fn execute(c: &mut Call, experiment: u32, study: Option<&mut Study>) -> Check {
        let (cut, time) = (c.next()?, c.next()?);
        require(time <= cut, Fault::Conflict)?;
        #[cfg(feature = "milling")]
        let mut study = study;
        #[cfg(feature = "milling")]
        if let Some(s) = study.as_mut() {
            s.ledger_at = time
        }
        let people = c.table(4)?;
        let until = Self::eligibility(people, cut)?;
        let stock = c.table(4)?;
        let free = Self::availability(stock)?;
        let stays = c.table(3)?;
        let meetings = c.table(4)?;
        let manuals = c.table(7)?;
        require(manuals.n <= 32, Fault::Capacity)?;
        let ledger = c.table(1)?;
        let catalog = Catalog::read(c)?;
        let mut workshop = Self {
            experiment,
            cut,
            time,
            people,
            until,
            active: (1 << people.n) - 1,
            stock,
            free,
            stays,
            meetings,
            manuals,
            seen: 0,
            ledger,
            catalog,
            notes: [Note::new(); NOTES],
            count: 0,
            focus: (NONE, 0),
        };
        workshop.replay(c, study)
    }
    fn eligibility(people: List, cut: u32) -> Check<[u32; PEOPLE]> {
        require(people.n <= PEOPLE as u32, Fault::Capacity)?;
        let mut until = [0; PEOPLE];
        for i in 0..people.n {
            until[i as usize] = people.at(i, 1);
            require(
                people.at(i, 1) <= cut && people.at(i, 3) == cut && people.at(i, 2) <= 10000,
                Fault::Denied,
            )?;
            require(
                people.at(i, 0) != NONE && (i == 0 || people.at(i - 1, 0) < people.at(i, 0)),
                Fault::Denied,
            )?
        }
        Ok(until)
    }
    fn availability(stock: List) -> Check<[u32; SUPPLY]> {
        require(stock.n <= SUPPLY as u32, Fault::Capacity)?;
        let mut free = [0; SUPPLY];
        for i in 0..stock.n {
            let key = |j| (stock.at(j, 0), stock.at(j, 2));
            require(!(0..i).any(|j| key(j) == key(i)), Fault::Conflict)?;
            free[i as usize] = stock.at(i, 3)
        }
        Ok(free)
    }
    fn person(&self, id: u32) -> Check<usize> {
        (0..self.people.n)
            .find(|&j| self.people.at(j, 0) == id)
            .map(|j| j as usize)
            .ok_or(Fault::Invalid)
    }
    fn id(&self, p: usize) -> u32 {
        self.people.at(p as u32, 0)
    }
    fn focused(&self, p: usize, m: Method) -> bool {
        self.focus == (self.id(p), m.id())
    }
    fn expires(&self, p: usize, m: Method, at: u32) -> Check<u32> {
        let keep = u64::from(m.value(5));
        let rhythm = u64::from(self.people.at(p as u32, 2));
        u32::try_from(u64::from(at) + keep + keep * rhythm / 10000).map_err(|_| Fault::Range)
    }
    fn replay(&mut self, c: &mut Call, _study: Option<&mut Study>) -> Check {
        let mut timeline = [None; EVENTS];
        journal::schedule(c, self, &mut timeline)?;
        self.focus = (c.next()?, c.next()?);
        let mut rows = [Receipt::empty(); EVENTS];
        let mut n = 0;
        for e in timeline.iter().flatten() {
            let event = Event::restore(*e, self)?;
            let row = self.apply(c, event)?;
            rows[n] = row;
            n += 1;
        }
        #[cfg(feature = "milling")]
        if let Some(s) = _study {
            self.account(s, &timeline, &rows[..n])?
        }
        if self.focus.0 != NONE {
            return self.details(c);
        }
        c.emit([self.time, self.active, self.stock.n])?;
        for &quantity in &self.free[..self.stock.n as usize] {
            c.put(quantity)?
        }
        self.summary(c)?;
        c.put(n as u32)?;
        for r in &rows[..n] {
            c.emit(r.0)?
        }
        Ok(())
    }
}
#[cfg(feature = "milling")]
pub(crate) fn research(c: &mut Call, alt: u32, study: Option<&mut Study>) -> Check {
    Workshop::execute(c, alt, study)
}
#[cfg(feature = "skill")]
fn learned(c: &mut Call) -> Check {
    let (owner, at) = (c.next()?, c.next()?);
    require(
        c.next()? == owner && c.next()? == at && c.next()? == 1,
        Fault::Denied,
    )?;
    let skills = c.table(5)?;
    let offers = c.table(2)?;
    require(offers.n <= 6, Fault::Invalid)?;
    let mut granted = [[0; 4]; 6];
    let mut count = 0;
    for i in 0..offers.n {
        let id = offers.at(i, 0);
        let mut rows = (0..skills.n).filter(|&k| skills.at(k, 0) == id);
        let Some(k) = rows.next() else { continue };
        require(rows.next().is_none(), Fault::Denied)?;
        if skills.at(k, 1) != 2 || skills.at(k, 2) != offers.at(i, 1) {
            continue;
        }
        let (time, cause) = (skills.at(k, 3), skills.at(k, 4));
        if time == NONE || cause == NONE {
            continue;
        }
        require(cause > 0 && time <= at, Fault::Denied)?;
        require(!granted[..count].iter().any(|r| r[0] == id), Fault::Invalid)?;
        granted[count] = [id, owner, time, cause];
        count += 1;
    }
    c.put(count as u32)?;
    for &row in &granted[..count] {
        c.emit(row)?
    }
    Ok(())
}
#[cfg(feature = "skill")]
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Skills => Workshop::execute(c, NONE, None),
        Rule::Learned => learned(c),
        _ => Err(Fault::Unknown),
    }
}
