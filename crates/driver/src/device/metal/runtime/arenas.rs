//! One-row arena exercise. Keep the same three data pages and queue from
//! upload through readback. Each completed command releases one scratch lease.
use super::super::worker::permit;
use super::{Error, PENDING, copies, ffi, submit};
use crate::device::probe::{
    Probe,
    memory::{
        PHASES,
        arena::{CYCLES, EXPECTED},
    },
};
use hermeneutic_memory::probe::PAGE;
use hermeneutic_schema::{batch::CANARY, memory::Operation};

mod layout;
#[cfg(test)]
mod tests;

const BYTES: u64 = 3 * PAGE;

fn require(valid: bool) -> Result<(), Error> {
    valid.then_some(()).ok_or(Error::Verification)
}

fn counts(before: u64, after: u64, launches: u32) -> Result<(), Error> {
    require([before, after] == [3, 3] && launches == CYCLES + 2)
}

fn sample(baseline: u64, current: u64, live: u64) -> Result<(), Error> {
    if live != BYTES || current.checked_sub(baseline).is_none_or(|n| n > BYTES) {
        return Err(Error::Budget);
    }
    Ok(())
}

fn paint(page: &mut [u8]) -> Result<(), Error> {
    require(page.len() == PAGE as usize)?;
    page[0] = 0x11;
    page[8..263].fill(0x22);
    page[512..769].fill(0x33);
    page[784..].fill(0x44);
    Ok(())
}

fn check_page(page: &[u8], width: u32) -> Result<(), Error> {
    let probe = Probe::arenas(width).map_err(|_| Error::Input)?;
    probe.verify_temporary(page, 0).map_err(|difference| {
        eprintln!("Metal arena temporary={difference:?}");
        Error::Verification
    })
}

fn transfer(page: &[u8], header: &[u8; 112]) -> Result<(), Error> {
    require(page.len() == PAGE as usize && page.starts_with(header))?;
    require(page[112..].iter().all(|&b| b == CANARY))
}

fn persistent(page: &[u8], probe: Probe, stepped: bool) -> Result<(), Error> {
    require(page.len() == PAGE as usize)?;
    probe
        .verify_published(&page[..24])
        .map_err(|_| Error::Verification)?;
    require(page[48..52] == [0; 4] && page[52..].iter().all(|&b| b == CANARY))?;
    if stepped {
        probe
            .verify_next(&page[24..48])
            .map_err(|_| Error::Verification)
    } else {
        require(page[24..48] == [CANARY; 24])
    }
}

fn page(device: &ffi::Device, grant: u32) -> Result<ffi::Buffer, Error> {
    permit(grant)?;
    let buffer = device.reserve(PAGE as usize)?;
    let allocated = buffer.allocated()?;
    eprintln!("Metal arena grant={grant} reserved={PAGE} allocated={allocated}");
    require(allocated == PAGE)?;
    Ok(buffer)
}

struct Trial<'a> {
    device: &'a ffi::Device,
    queue: &'a ffi::Queue,
    pipeline: &'a ffi::Pipeline,
    pending: &'a mut bool,
    pages: [ffi::Buffer; 3],
    baseline: u64,
    peak: u64,
    launches: u32,
}

impl Trial<'_> {
    fn layout(&self) -> Result<layout::Layout, Error> {
        let [root, data, workspace] = &self.pages;
        layout::Layout::new([root.address()?, data.address()?, workspace.address()?])
    }

    fn mapped(&mut self, i: usize) -> Result<&mut [u8], Error> {
        require(!*self.pending)?;
        // SAFETY: all CPU access is exclusive. Every prior command returned
        // terminal success before clearing pending. An error aborts the trial.
        unsafe { self.pages[i].contents() }
    }

    fn prepare(&mut self, op: Operation, width: u32) -> Result<[u8; 112], Error> {
        let header = ffi::arena_header(&self.pages, op, width)?;
        self.mapped(0)?[..112].copy_from_slice(&header);
        Ok(header)
    }

    fn observe(&mut self) -> Result<u64, Error> {
        let current = self.device.usage()?[0];
        let [root, data, workspace] = &self.pages;
        let live = root.allocated()? + data.allocated()? + workspace.allocated()?;
        sample(self.baseline, current, live)?;
        self.peak = self.peak.max(current);
        Ok(current)
    }

    fn phase(&mut self, i: usize) -> Result<(), Error> {
        permit(90 + i as u32)?;
        let current = self.observe()?;
        let name = PHASES[i];
        let delta = current - self.baseline;
        eprintln!("Metal phase={name} price={BYTES} live={BYTES} delta={delta} current={current}");
        Ok(())
    }

    fn launch(&mut self, op: Operation, grant: u32) -> Result<(), Error> {
        let _pool = ffi::Pool::open()?;
        let command = self
            .device
            .encode_arena(self.queue, self.pipeline, &self.pages, op)?;
        self.observe()?;
        submit(self.device, command, self.pending, grant)?;
        self.launches += 1;
        self.observe()?;
        Ok(())
    }

    fn index(&mut self, probe: Probe, width: u32) -> Result<(), Error> {
        self.mapped(1)?[..24].copy_from_slice(&probe.input());
        paint(self.mapped(2)?)?;
        let header = self.prepare(Operation::Index, width)?;
        self.phase(0)?;
        self.launch(Operation::Index, 6)?;
        transfer(self.mapped(0)?, &header)?;
        persistent(self.mapped(1)?, probe, false)?;
        self.phase(1)
    }

    fn advance(&mut self, map: &mut layout::Layout, event: u64, grant: u32) -> Result<(), Error> {
        map.begin(event)?;
        self.launch(Operation::Step, grant)?;
        map.complete(event)
    }

    fn execute(&mut self, width: u32) -> Result<[[u8; 16]; 2], Error> {
        let mut map = self.layout()?;
        let probe = Probe::arenas(width).map_err(|_| Error::Input)?;
        self.index(probe, width)?;
        let header = self.prepare(Operation::Step, width)?;
        self.advance(&mut map, 1, 7)?;
        persistent(self.mapped(1)?, probe, true)?;
        check_page(self.mapped(2)?, width)?;
        let before = self.device.allocations();
        for event in 2..=u64::from(CYCLES) + 1 {
            self.advance(&mut map, event, 8)?;
        }
        let after = self.device.allocations();
        counts(before, after, self.launches)?;
        self.phase(2)?;
        persistent(self.mapped(1)?, probe, true)?;
        self.phase(3)?;
        check_page(self.mapped(2)?, width)?;
        transfer(self.mapped(0)?, &header)?;
        self.phase(4)?;
        let pair = copies::prefixes(self.mapped(1)?)?;
        report(map.finish()?, before, after)?;
        eprintln!(
            "Metal arena launches={} peak={} samples={}",
            self.launches,
            self.peak,
            2 * self.launches + 5
        );
        Ok(pair)
    }
}

