//! Memory probe. A priced sequence of reservations and its host oracle.
//!
//! Buffers, phases and sizes come from the same plan that the supervisor
//! prices, so the driver has no second list of reservations to keep in step.

pub(crate) mod arena;
pub(crate) mod capacity;
pub(crate) mod publication;

use super::{Difference, Invalid, Progress};
use hermeneutic_memory::probe::{FACT, READINGS, plan};
use hermeneutic_memory::{Layout, Limits, Price, layout};
use hermeneutic_schema::batch::CANARY;
use hermeneutic_schema::memory::{self as wire, Operation};

pub use hermeneutic_memory::probe::PHASES;
pub(crate) use hermeneutic_memory::probe::{INDEX, NEXT, PUBLISHED, QUEUE, ROOT, SCRATCH};

/// Buffers besides the root, addressed by their position in the plan.
pub(crate) const SLOTS: usize = QUEUE + 1;

/// Tag, epoch and level of one row.
type Fact = (u8, u64, u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scenario {
    Buffers { reader: bool },
    Arenas,
    Publication,
    Capacity(capacity::Request),
}

/// A validated request. It never carries an address or a size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Probe {
    pub(super) rows: u32,
    pub(super) block: u32,
    scenario: Scenario,
}

/// Free device bytes and resident bytes of the worker, read by the worker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// Free bytes just before the first reservation.
    pub before: u64,
    /// Free bytes in each phase, with its buffers still alive.
    pub phases: [u64; PHASES.len()],
    /// Resident bytes before the first reservation and in each phase.
    pub resident: [u64; PHASES.len() + 1],
    /// Free bytes after the last release, in the same context.
    pub after: u64,
}

impl Trace {
    pub(crate) const BYTES: usize = 8 * READINGS as usize;

    fn words(&mut self) -> impl Iterator<Item = &mut u64> {
        std::iter::once(&mut self.before)
            .chain(&mut self.phases)
            .chain(&mut self.resident)
            .chain(std::iter::once(&mut self.after))
    }

    pub(crate) fn store(mut self, reply: &mut [u8]) {
        for (word, bytes) in self.words().zip(reply.as_chunks_mut::<8>().0) {
            *bytes = word.to_le_bytes();
        }
    }

    fn read(reply: &[u8]) -> Self {
        let mut trace = Self::default();
        for (word, bytes) in trace.words().zip(reply.as_chunks::<8>().0) {
            *word = u64::from_le_bytes(*bytes);
        }
        trace
    }

    /// Bytes that disappeared from the adapter since the first reading.
    #[must_use]
    pub fn cost(&self, phase: usize) -> u64 {
        self.before.saturating_sub(self.phases[phase])
    }
}

impl Probe {
    /// Check the geometry and price every reservation, without a device.
    ///
    /// # Errors
    ///
    /// Reject an unsupported block, no rows or a peak above the probe ceiling.
    pub fn new(rows: u32, block: u32, reader: bool) -> Result<Self, Invalid> {
        Self::checked(rows, block, Scenario::Buffers { reader })
    }

    fn checked(rows: u32, block: u32, scenario: Scenario) -> Result<Self, Invalid> {
        if !matches!(block, 64 | 128 | 256) {
            return Err(Invalid::Block);
        }
        let probe = Self {
            rows,
            block,
            scenario,
        };
        let peak = probe.price()?.peak().device;
        if rows == 0 || peak > Limits::PROBE.buffers {
            return Err(Invalid::Count);
        }
        Ok(probe)
    }

    /// Bytes of every field and phase, before any reservation.
    ///
    /// # Errors
    ///
    /// Reject more rows than the plan can describe.
    pub fn price(self) -> Result<Price, Invalid> {
        let plan = match self.scenario {
            Scenario::Buffers { reader } => plan(reader),
            Scenario::Arenas => hermeneutic_memory::probe::arena_plan(arena::WORDS as u64),
            Scenario::Capacity(_) => hermeneutic_memory::probe::capacity_plan(),
            Scenario::Publication => {
                hermeneutic_memory::probe::publication_plan(publication::STEPS as u64)
            }
        };
        plan.price(self.rows.into()).map_err(|_| Invalid::Count)
    }

    /// Launches needed by the request. The reader adds its own copy.
    #[must_use]
    pub fn launches(self) -> u32 {
        match self.scenario {
            Scenario::Buffers { reader } => 2 + u32::from(reader),
            Scenario::Arenas => 2 + arena::CYCLES,
            Scenario::Capacity(c) => 1 + u32::from(c.items <= c.limit),
            Scenario::Publication => publication::STEPS as u32,
        }
    }

