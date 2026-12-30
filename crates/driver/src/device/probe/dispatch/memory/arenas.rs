//! A fixed diagnostic with a single outstanding launch. Only a successful
//! event AND stream confirmation release the workspace for the next step.

use super::{Output, Slots, Transfer, Walk, at, collect};
use crate::device::link::{Fault, Stage};
use crate::device::probe::memory::{
    Trace,
    arena::{CYCLES, RING_WORDS, WORDS, snapshot},
};
use crate::device::probe::{Job, Probe};
use hermeneutic_memory::{
    arena::{Arena, Class, Error, Handle, Slice},
    probe::PAGE,
};
use hermeneutic_schema::memory;
use std::num::NonZeroU64;

pub(crate) trait Pages: Slots {
    fn bind_transfer(&self, layout: &Layout) -> Result<(), i32>;
    fn persistent(&mut self, layout: &Layout) -> Result<(), i32>;
    fn temporary(&mut self, layout: &Layout) -> Result<(), i32>;
    fn initial(&mut self, layout: &Layout, input: &[u8]) -> Result<(), i32>;
    fn prepare(&mut self, layout: &Layout, scratch: Option<&Slice>) -> Result<(), i32>;
    fn reuse(&self, layout: &Layout, key: &Handle) -> Result<(), i32>;
    fn denied(&self, layout: &Layout, old: &Handle, reason: Error) -> Result<(), i32>;
    fn copy_pages(&mut self, layout: &Layout, next: &mut [u8], page: &mut [u8]) -> Result<(), i32>;
    fn transfers(
        &mut self,
        layout: &Layout,
        revisions: &[[u8; 16]; 2],
    ) -> Result<[u64; RING_WORDS], i32>;
    fn allocations(&self) -> u64;
}

// These claims live until the last readback. Their offsets are never
// physical addresses. The remaining temporary slot cycles through events.
pub(crate) struct Layout {
    pub persistent: Arena<3>,
    pub transfer: Arena<1>,
    pub temporary: Arena<5>,
    pub root: Slice,
    pub published: Slice,
    pub next: Slice,
    pub index: Slice,
    pub guards: [Slice; 4],
}

struct Trial {
    layout: Layout,
    ledger: [u64; WORDS - RING_WORDS],
}

fn prefix(bytes: &[u8]) -> Result<[u8; 16], Fault> {
    bytes.first_chunk().copied().ok_or_else(invalid)
}

fn invalid() -> Fault {
    Fault::at(Stage::Protocol, -1)
}

fn take<const N: usize>(map: &mut Arena<N>, len: u64, align: u64) -> Result<Slice, Fault> {
    map.reserve(len, align).map_err(|_| invalid())
}

impl Trial {
    fn new() -> Result<(Self, Slice), Fault> {
        let mut persistent = Arena::<3>::new(Class::Persistent, PAGE);
        let mut transfer = Arena::<1>::new(Class::Transfer, PAGE);
        // The last replacement exercises actual exhaustion without wrapping.
        let start = NonZeroU64::new(u64::MAX - u64::from(CYCLES)).ok_or_else(invalid)?;
        let mut temporary = Arena::<5>::with_generation(Class::Temporary, PAGE, start);
        let first = take(&mut temporary, 1, 1)?;
        let second = take(&mut temporary, 255, 8)?;
        let third = take(&mut temporary, 257, 256)?;
        let scratch = take(&mut temporary, 8, 8)?;
        let last = take(&mut temporary, PAGE - 784, 1)?;
        let layout = Layout {
            root: take(&mut transfer, 112, 8)?,
            published: take(&mut persistent, 24, 8)?,
            next: take(&mut persistent, 24, 8)?,
            index: take(&mut persistent, 4, 4)?,
            guards: [first, second, third, last],
            persistent,
            transfer,
            temporary,
        };
        let mut ledger = [0; WORDS - RING_WORDS];
        ledger[..4].copy_from_slice(&snapshot(layout.persistent.usage()));
        ledger[4..8].copy_from_slice(&snapshot(layout.transfer.usage()));
        ledger[16] = scratch.handle().slot() as u64;
        ledger[17] = scratch.offset();
        ledger[18] = scratch.handle().generation();
        Ok((Self { layout, ledger }, scratch))
    }

    fn pending(&mut self, engine: &impl Pages, slice: Slice, event: u64) -> Result<Handle, Fault> {
        if slice.offset() != 776 {
            return Err(invalid());
        }
        let key = slice.handle();
        let map = &mut self.layout.temporary;
        map.retire(slice, event).map_err(|_| invalid())?;
        let full = map.usage();
        if !matches!(map.reserve(1, 1), Err(Error::Full)) || map.usage() != full {
            return Err(invalid());
        }
        engine
            .denied(&self.layout, &key, Error::Waiting)
            .map_err(at(Stage::Protocol))?;
        self.ledger[8..12].copy_from_slice(&snapshot(full));
        Ok(key)
    }

