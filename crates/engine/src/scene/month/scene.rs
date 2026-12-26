//! The archive and the alternate interruption remain separate.
use super::*;

/// A confirmed encounter. The record contains private observations.
#[derive(Clone)]
pub struct Encounter {
    /// Absolute second at the end of the recorded encounter.
    pub at: u32,
    /// Number of news receipts issued since this encounter began.
    pub news: u32,
    /// Number of action windows.
    pub decisions: usize,
    minutes: minutes::Minutes,
    interrupted: bool,
    state: State,
    raw: Words,
}
impl Encounter {
    pub(super) fn read(raw: Words) -> Check<Self> {
        let mut r = Reader(&raw);
        let decisions = r.count()?;
        if !matches!(decisions, 2 | 4) {
            return Err(Failure::Format);
        }
        let mut minutes = minutes::Minutes::default();
        for _ in 0..decisions {
            minutes.append(r.block()?)?;
        }
        let start = r;
        r.block()?;
        r.block()?;
        let state = State::read(start.prefix(r)?)?;
        let group = r.take(10)?;
        let time = r.take(9)?;
        if group[0] != 1 || time[0] < group[3] || time[0] > group[3].saturating_add(30) {
            return Err(Failure::Format);
        }
        minutes.check(&time[2..4])?;
        let external = r.table(5)?;
        let interrupted = !external.is_empty();
        if interrupted && (external.len() != 5 || external[2] != 1) {
            return Err(Failure::Format);
        }
        if !r.table(5)?.is_empty() {
            return Err(Failure::Format);
        }
        r.close()?;
        Ok(Self {
            at: time[0],
            news: time[3],
            decisions,
            minutes,
            interrupted,
            state,
            raw,
        })
    }
    pub(super) fn verify(&self, correction: bool, urgent: bool) -> Check<()> {
        let required = if correction { 4 } else { 2 };
        if self.decisions != required || self.interrupted != urgent {
            return Err(Failure::Format);
        }
        Ok(())
    }
    /// All world facts recorded in this encounter.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.minutes.facts
    }
    /// All private deliveries, in device publication order.
    #[must_use]
    pub fn notices(&self) -> &[Notice] {
        &self.minutes.notices
    }
    /// True for the branch where an external interruption was applied.
    #[must_use]
    pub fn interrupted(&self) -> bool {
        self.interrupted
    }
    /// Confirmed character memories and world facts after this exchange.
    #[must_use]
    pub fn state(&self) -> &State {
        &self.state
    }
    /// Complete private `Confer` response, in device order.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.raw
    }
}
