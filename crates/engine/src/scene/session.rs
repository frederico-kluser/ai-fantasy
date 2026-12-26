//! Only confirmed output constructs a session. Archived states are
//! untrusted until replay has reconstructed their complete history.
use super::{
    Check, Draw, Failure, MAX_STEPS, MAX_WORDS, Step, Words, bound, record,
    wire::{self, Reader},
};
use std::sync::Arc;

const PAGE: usize = 32768;
const TABLES: [(usize, usize); 10] = [
    (17, 512),
    (12, 2048),
    (8, 1024),
    (8, 128),
    (3, 128),
    (4, 8),
    (2, 800),
    (8, 96),
    (4, 128),
    (5, 80),
];

pub(super) fn cast(r: &mut Reader<'_>) -> Check<u8> {
    let mask = u8::try_from(r.word()?).map_err(|_| Failure::Format)?;
    if r.table(287)?.len() != mask.count_ones() as usize * 287 {
        return Err(Failure::Format);
    }
    for (width, limit) in TABLES {
        bound(r.table(width)?.len(), width * limit)?;
    }
    Ok(mask)
}

fn active(data: &[u32]) -> Check<(u32, u8)> {
    let mut r = Reader(data);
    r.take(2)?;
    r.table(1)?;
    r.take(11)?;
    let tick = r.take(12)?[1];
    if r.word()? != 1 {
        return Err(Failure::Format);
    }
    r.take(34)?;
    r.table(4)?;
    let mask = cast(&mut r)?;
    r.close()?;
    Ok((tick, mask))
}

/// The full private cut, shared by subsequent requests. Contains all
/// knowledge, including information hidden from individual characters.
#[derive(Clone, PartialEq, Eq)]
pub struct State {
    data: Words,
    tick: u32,
    present: u8,
    absent: u8,
}

impl State {
    pub(super) fn read(data: &[u32]) -> Check<Self> {
        let mut r = Reader(data);
        let current = r.block()?;
        let other = r.block()?;
        r.close()?;
        bound(current.len(), PAGE)?;
        bound(other.len(), PAGE)?;
        let (tick, present) = active(current)?;
        let mut extra = Reader(other);
        let absent = if other.is_empty() {
            0
        } else {
            cast(&mut extra)?
        };
        extra.close()?;
        if present & absent != 0 {
            return Err(Failure::Format);
        }
        Ok(Self {
            data: data.into(),
            tick,
            present,
            absent,
        })
    }
    /// Completed logical ticks of this scene.
    #[must_use]
    pub fn tick(&self) -> u32 {
        self.tick
    }
    /// Bit mask of active character IDs.
    #[must_use]
    pub fn present(&self) -> u8 {
        self.present
    }
    /// Bit mask of character IDs retained outside this scene.
    #[must_use]
    pub fn absent(&self) -> u8 {
        self.absent
    }
    /// Private packet for trusted consumers of the native format.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.data
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Log {
    pub recipe: Words,
    pub opening: Words,
    pub steps: Arc<[Step]>,
}

impl Log {
    pub fn words(&self) -> usize {
        self.recipe.len() + self.opening.len() + self.steps.iter().map(Step::size).sum::<usize>()
    }
    pub fn open(recipe: Words, r: &mut Reader<'_>) -> Check<Self> {
        let start = *r;
        record::read_draws(r)?;
        r.take(2)?;
        Ok(Self {
            recipe,
            opening: start.prefix(*r)?.into(),
            steps: Arc::from([]),
        })
    }
    pub fn append(&self, new: Vec<Step>) -> Check<Self> {
        bound(self.steps.len() + new.len(), MAX_STEPS)?;
        let mut steps = Vec::with_capacity(self.steps.len() + new.len());
        steps.extend_from_slice(&self.steps);
        steps.extend(new);
        Ok(Self {
            steps: steps.into(),
            ..self.clone()
        })
    }
}

/// An immutable scene, including the ordered commands and accepted records.
/// Debug output deliberately omits its private contents.
#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    pub(super) log: Log,
    pub(super) state: State,
}
impl Session {
    pub(super) fn confirmed(log: Log, state: State) -> Check<Self> {
        bound(log.words() + state.words().len() + 16, MAX_WORDS)?;
        Ok(Self { log, state })
    }
    /// Ordered generation and opening draws.
    pub fn opening_draws(&self) -> impl ExactSizeIterator<Item = Draw<'_>> {
        let data = &self.log.opening;
        record::draws(&data[1..data.len() - 2])
    }
    /// Device checksum of the scene at step zero.
    #[must_use]
    pub fn opening_marker(&self) -> u64 {
        wire::marker(&self.log.opening)
    }
    /// Accepted actions, including requests that did not advance time.
    #[must_use]
    pub fn len(&self) -> usize {
        self.log.steps.len()
    }
    /// True at the opening.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.log.steps.is_empty()
    }
    /// Look up a one-based step. Creation is step zero.
    #[must_use]
    pub fn step(&self, n: usize) -> Option<&Step> {
        self.log.steps.get(n.checked_sub(1)?)
    }
    /// All steps in publication order.
    pub fn steps(&self) -> impl ExactSizeIterator<Item = &Step> {
        self.log.steps.iter()
    }
    /// The complete private snapshot.
    #[must_use]
    pub fn state(&self) -> &State {
        &self.state
    }
}
