//! One month of a fixed village crisis, replayed on the local device.
//! The coordinator retains immutable daily snapshots. An observer can be
//! given a detached [Witness], never the private archive or a full [Cut].
use crate::{
    LocalGpu,
    clock::{Clock, Tick},
    encounter::{Encounter, EncounterError, Witness},
    journal::{Command, Journal, JournalError},
    production::{ProductionError, Worker, Workshop},
    resident::{Resident, ResidentError},
    trade::{CreditReview, Sale, TradeError},
    world_map::{ImportError, Occupation, RouteError, WorldMap},
};
use std::sync::Arc;

mod scenario;
mod storage;
#[cfg(test)]
mod tests;

const DAY: u64 = 86400;
const LAST: u32 = 30;

/// An unsuccessful operation preserves the entire previous chronicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChronicleError {
    /// Outside the recorded interval, a rewind or outside days 1 through 30.
    Day,
    /// Invalid or unsupported storage envelope.
    Format,
    /// Unexpected recipe, incomplete evidence or disagreement on replay.
    Mismatch,
    /// Clock or file failure.
    Journal(JournalError),
    /// Invalid map input.
    Map(ImportError),
    /// Occupation or planning failure.
    Route(RouteError),
    /// A batch of residents could not be advanced.
    Resident(ResidentError),
    /// The workshop could not close the shift.
    Production(ProductionError),
    /// Conversation refused or lost.
    Encounter(EncounterError),
    /// Invalid transaction or missing private reading.
    Trade(TradeError),
}

macro_rules! failure {
    ($variant:ident, $error:ty) => {
        impl From<$error> for ChronicleError {
            fn from(error: $error) -> Self {
                Self::$variant(error)
            }
        }
    };
}

failure!(Journal, JournalError);
failure!(Map, ImportError);
failure!(Route, RouteError);
failure!(Resident, ResidentError);
failure!(Production, ProductionError);
failure!(Encounter, EncounterError);
failure!(Trade, TradeError);

impl From<std::io::Error> for ChronicleError {
    fn from(error: std::io::Error) -> Self {
        Self::Journal(error.into())
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Frame {
    occupation: Occupation,
    people: Vec<Resident>,
    workshop: Workshop,
    worker: Worker,
    sale: Option<Sale>,
    question: Option<Encounter>,
}

#[derive(Default, Clone, PartialEq, Eq)]
struct DayLog {
    talk: Option<Encounter>,
    review: Option<CreditReview>,
}

/// One end-of-day record for the trusted coordinator only.
#[derive(Clone, PartialEq, Eq)]
pub struct Cut {
    frame: Frame,
    log: DayLog,
}

impl Cut {
    /// Private snapshots in stable resident ID order.
    #[must_use]
    pub fn residents(&self) -> &[Resident] {
        &self.frame.people
    }

    /// Station and worker balances at this cut.
    #[must_use]
    pub fn accounts(&self) -> (Workshop, Worker) {
        (self.frame.workshop, self.frame.worker)
    }

    /// Most recent version of the credit sale, if it has occurred.
    #[must_use]
    pub fn sale(&self) -> Option<Sale> {
        self.frame.sale
    }

    /// Authorized presentation of this day's turn, if any.
    #[must_use]
    pub fn encounter(&self) -> Option<&Encounter> {
        self.log.talk.as_ref()
    }

    /// Private credit response for the creditor's owner.
    #[must_use]
    pub fn credit(&self) -> Option<CreditReview> {
        self.log.review
    }
}

/// Private history and resumable event clock. Branches share immutable cuts
/// and own independent agendas. Day one closes 86,400 seconds after founding.
#[derive(Clone, PartialEq, Eq)]
pub struct Chronicle {
    journal: Journal,
    days: Vec<Arc<Cut>>,
}

impl std::fmt::Debug for Chronicle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chronicle")
            .field("day", &self.day())
            .finish_non_exhaustive()
    }
}

fn admitted(day: u32) -> Result<(), ChronicleError> {
    (1..=LAST)
        .contains(&day)
        .then_some(())
        .ok_or(ChronicleError::Day)
}

fn command(day: u32) -> Command {
    Command {
        until: u64::from(day) * DAY,
        events: Vec::new(),
    }
}

fn validate<'a>(
    day: u32,
    origin: &Clock,
    commands: impl ExactSizeIterator<Item = &'a Command>,
) -> Result<(), ChronicleError> {
    admitted(day)?;
    let expected = scenario::agenda(origin.seed);
    if commands.len() != day as usize
        || origin.now != expected.now
        || origin.cursor != expected.cursor
    {
        return Err(ChronicleError::Mismatch);
    }
    let mut events = expected.events;
    for (i, actual) in commands.enumerate() {
        let mut required = command(i as u32 + 1);
        required.events = std::mem::take(&mut events);
        if actual != &required {
            return Err(ChronicleError::Mismatch);
        }
    }
    Ok(())
}

