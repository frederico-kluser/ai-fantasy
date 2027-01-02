//! Private whole-world checkpoints for the day-fifteen paid visit.
//!
//! Only the trusted coordinator retains this object and its exported bytes.
//! Expose the pending walk and approved notices to the game. Reopening
//! reruns the same market recipe and all accepted physical inputs on the GPU.
//! The coordinator assigns unique branch IDs and a new profile ID whenever
//! its recipe, calibrated data or receipt format changes.
use crate::{
    LocalGpu,
    clock::Resolution,
    delegation::{self, Control, Origin},
    futures::{Census, Market, Month, Order},
    game::{
        ActionKey, PendingWalk, WalkOutcome, WalkReply,
        session::{Audience, Condition, Cursor, Focus, Message, Session},
    },
    pickup::{Entry, Stage, Status},
    prices::Prices,
    recall::{HistoryError, PersonalHistory},
    society::SocietyError,
    staging::Viewer,
};
use std::{
    io::{self, Read},
    sync::Arc,
};

mod payment;
mod storage;
#[cfg(test)]
mod tests;
pub(crate) mod wire;

/// Upper bound of one complete generation, including integrity fields.
pub const LIMIT: usize = 16 * 1024 * 1024;

// Keep room for the largest 300-person census, its continuation,
// both private cuts and the complete physical journal.
const MARKET_LIMIT: usize = LIMIT - 4 * 1024 * 1024;

/// A rejected generation or operation never replaces a confirmed cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Missing, damaged, oversized or noncanonical frame.
    Format,
    /// Incompatible device rules or application profile.
    Rules,
    /// Receipts or replay results differ from the source.
    Mismatch,
    /// Physical resolution or projection failed.
    Device(SocietyError),
    /// A private history could not be confirmed.
    History(HistoryError),
    /// A storage operation failed.
    Io(io::ErrorKind),
}

impl From<SocietyError> for Error {
    fn from(value: SocietyError) -> Self {
        Self::Device(value)
    }
}
impl From<HistoryError> for Error {
    fn from(value: HistoryError) -> Self {
        Self::History(value)
    }
}
impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value.kind())
    }
}

type Result<T> = std::result::Result<T, Error>;

/// Trusted output of a fresh run of the market and paid visit recipe.
pub struct Purchase<'a> {
    /// Market summary confirmed by the census.
    pub market: Market,
    /// Ordered social receipts, starting with day three, the visit prefix
    /// and the full market transcript. Include any later market records here.
    pub records: Vec<Vec<u8>>,
    /// Service and homecoming authorizations in the physical clock.
    pub grants: [Resolution; 2],
    /// Paid lot, synchronized clock, map and delegated action key.
    pub origin: Origin<'a>,
    /// Realized purchase terms with the payment receipt.
    pub prices: &'a Prices,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    Fork(u32),
    Answer(WalkReply),
    Finish,
}

struct Root {
    profile: u64,
    census: Census,
    market: Vec<u8>,
    prices: Vec<u8>,
    lives: Vec<u8>,
}

/// Independent private candidate. The census is available for recipe replay
/// before the entire candidate is admitted by [Self::resume].
pub struct Archive<'a> {
    gpu: &'a LocalGpu,
    block: u32,
    profile: u64,
    bytes: Vec<u8>,
    steps: Vec<Step>,
    census: Census,
}

/// A full private generation. Keep its contents and receipts out of game logs.
pub struct World<'a> {
    gpu: &'a LocalGpu,
    block: u32,
    root: Arc<Root>,
    lives: [PersonalHistory; 2],
    scene: Session<'a>,
    steps: Vec<Step>,
    finished: Option<(delegation::Session<'a>, Month)>,
}

fn pause<'a>(gpu: &'a LocalGpu, o: Origin<'a>, block: u32) -> Result<Session<'a>> {
    let focus = Focus {
        player: o.from,
        active: Some(o.from),
    };
    let audience = Audience {
        viewer: Viewer::Presenter,
        focus,
    };
    let mut scene = Session::pickup(gpu, o, audience, block)?;
    let request = scene.connect().pending().ok_or(Error::Mismatch)?;
    let at = u32::try_from(request.expected_arrival()).map_err(|_| Error::Format)?;
    let cut = scene.advance(at, Condition::Arrival)?;
    if request.key() != o.key
        || cut.at != at
        || cut.reason != delegation::Reason::Awaiting
        || scene.connect().pending() != Some(request)
    {
        return Err(Error::Mismatch);
    }
    Ok(scene)
}

