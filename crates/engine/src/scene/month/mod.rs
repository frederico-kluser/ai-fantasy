//! The LAR-07 experiment. Run a first month for two households on
//! the GPU, preserve the checkpoint before the encounter and compare
//! later branches. The fixed population and calendar are part of this
//! scenario. All data returned here is private to the world owner.
use super::{
    Call, Check, Failure, Gpu, Mode, Rule, State, Timing, Words, archive, bound, record,
    wire::{Reader, packet},
};

mod minutes;
pub use minutes::{Fact, Notice};
mod calendar;
mod control;
mod disk;
mod scene;
#[cfg(test)]
mod tests;
use calendar::Calendar;
pub use calendar::{Choice, Observation, PersonalPlan, Summary};
pub use control::{Batch, Trial};
pub use scene::Encounter;

/// Interventions and scheduling choices for the historical first month.
/// The default contract has rent 7, wage 9 and a punctual payment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Issue the wage one second after the deadline.
    pub late: bool,
    /// The original speaker issues the correction.
    pub correction: bool,
    /// Submit events and competing offers in reverse order.
    pub reverse: bool,
    /// Use occupied time cells instead of the priority queue.
    pub grid: bool,
    /// Ask for help and accept invitations via addressed random draws.
    /// Without a key the encounter is directed and the debtor asks nobody.
    pub spontaneous: Option<[u32; 2]>,
    /// Rent and opening loan principal, in 1..=10000.
    pub rent: u32,
    /// Offered wage, in 1..=10000.
    pub wage: u32,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            late: false,
            correction: true,
            reverse: false,
            grid: false,
            spontaneous: None,
            rent: 7,
            wage: 9,
        }
    }
}
impl Plan {
    fn words(self) -> [u32; 5] {
        let [lo, hi] = self.spontaneous.unwrap_or([11, 23]);
        let flags = u32::from(self.late)
            | u32::from(self.correction) << 1
            | u32::from(self.reverse) << 2
            | u32::from(self.grid) << 3
            | u32::from(self.spontaneous.is_some()) << 4;
        [flags, lo, hi, self.rent, self.wage]
    }
}

/// A committed private month or day-15 prefix. A completed exchange and
/// its independent interrupted branch are returned together.
#[derive(Clone)]
pub struct Month {
    plan: Plan,
    calendar: Calendar,
    speech: Vec<Encounter>,
}
impl Month {
    /// Original recipe, including ordering controls.
    #[must_use]
    pub fn plan(&self) -> Plan {
        self.plan
    }
    /// Last instant at the contractual day-15 boundary.
    #[must_use]
    pub fn deadline(&self) -> Summary {
        self.calendar.deadline
    }
    /// Latest confirmed cut.
    #[must_use]
    pub fn current(&self) -> Summary {
        self.calendar.current
    }
    /// Canonical day-15 record, including private memories and identifiers.
    #[must_use]
    pub fn prefix(&self) -> &[u32] {
        self.calendar.prefix()
    }
    /// Complete calendar, rights, decisions and meeting inputs.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.calendar.words
    }
    /// Ordered observations. Reading them never advances a simulated clock.
    #[must_use]
    pub fn observations(&self) -> &[Observation] {
        &self.calendar.views
    }
    /// All scheduled residents, including the companion on day 16.
    #[must_use]
    pub fn plans(&self) -> &[PersonalPlan] {
        &self.calendar.plans
    }
    /// Next addressed draw, when the month has completed.
    #[must_use]
    pub fn next_choice(&self) -> Option<Choice> {
        self.calendar.next
    }
    /// Realized exchange, if both residents attended.
    #[must_use]
    pub fn occurrence(&self) -> Option<&Encounter> {
        self.speech.first()
    }
    /// Alternate branch where an urgent event interrupts the first speech.
    #[must_use]
    pub fn interruption(&self) -> Option<&Encounter> {
        self.speech.get(1)
    }
}