fn record(
    gpu: &LocalGpu,
    block: u32,
    mut frame: Frame,
    tick: &Tick,
) -> Result<Arc<Cut>, ChronicleError> {
    let log = scenario::execute(gpu, block, &mut frame, tick)?;
    Ok(Arc::new(Cut { frame, log }))
}

impl Chronicle {
    /// Run the HCF1 crisis from its initial agenda through an inclusive day.
    ///
    /// # Errors
    /// Rejects days outside 1..=30 or a failed device operation.
    pub fn run(gpu: &LocalGpu, seed: u64, until: u32, block: u32) -> Result<Self, ChronicleError> {
        admitted(until)?;
        let frame = scenario::found(gpu, block)?;
        let journal = Journal::start(gpu, scenario::agenda(seed), DAY, block)?;
        let first = record(gpu, block, frame, journal.latest())?;
        let mut village = Self {
            journal,
            days: vec![first],
        };
        village.extend(gpu, until, block)?;
        Ok(village)
    }

    fn from_journal(gpu: &LocalGpu, journal: Journal, block: u32) -> Result<Self, ChronicleError> {
        let mut frame = scenario::found(gpu, block)?;
        let mut days = Vec::with_capacity(journal.revision());
        for receipt in journal.records() {
            let cut = record(gpu, block, frame, &receipt.tick)?;
            frame = cut.frame.clone();
            days.push(cut);
        }
        Ok(Self { journal, days })
    }

    fn extend(&mut self, gpu: &LocalGpu, until: u32, block: u32) -> Result<(), ChronicleError> {
        for day in (self.day() + 1)..=until {
            let frame = self.current().frame.clone();
            let tick = self.journal.advance(gpu, command(day), block)?;
            self.days.push(record(gpu, block, frame, tick)?);
        }
        Ok(())
    }

    /// Submit the remaining daily inputs, publishing the complete interval atomically.
    ///
    /// # Errors
    /// Rejects time reversal, a day past 30 or any failed device submission.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        until: u32,
        block: u32,
    ) -> Result<(), ChronicleError> {
        admitted(until)?;
        if until < self.day() {
            return Err(ChronicleError::Day);
        }
        let mut next = self.clone();
        next.extend(gpu, until, block)?;
        *self = next;
        Ok(())
    }

    /// Return an independent prefix with its own pending events and draw cursor.
    ///
    /// # Errors
    /// Day zero and days beyond the latest committed cut are unavailable.
    pub fn fork(&self, day: u32) -> Result<Self, ChronicleError> {
        let n = day as usize;
        let journal = self.journal.prefix(n).ok_or(ChronicleError::Day)?;
        let days = self.days.get(..n).ok_or(ChronicleError::Mismatch)?.to_vec();
        Ok(Self { journal, days })
    }

    /// Last complete day.
    #[must_use]
    pub fn day(&self) -> u32 {
        self.days.len() as u32
    }

    /// Number of residents confirmed by the occupation.
    #[must_use]
    pub fn population(&self) -> usize {
        self.current().residents().len()
    }

    /// Private end-of-day snapshot. No later state is reachable from the cut.
    #[must_use]
    pub fn on(&self, day: u32) -> Option<&Cut> {
        self.days.get(day.checked_sub(1)? as usize).map(Arc::as_ref)
    }

    /// Private end of the current branch.
    #[must_use]
    pub fn current(&self) -> &Cut {
        self.days
            .last()
            .expect("a chronicle starts with one confirmed cut")
    }

    /// Original agenda and receipts for this branch only.
    #[must_use]
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    /// Unchanged housing and initial food assignments for planning.
    #[must_use]
    pub fn occupation(&self) -> &Occupation {
        &self.current().frame.occupation
    }

    /// Get an already filtered copy of a specific day's turn by its exact key.
    /// No resident is simulated on first visit. The caller authorizes the reader.
    #[must_use]
    pub fn witness(&self, day: u32, place: u32, reader: u32) -> Option<Witness> {
        let turn = self.on(day)?.encounter()?;
        if turn.place != place {
            return None;
        }
        turn.witness(reader)
    }

    /// The immutable geography of this recipe.
    ///
    /// # Errors
    /// Reports a malformed scenario definition.
    pub fn map(&self) -> Result<WorldMap<'static>, ChronicleError> {
        scenario::map()
    }
}