    pub(super) fn steps(self) -> &'static [&'static str] {
        match self.scenario {
            Scenario::Buffers { .. } => &PHASES,
            Scenario::Arenas => &["transfer", "persistent", "temporary", "index", "step"],
            Scenario::Capacity(_) => &["count", "emit"],
            Scenario::Publication => &["publication"],
        }
    }

    pub(super) fn reader(self) -> bool {
        matches!(self.scenario, Scenario::Buffers { reader: true })
    }

    // The constructor already priced these rows. An empty layout would only
    // give sizes that every reservation refuses.
    fn facts(self) -> Layout {
        layout(&FACT, self.rows.into()).unwrap_or_default()
    }

    /// Exact extent of one buffer. Zero means that the request does not use it.
    pub(crate) fn bytes(self, slot: usize) -> usize {
        if self.capacity_job().is_some() {
            return if slot == ROOT { capacity::FRAME } else { 0 };
        }
        if self.is_publication() {
            return if slot == ROOT { publication::FRAME } else { 0 };
        }
        let rows = self.rows as usize;
        match slot {
            ROOT => 4 * wire::WORDS,
            INDEX => 4 * rows,
            SCRATCH => 8 * rows,
            QUEUE if !self.reader() => 0,
            PUBLISHED | NEXT | QUEUE => self.facts().bytes as usize,
            _ => 0,
        }
    }

    pub(super) fn size(self) -> usize {
        if self.is_publication() || self.capacity_job().is_some() {
            return Trace::BYTES + self.launches() as usize * self.bytes(ROOT);
        }
        Trace::BYTES
            + self.bytes(NEXT)
            + self.bytes(QUEUE)
            + if self.is_arena() { arena::EXTRA } else { 0 }
    }

    /// Compose the root record from live addresses. A released buffer has the
    /// address zero and none of its columns is offered to the kernel.
    pub(crate) fn record(
        self,
        operation: Operation,
        address: impl Fn(usize) -> u64,
    ) -> Result<[u32; wire::WORDS], i32> {
        let mut words = [0; wire::WORDS];
        let width = [wire::MAGIC, wire::VERSION, operation as u32];
        words[..3].copy_from_slice(&width);
        words[3..5].copy_from_slice(&[self.rows, self.block]);
        let facts = self.facts();
        for (column, slot) in [
            (wire::PUBLISHED, PUBLISHED),
            (wire::NEXT, NEXT),
            (wire::QUEUE, QUEUE),
        ] {
            for (i, span) in facts.spans.iter().enumerate() {
                let range = (span.offset, span.bytes);
                point(&mut words, column + i, address(slot), facts.bytes, range)?;
            }
        }
        for (column, slot) in [(wire::INDEX, INDEX), (wire::SCRATCH, SCRATCH)] {
            let bytes = self.bytes(slot) as u64;
            point(&mut words, column, address(slot), bytes, (0, bytes))?;
        }
        Ok(words)
    }

    /// Contents of the published revision, one dense array for each field.
    pub(crate) fn input(self) -> Vec<u8> {
        self.columns(published)
    }

    /// Reply of a device that did exactly what was asked.
    #[cfg(test)]
    pub(crate) fn answer(self, trace: Trace) -> Vec<u8> {
        let mut reply = vec![0; Trace::BYTES];
        trace.store(&mut reply);
        reply.extend(self.columns(|row| self.stepped(row)));
        if self.reader() {
            reply.extend(self.columns(published));
        }
        if self.is_arena() {
            self.arena_answer(&mut reply);
        }
        reply
    }

    fn columns(self, fact: impl Fn(u32) -> Fact) -> Vec<u8> {
        let facts = self.facts();
        let mut bytes = vec![CANARY; facts.bytes as usize];
        for row in 0..self.rows {
            for (at, value) in cells(&facts, row, fact(row)) {
                bytes[at..at + value.len()].copy_from_slice(value.bytes());
            }
        }
        bytes
    }

    // Same integers as the kernel, written from the description of the probe.
    fn stepped(self, row: u32) -> Fact {
        let source = self.rows - 1 - row;
        let (tag, epoch, level) = published(source);
        let mixed = epoch.rotate_left(13).wrapping_add(source.into());
        let (block, lane) = (row / self.block, row % self.block);
        let owner = u64::from(self.block) << 48 | u64::from(block) << 16 | u64::from(lane);
        (
            tag ^ (row as u8 & 0x7f),
            mixed ^ owner,
            level + u16::from(tag),
        )
    }

    /// Readings of the worker. They are evidence, not part of the contents.
    #[must_use]
    pub fn trace(self, reply: &[u8]) -> Trace {
        Trace::read(reply)
    }

    /// Compare the readings with the price and then every returned byte.
    ///
    /// Also require every planned launch. A shorter sequence proves nothing.
    pub(super) fn confirm(self, progress: &Progress, reply: &[u8]) -> Result<(), Difference> {
        if progress.program.launches != self.launches() {
            return Err(Difference::Completion);
        }
        self.verify(reply)?;
        if (self.is_publication() || self.capacity_job().is_some())
            && self.trace(reply).before != progress.free
        {
            return Err(Difference::Baseline);
        }
        Ok(())
    }

    /// # Errors
    ///
    /// Name the first phase above its price, a baseline that moved up or the
    /// first byte that differs. None of them can qualify the prediction.
    pub fn verify(self, reply: &[u8]) -> Result<(), Difference> {
        if reply.len() != self.size() {
            return Err(Difference::Size);
        }
        let trace = self.trace(reply);
        let price = self.price().map_err(|_| Difference::Size)?;
        let above = |(i, cost): (usize, &hermeneutic_memory::Cost)| trace.cost(i) > cost.device;
        if let Some(phase) = price.phases.iter().enumerate().position(above) {
            return Err(Difference::Peak(phase));
        }
        // Memory released by someone else hides the same amount of our own.
        if trace.after > trace.before {
            return Err(Difference::Baseline);
        }
        if self.is_publication() {
            return self.verify_publication(trace, &reply[Trace::BYTES..]);
        }
        if let Some(request) = self.capacity_job() {
            return request.verify(self.block, trace, &reply[Trace::BYTES..]);
        }
        self.verify_columns(reply)
    }

    fn verify_columns(self, reply: &[u8]) -> Result<(), Difference> {
        let (next, queue) = reply[Trace::BYTES..].split_at(self.bytes(NEXT));
        self.compare(next, Trace::BYTES, |row| self.stepped(row))?;
        if self.is_arena() {
            return self.verify_arena(queue, Trace::BYTES + next.len());
        }
        if self.reader() {
            self.compare(queue, Trace::BYTES + next.len(), published)?;
        }
        Ok(())
    }

    /// Check only the next revision for adapters with a separate telemetry format.
    #[cfg(any(test, target_os = "macos"))]
    pub(crate) fn verify_next(self, bytes: &[u8]) -> Result<(), Difference> {
        if bytes.len() != self.bytes(NEXT) {
            return Err(Difference::Size);
        }
        self.compare(bytes, 0, |row| self.stepped(row))
    }

    /// Verify a mapped source or reader queue without duplicating its contents.
    #[cfg(target_os = "macos")]
    pub(crate) fn verify_published(self, bytes: &[u8]) -> Result<(), Difference> {
        if bytes.len() != self.bytes(PUBLISHED) {
            return Err(Difference::Size);
        }
        self.compare(bytes, 0, published)
    }

    fn compare(
        self,
        bytes: &[u8],
        base: usize,
        fact: impl Fn(u32) -> Fact,
    ) -> Result<(), Difference> {
        let facts = self.facts();
        for row in 0..self.rows {
            for (at, value) in cells(&facts, row, fact(row)) {
                if bytes[at..at + value.len()] != *value.bytes() {
                    return Err(Difference::Field(base + at));
                }
            }
        }
        let mut end = 0;
        for span in &facts.spans {
            untouched(bytes, end..span.offset as usize, base)?;
            end = (span.offset + span.bytes) as usize;
        }
        untouched(bytes, end..bytes.len(), base)
    }
}