    fn replacement(&mut self, engine: &impl Pages, old: &Handle) -> Result<Slice, Fault> {
        let scratch = take(&mut self.layout.temporary, 8, 8)?;
        let key = scratch.handle();
        if key.slot() != old.slot() || old.generation().checked_add(1) != Some(key.generation()) {
            return Err(invalid());
        }
        engine
            .reuse(&self.layout, &key)
            .map_err(at(Stage::Protocol))?;
        engine
            .denied(&self.layout, old, Error::Stale)
            .map_err(at(Stage::Protocol))?;
        self.ledger[20] += 1;
        Ok(scratch)
    }

    fn steps(
        &mut self,
        transfer: &mut Transfer<'_, impl Pages>,
        job: Job,
        mut old: Handle,
    ) -> Result<(), Fault> {
        self.ledger[22] = transfer.engine.allocations();
        for event in 1..=u64::from(CYCLES) {
            // Reusing the command requires a fresh grant for the identical
            // range. No allocation, upload or rebind inside this loop.
            let scratch = self.replacement(transfer.engine, &old)?;
            let current = self.pending(transfer.engine, scratch, event)?;
            transfer.timed(job)?;
            // A late attempt must still fail after the GPU has written B.
            transfer
                .engine
                .denied(&self.layout, &old, Error::Stale)
                .map_err(at(Stage::Protocol))?;
            self.layout.temporary.complete(event);
            old = current;
        }
        self.ledger[23] = transfer.engine.allocations();
        transfer
            .engine
            .denied(&self.layout, &old, Error::Stale)
            .map_err(at(Stage::Protocol))?;
        let map = &mut self.layout.temporary;
        if !matches!(map.reserve(8, 8), Err(Error::Slots)) {
            return Err(invalid());
        }
        self.ledger[19] = old.generation();
        self.ledger[21] = 1;
        self.ledger[12..16].copy_from_slice(&snapshot(map.usage()));
        Ok(())
    }
}

impl<E: Pages, P: FnMut() -> bool> Walk<'_, E, P> {
    fn upload_pages(&mut self, layout: &Layout) -> Result<[u8; 16], Fault> {
        let input = self.probe.input();
        self.trace.resident[0] = self.resident()?;
        let root = [0; 4 * memory::WORDS];
        self.transfer.allocate(root.len())?;
        self.transfer
            .engine
            .bind_transfer(layout)
            .map_err(at(Stage::Allocate))?;
        self.transfer.initialize(&root)?;
        self.trace.before = self.transfer.progress.free;
        self.grant()?;
        self.transfer.pending = true;
        self.transfer
            .engine
            .persistent(layout)
            .map_err(at(Stage::Allocate))?;
        self.grant()?;
        self.transfer
            .engine
            .temporary(layout)
            .map_err(at(Stage::Allocate))?;
        self.transfer
            .engine
            .initial(layout, &input)
            .map_err(at(Stage::Upload))?;
        self.fence()?;
        self.observe(0)?;
        prefix(&input)
    }

    fn prepare(&mut self, layout: &Layout, scratch: Option<&Slice>) -> Result<(), Fault> {
        self.grant()?;
        self.transfer.pending = true;
        self.transfer
            .engine
            .prepare(layout, scratch)
            .map_err(at(Stage::Upload))?;
        self.fence()
    }

    fn run_pages(&mut self) -> Result<Vec<u8>, Fault> {
        let job = Job::Memory(self.probe);
        self.grant()?;
        let (mut trial, scratch) = Trial::new()?;
        let published = self.upload_pages(&trial.layout)?;
        self.prepare(&trial.layout, None)?;
        self.transfer.timed(job)?;
        self.observe(1)?;
        self.prepare(&trial.layout, Some(&scratch))?;
        let first = trial.pending(self.transfer.engine, scratch, 0)?;
        self.transfer.timed(job)?;
        trial.layout.temporary.complete(0);
        self.observe(2)?;
        trial.steps(&mut self.transfer, job, first)?;
        self.observe(3)?;
        self.download_pages(&trial, published, job.size())
    }

    fn download_pages(
        &mut self,
        trial: &Trial,
        published: [u8; 16],
        size: usize,
    ) -> Result<Vec<u8>, Fault> {
        let mut reply = vec![0; size];
        let (next, rest) = reply[Trace::BYTES..].split_at_mut(trial.layout.next.bytes() as usize);
        let (page, tail) = rest.split_at_mut(PAGE as usize);
        self.transfer
            .engine
            .copy_pages(&trial.layout, next, page)
            .map_err(at(Stage::Download))?;
        self.transfer.pending = true;
        let ring = self
            .transfer
            .engine
            .transfers(&trial.layout, &[published, prefix(next)?])
            .map_err(at(Stage::Download))?;
        self.transfer.pending = false;
        let (report, arena) = tail.split_at_mut(8 * RING_WORDS);
        report.copy_from_slice(ring.map(u64::to_le_bytes).as_flattened());
        arena.copy_from_slice(trial.ledger.map(u64::to_le_bytes).as_flattened());
        self.observe(4)?;
        Ok(reply)
    }
}

pub(crate) fn arenas(
    engine: &mut impl Pages,
    probe: Probe,
    permit: impl FnMut() -> bool,
) -> Result<Output, Fault> {
    if !probe.is_arena() {
        return Err(invalid());
    }
    collect(engine, probe, permit, |walk| walk.run_pages())
}
