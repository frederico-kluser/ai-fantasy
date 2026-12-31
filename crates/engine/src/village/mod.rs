//! VIL-01 founding and VIL-03 day-by-day village pilot.
//! Days are indexed from zero. Request zero completed days for a new world.
use crate::{Error, Gpu, Mode, Output, Record};
mod archive;
mod batch;
#[cfg(any(test, target_os = "macos"))]
pub(crate) use archive::advancing;
pub(crate) use archive::replay;
pub use batch::VillageBatch;
mod day;
mod people;
pub use day::{Choice, Day, Purchase};
pub use people::{Business, Household, Resident};

/// Scheduling, contacts and economic pressure in the historical pilot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Density {
    /// Shifts and credit, without gatherings or public purchases.
    Quiet = 0,
    /// Weekly gatherings and periodic meals.
    Routine = 1,
    /// Includes the large, monthly gatherings.
    Fair = 2,
    /// A concentrated gathering, losses and settlement on day 121.
    Crisis = 3,
}

/// Exact founding quota overrides, in the order of the VIL-01 schema.
/// The device checks ranges and cross-field constraints before generating anyone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quotas {
    /// Household count, children, parents per child, seats per dwelling.
    /// The pilot needs six households, or ten in [Density::Crisis].
    pub households: [u32; 4],
    /// Minimum and maximum age in years for adults, then children.
    pub ages: [u32; 4],
    /// Workers, shops, jobs per shop.
    pub jobs: [u32; 3],
    /// Size of the name catalog.
    pub names: u32,
    /// Cash and its spread, food per person and water per person.
    pub resources: [u32; 4],
    /// Opening business cash, grain, and unit cost.
    pub business: [u32; 3],
}

/// A complete input independent of wall time, process id and batch position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plan([u32; 24]);

impl Plan {
    /// Fill all quotas from the historical preset on the GPU.
    #[must_use]
    pub fn new(population: u32, density: Density, key: [u32; 2], days: u32) -> Self {
        let mut words = [0; 24];
        words[..5].copy_from_slice(&[population, density as u32, key[0], key[1], days]);
        Self(words)
    }
    /// Supply a complete alternate foundation.
    ///
    /// # Errors
    /// Zero households is reserved for the default preset.
    pub fn with(mut self, q: Quotas) -> Result<Self, Error> {
        if q.households[0] == 0 {
            return Err(Error::Shape);
        }
        self.0[5..9].copy_from_slice(&q.households);
        self.0[9..13].copy_from_slice(&q.ages);
        self.0[13..16].copy_from_slice(&q.jobs);
        self.0[16] = q.names;
        self.0[17..21].copy_from_slice(&q.resources);
        self.0[21..24].copy_from_slice(&q.business);
        Ok(self)
    }
    /// Exact input words for transport and replay.
    #[must_use]
    pub fn words(self) -> [u32; 24] {
        self.0
    }
}

impl Gpu {
    /// Run one to 64 independent villages, using one cooperative block per village.
    ///
    /// # Errors
    /// Invalid quotas or an incomplete launch produce no village, even for valid rows.
    pub fn villages(&self, plans: &[Plan], block: u32) -> Result<Output, Error> {
        self.run(Mode::Village, &inputs(plans)?, block)
    }
}

pub(crate) fn inputs(plans: &[Plan]) -> Result<Vec<[u32; 24]>, Error> {
    if plans.len() > Mode::Village.limit() as usize {
        return Err(Error::Shape);
    }
    Ok(plans.iter().map(|p| p.words()).collect())
}

impl Output {
    /// An immutable view of one confirmed village.
    #[must_use]
    pub fn village(&self, index: usize) -> Option<Village<'_>> {
        if !matches!(self.mode, Mode::Village | Mode::Advance) {
            return None;
        }
        village(self.record(index)?)
    }
}

fn village(r: Record<'_>) -> Option<Village<'_>> {
    let r = Record(&r.0[r.0.len() - Mode::Village.stride() * 4..]);
    if r.word(42) != 0
        || r.word(43) != 1
        || r.word(44) > 365
        || r.word(16) > 300
        || r.word(46) > 300
    {
        return None;
    }
    Some(Village(r))
}

/// A confirmed village and its journal. All counts originate on the GPU.
#[derive(Clone, Copy, Debug)]
pub struct Village<'a>(Record<'a>);
impl<'a> Village<'a> {
    /// Founding inputs and current time horizon.
    #[must_use]
    pub fn plan(self) -> Plan {
        Plan(std::array::from_fn(|i| self.0.word(16 + i)))
    }
    /// Completed days.
    #[must_use]
    pub fn days(self) -> u32 {
        self.0.word(44)
    }
    /// Number of founders including the deceased.
    #[must_use]
    pub fn population(self) -> u32 {
        self.0.word(16)
    }
    /// Living residents at the end of this interval.
    #[must_use]
    pub fn living(self) -> u32 {
        self.0.word(45)
    }
    /// Household count.
    #[must_use]
    pub fn households(self) -> u32 {
        self.0.word(46)
    }
    /// Outcome of the next addressed rotation, without consuming a draw.
    #[must_use]
    pub fn next(self) -> u32 {
        self.0.word(51)
    }
    /// Opening loans granted and loans already repaid.
    ///
    /// Household `i` asks household `i + 5` for four coins before the first day.
    /// There is one request, or five in [Density::Crisis]. A lender without four
    /// coins grants nothing. The debt falls due on day index 120. A household
    /// that cannot repay it then keeps the debt, which counts as overdue every day.
    #[must_use]
    pub fn credit(self) -> [u32; 2] {
        [self.0.word(53), self.0.word(54)]
    }
    /// Turns, work, pairs, encounters, meals, operations, rejected candidates,
    /// book rows, peak attendance, statements, maximum operations and inspections.
    #[must_use]
    pub fn totals(self) -> [u32; 12] {
        std::array::from_fn(|i| self.0.word(56 + i))
    }
    /// Inspect one completed day by zero-based index.
    #[must_use]
    pub fn day(self, i: u32) -> Option<Day<'a>> {
        if i >= self.days() {
            return None;
        }
        Some(Day(self.0, 12000 + i as usize * 144))
    }
}

fn present(value: u32) -> Option<u32> {
    (value != u32::MAX).then_some(value)
}