fn report(ledger: [u64; 22], before: u64, after: u64) -> Result<(), Error> {
    require(ledger == EXPECTED[..22])?;
    let phases = ["persistent", "transfer", "waiting", "completed"];
    for (name, [used, align, holes, free]) in phases.iter().zip(ledger[..16].as_chunks::<4>().0) {
        eprintln!("arena={name} useful={used} alignment={align} fragmentation={holes} free={free}");
    }
    let [slot, offset, first, last, refused, retired] =
        ledger[16..].first_chunk().ok_or(Error::Input)?;
    eprintln!(
        "slot={slot} offset={offset} first_generation={first} last_generation={last} refused={refused} retired={retired}"
    );
    eprintln!("cycles={CYCLES} allocations_before={before} allocations_after={after}");
    Ok(())
}

pub(in crate::device::metal) fn with_transfers() -> bool {
    std::env::var_os("HC_METAL_ARENA_TRANSFERS").as_deref() == Some(std::ffi::OsStr::new("1"))
}

fn readback(device: &ffi::Device, pair: &[[u8; 16]; 2], baseline: u64) -> Result<(), Error> {
    let after = device.usage()?[0];
    eprintln!("Metal arena released=3 after={after}");
    require(after == baseline)?;
    if with_transfers() {
        let pool = ffi::Pool::open()?;
        copies::exercise(device, pair, None)?;
        drop(pool);
        let after = device.usage()?[0];
        let allocations = device.allocations();
        eprintln!("Metal ring released=6 after={after} allocations={allocations}");
        require(after == baseline && allocations == 9)?;
    }
    Ok(())
}

pub(in crate::device::metal) fn run(library: &[u8], width: u32) -> Result<String, Error> {
    let probe = Probe::arenas(width).map_err(|_| Error::Input)?;
    let price = probe.price().map_err(|_| Error::Budget)?;
    require(price.phases.len() == 5 && price.phases.iter().all(|phase| phase.device == BYTES))?;
    let mut pending = PENDING.try_lock().map_err(|_| Error::Dispatch)?;
    require(!*pending)?;
    permit(1)?;
    super::pressure()?;
    let _pool = ffi::Pool::open()?;
    let device = ffi::Device::open()?;
    let name = device.name()?;
    let context = device.usage()?[0];
    let pipeline = device.pipeline(library, c"hc_memory_v1", width)?;
    let compiled = device.usage()?[0];
    let queue = device.arena_queue()?;
    let [baseline, recommended, max] = device.usage()?;
    eprintln!(
        "Metal context={context} pipeline={compiled} baseline={baseline} recommended={recommended} max={max}"
    );
    require(
        [context, compiled, baseline]
            .iter()
            .all(|b| (1..=512 * super::MIB).contains(b)),
    )?;
    device.check(BYTES)?;
    let pages = [page(&device, 2)?, page(&device, 3)?, page(&device, 4)?];
    let mut trial = Trial {
        device: &device,
        queue: &queue,
        pipeline: &pipeline,
        pending: &mut pending,
        pages,
        baseline,
        peak: baseline,
        launches: 0,
    };
    let pair = trial.execute(width)?;
    drop(trial);
    readback(&device, &pair, baseline)?;
    Ok(name)
}
