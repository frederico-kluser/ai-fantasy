//! ECO-02. Close by end time and work ID before admitting new groups.
mod bind;
mod close;
#[cfg(feature = "milling")]
mod debit;
mod process;
mod stock;
#[cfg(feature = "milling")]
use crate::milling::Study;
#[cfg(not(feature = "milling"))]
type Study = ();
use crate::draws::Key;
#[cfg(feature = "factory")]
use crate::rules::Rule;
use crate::rules::{Call, Check, Fault, List, NONE, require};
use bind::Job;
use stock::Lot;
// TEC-01 accepts exactly one shift, so a one-row journal suffices.
const JOBS: usize = if cfg!(feature = "factory") { 10 } else { 1 };
const LOTS: usize = 18;
const KEYS: usize = 32;
const TOOLS: usize = 12;
const ROOTS: usize = 6;
struct Source {
    id: u32,
    account: u32,
    place: u32,
    from: u32,
    until: u32,
    amount: u32,
    yield_per_batch: u32,
}
impl Source {
    fn read(c: &mut Call) -> Check<Self> {
        let source = Self {
            id: c.next()?,
            account: c.next()?,
            place: c.next()?,
            from: c.next()?,
            until: c.next()?,
            amount: c.next()?,
            yield_per_batch: c.range(0, 10)?,
        };
        require(source.from < source.until, Fault::Invalid)?;
        Ok(source)
    }
}

struct Workshop {
    day: u32,
    hired: bool,
    start: u32,
    key: Key,
    at: u32,
    next: u32,
    operation: u64,
    material: [u32; 4],
    source: Source,
    stock: List,
    free: [u32; KEYS],
    lots: [Lot; LOTS],
    count: usize,
    tools: Option<List>,
    condition: [u32; TOOLS],
    jobs: [Job; JOBS],
    n: usize,
    finished: [u32; JOBS],
    done: usize,
    refused: [[u32; 3]; JOBS],
    failures: usize,
    draws: [[u32; 8]; JOBS],
    used: usize,
    focus: u32,
}
impl Workshop {
    #[inline(never)]
    fn execute(c: &mut Call, hired: bool, study: Option<&Study>) -> Check {
        let start = if hired {
            c.range(0, 4294943999)?
        } else {
            c.range(0, 49709)? * 86400
        };
        let day = start / 86400;
        let key = Key(c.next()?, c.next()?);
        let at = c.range(0, start)?;
        let next = c.next()?;
        let material = [c.next()?, c.next()?, c.next()?, c.next()?];
        let source = Source::read(c)?;
        let mut s = Self {
            day,
            hired,
            start,
            key,
            at,
            next,
            operation: 1,
            material,
            source,
            stock: c.table(4)?,
            free: [0; KEYS],
            lots: [Lot::empty(); LOTS],
            count: 0,
            tools: None,
            condition: [0; TOOLS],
            jobs: [Job::empty(); JOBS],
            n: 0,
            finished: [0; JOBS],
            done: 0,
            refused: [[0; 3]; JOBS],
            failures: 0,
            draws: [[0; 8]; JOBS],
            used: 0,
            focus: NONE,
        };
        s.execute_jobs(c, study)
    }

    fn execute_jobs(&mut self, c: &mut Call, study: Option<&Study>) -> Check {
        self.bind(c, study)?;
        self.focus = c.next()?;
        #[cfg(feature = "milling")]
        if let Some(input) = study {
            self.materialize(c, input)?
        }
        self.run(c)?;
        self.summary(c)?;
        #[cfg(feature = "milling")]
        if let Some(input) = study {
            input.publish(c, self.done > 0 && self.jobs[0].completed > 0)?
        }
        Ok(())
    }
    fn post(&mut self, j: &mut Job, at: u32) -> Check {
        require(
            self.at <= at && self.operation <= u64::from(NONE),
            Fault::Funds,
        )?;
        self.at = at;
        j.operations[j.num] = self.operation as u32;
        j.num += 1;
        self.operation += 1;
        Ok(())
    }
    fn summary(&self, c: &mut Call) -> Check {
        self.reconcile()?;
        if self.focus != NONE {
            return require(
                self.finished[..self.done].contains(&self.focus),
                Fault::Missing,
            );
        }
        c.emit([self.source.amount, self.at, self.next])?;
        self.emit_stock(c)?;
        c.put(self.done as u32)?;
        for &work in &self.finished[..self.done] {
            c.put(work)?
        }
        c.put(self.failures as u32)?;
        for &r in &self.refused[..self.failures] {
            c.emit(r)?
        }
        c.put(self.used as u32)?;
        for &r in &self.draws[..self.used] {
            c.emit(r)?
        }
        Ok(())
    }
}
fn find(t: List, id: u32) -> Check<u32> {
    (0..t.n).find(|&i| t.at(i, 0) == id).ok_or(Fault::Missing)
}
#[cfg(feature = "milling")]
pub(crate) fn mill(c: &mut Call, study: &Study) -> Check {
    Workshop::execute(c, false, Some(study))
}
#[cfg(feature = "factory")]
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(
        matches!(code, Rule::Produce | Rule::Contracted),
        Fault::Unknown,
    )?;
    Workshop::execute(c, code == Rule::Contracted, None)
}