impl<'a> World<'a> {
    /// Start the approved session and pause just before arrival.
    ///
    /// # Errors
    /// Rejects an unbound visit, failed private receipt or unusable request.
    pub fn start(
        gpu: &'a LocalGpu,
        profile: u64,
        census: Census,
        p: Purchase<'a>,
        block: u32,
    ) -> Result<Self> {
        let market = p.confirm(profile, &census)?;
        let lives = p.histories(gpu, block)?;
        let root = Root {
            profile,
            census,
            market,
            prices: p.prices.save(),
            lives: storage::histories(&lives)?,
        };
        let scene = pause(gpu, p.origin, block)?;
        let world = Self {
            gpu,
            block,
            root: Arc::new(root),
            lives,
            scene,
            steps: vec![],
            finished: None,
        };
        world.save()?;
        Ok(world)
    }

    /// Original census through the visit, unaffected by subsequent forks.
    #[must_use]
    pub fn census(&self) -> &Census {
        &self.root.census
    }

    /// Privileged physical frontier, including the follow-up once confirmed.
    #[must_use]
    pub fn walk(&self) -> &delegation::Session<'a> {
        match &self.finished {
            Some((walk, _)) => walk,
            None => self
                .scene
                .walk()
                .expect("world sessions always carry a walk"),
        }
    }

    /// Confirmed personal histories, buyer first, then seller.
    #[must_use]
    pub fn histories(&self) -> &[PersonalHistory; 2] {
        &self.lives
    }

    /// Closed month if the full continuation has succeeded.
    #[must_use]
    pub fn month(&self) -> Option<&Month> {
        self.finished.as_ref().map(|(_, month)| month)
    }

    /// Physical request cleared for the game, if outstanding.
    #[must_use]
    pub fn pending(&self) -> Option<PendingWalk> {
        self.walk().pending()
    }

    /// Reconnect to the immutable presentation stream.
    ///
    /// # Errors
    /// Rejects foreign cursors, including those of the parent branch.
    pub fn since(&mut self, cursor: Option<Cursor>) -> Result<Option<Message>> {
        Ok(self.scene.connect().since(cursor)?.cloned())
    }

    /// Fork all outstanding histories and the physical request at the same cut.
    ///
    /// # Errors
    /// Rejects an old branch, a closed request or failed device replay.
    pub fn fork(&self, branch: u32) -> Result<Self> {
        wire::capacity(&self.steps)?;
        let current = self.pending().ok_or(Error::Mismatch)?.key();
        if u64::from(branch) <= current.branch {
            return Err(Error::Mismatch);
        }
        let scene = self.scene.fork(branch.into())?;
        let fork = |life: &PersonalHistory| {
            life.fork(
                self.gpu,
                branch,
                life.book().journal().revision(),
                self.block,
            )
        };
        let lives = [fork(&self.lives[0])?, fork(&self.lives[1])?];
        let mut steps = self.steps.clone();
        steps.push(Step::Fork(branch));
        Ok(Self {
            gpu: self.gpu,
            block: self.block,
            root: self.root.clone(),
            lives,
            scene,
            steps,
            finished: None,
        })
    }

    /// Validate the report against the issued action. Exact duplicates
    /// return the original notice without creating a second posting.
    ///
    /// # Errors
    /// Rejects conflicting, stale or foreign reports and device failures.
    pub fn answer(&mut self, report: WalkReply) -> Result<Message> {
        let first = self.walk().receipt().is_none();
        let notice = self.scene.connect().report(report)?.clone();
        if first {
            self.steps.push(Step::Answer(report));
        }
        Ok(notice)
    }

    /// Commit the physical follow-up and all remaining days as a unit.
    ///
    /// # Errors
    /// Rejects a missing or unsupported receipt, a second close, and failed
    /// submissions without consuming the existing attempt.
    pub fn finish(&mut self, order: Order) -> Result<()> {
        if self.finished.is_some() {
            return Err(Error::Mismatch);
        }
        let mut walk = self.walk().clone();
        walk.follow(self.gpu, self.block)?;
        let month = self
            .census()
            .after_pickup(self.gpu, &walk, order, self.block)?;
        self.finished = Some((walk, month));
        self.steps.push(Step::Finish);
        Ok(())
    }
}