/// Initial revision, distinct in every field and row. The high bit of the tag
/// and of the level stays clear, so neither equals the fill of a new buffer.
fn published(row: u32) -> Fact {
    let seed = (u64::from(row) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let level = (seed >> 24) as u16 & 0x3fff;
    ((seed >> 40) as u8 & 0x7f, seed.rotate_left(32), level)
}

/// One element, kept in its little-endian form without a heap allocation.
struct Cell {
    bytes: [u8; 8],
    width: usize,
}

impl Cell {
    fn of(value: u64, width: usize) -> Self {
        Self {
            bytes: value.to_le_bytes(),
            width,
        }
    }
    fn len(&self) -> usize {
        self.width
    }
    fn bytes(&self) -> &[u8] {
        &self.bytes[..self.width]
    }
}

/// Position and value of the three elements of a row.
fn cells(
    facts: &Layout,
    row: u32,
    (tag, epoch, level): Fact,
) -> impl Iterator<Item = (usize, Cell)> {
    let values = [(tag.into(), 1), (epoch, 8), (level.into(), 2)];
    facts
        .spans
        .iter()
        .zip(values)
        .map(move |(span, (value, width))| {
            let at = span.offset as usize + row as usize * width;
            (at, Cell::of(value, width))
        })
}

fn untouched(bytes: &[u8], gap: std::ops::Range<usize>, base: usize) -> Result<(), Difference> {
    let start = base + gap.start;
    match bytes[gap].iter().position(|b| *b != CANARY) {
        Some(at) => Err(Difference::Gap(start + at)),
        None => Ok(()),
    }
}

// The caller authorized the entire live extent. Each field stays within it.
fn point(
    words: &mut [u32; wire::WORDS],
    column: usize,
    base: u64,
    extent: u64,
    (offset, bytes): (u64, u64),
) -> Result<(), i32> {
    if base == 0 {
        return Ok(());
    }
    if bytes == 0 || offset.checked_add(bytes).ok_or(-1)? > extent {
        return Err(-1);
    }
    base.checked_add(extent).ok_or(-1)?;
    let address = base.checked_add(offset).ok_or(-1)?;
    let at = wire::HEADER + 2 * column;
    words[at] = address as u32;
    words[at + 1] = (address >> 32) as u32;
    Ok(())
}
