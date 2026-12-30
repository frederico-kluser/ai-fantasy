//! A fixed diagnostic with a single outstanding launch. Only a successful
//! event AND stream confirmation release the workspace for the next step.

use super::{Output, Slots, Transfer, Walk, at, collect};
use crate::device::link::{Fault, Stage};
use crate::device::probe::memory::{
    Trace,
    arena::{CYCLES, WORDS, snapshot},
};
use crate::device::probe::{Job, Probe};
use hermeneutic_memory::{
    arena::{Arena, Class, Error, Slice},
    probe::PAGE,
};
use hermeneutic_schema::memory;

pub(crate) trait Pages: Slots {
    fn persistent(&mut self, layout: &Layout) -> Result<(), i32>;
    fn temporary(&mut self, layout: &Layout) -> Result<(), i32>;
    fn initial(&mut self, layout: &Layout, input: &[u8]) -> Result<(), i32>;
    fn prepare(&mut self, layout: &Layout, scratch: Option<&Slice>) -> Result<(), i32>;
    fn copy_pages(&mut self, layout: &Layout, next: &mut [u8], page: &mut [u8]) -> Result<(), i32>;
    fn allocations(&self) -> u64;
}

// These claims live until the last readback. Their offsets are never
// physical addresses. The remaining temporary slot cycles through events.
pub(crate) struct Layout {
    pub root: Slice,
    pub published: Slice,
    pub next: Slice,
    pub index: Slice,
    pub guards: [Slice; 4],
}

struct Trial {
    layout: Layout,
    temporary: Arena<6>,
    ledger: [u64; WORDS],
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
        let mut temporary = Arena::<6>::new(Class::Temporary, PAGE);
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
        };
        let mut ledger = [0; WORDS];
        ledger[..4].copy_from_slice(&snapshot(persistent.usage()));
        ledger[4..8].copy_from_slice(&snapshot(transfer.usage()));
        Ok((
            Self {
                layout,
                temporary,
                ledger,
            },
            scratch,
        ))
    }

    fn pending(&mut self, slice: Slice, event: u64) -> Result<(), Fault> {
        if slice.offset() != 776 {
            return Err(invalid());
        }
        self.temporary.retire(slice, event).map_err(|_| invalid())?;
        let full = self.temporary.usage();
        if !matches!(self.temporary.reserve(1, 1), Err(Error::Full))
            || self.temporary.usage() != full
        {
            return Err(invalid());
        }
        self.ledger[8..12].copy_from_slice(&snapshot(full));
        Ok(())
    }

    fn steps(&mut self, transfer: &mut Transfer<'_, impl Pages>, job: Job) -> Result<(), Fault> {
        self.ledger[16] = transfer.engine.allocations();
        for event in 1..=u64::from(CYCLES) {
            // The command remains valid only if the identical range was
            // reacquired. No allocation, upload or rebind inside this loop.
            let scratch = take(&mut self.temporary, 8, 8)?;
            self.pending(scratch, event)?;
            transfer.timed(job)?;
            self.temporary.complete(event);
        }
        self.ledger[17] = transfer.engine.allocations();
        self.ledger[12..16].copy_from_slice(&snapshot(self.temporary.usage()));
        Ok(())
    }
}

impl<E: Pages, P: FnMut() -> bool> Walk<'_, E, P> {
    fn upload_pages(&mut self, layout: &Layout) -> Result<(), Fault> {
        let input = self.probe.input();
        self.trace.resident[0] = self.resident()?;
        self.transfer.open(&[0; 4 * memory::WORDS])?;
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
        self.observe(0)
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
        self.upload_pages(&trial.layout)?;
        self.prepare(&trial.layout, None)?;
        self.transfer.timed(job)?;
        self.observe(1)?;
        self.prepare(&trial.layout, Some(&scratch))?;
        trial.pending(scratch, 0)?;
        self.transfer.timed(job)?;
        trial.temporary.complete(0);
        self.observe(2)?;
        trial.steps(&mut self.transfer, job)?;
        self.observe(3)?;
        let mut reply = vec![0; job.size()];
        let (next, rest) = reply[Trace::BYTES..].split_at_mut(trial.layout.next.bytes() as usize);
        let (page, tail) = rest.split_at_mut(PAGE as usize);
        self.transfer
            .engine
            .copy_pages(&trial.layout, next, page)
            .map_err(at(Stage::Download))?;
        tail.copy_from_slice(trial.ledger.map(u64::to_le_bytes).as_flattened());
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
