//! Five measured phases for the common HCVM probe on unified memory.
use super::Error;
use super::{PENDING, ffi, submit};
use crate::device::probe::{Probe, memory as slot};
use hermeneutic_memory::{Price, probe::plan};
use hermeneutic_schema::memory::{Operation, WORDS};

#[cfg(test)]
mod tests;

pub(super) fn measure(baseline: u64, now: u64, live: u64, price: u64) -> Result<u64, Error> {
    let delta = now.checked_sub(baseline).ok_or(Error::Verification)?;
    if delta.max(live) > price {
        return Err(Error::Budget);
    }
    Ok(delta)
}

fn untouched(bytes: &[u8]) -> Result<(), Error> {
    if bytes
        .iter()
        .all(|&b| b == hermeneutic_schema::batch::CANARY)
    {
        Ok(())
    } else {
        Err(Error::Verification)
    }
}

fn permutation(bytes: &[u8], rows: u32) -> Result<(), Error> {
    let indices = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes);
    if bytes.len() != rows as usize * 4 || !indices.eq((0..rows).rev()) {
        return Err(Error::Verification);
    }
    Ok(())
}

use super::super::worker::permit;
struct Trial {
    probe: Probe,
    price: Price,
    rows: u32,
    width: u32,
    slots: [Option<ffi::Buffer>; slot::SLOTS],
}

impl Trial {
    fn new(rows: u32, width: u32, reader: bool) -> Result<Self, Error> {
        let probe = Probe::new(rows, width, reader).map_err(|_| Error::Input)?;
        let mut layout = plan(reader);
        layout.grain.host = 16 * 1024;
        let price = layout.price(rows.into()).map_err(|_| Error::Input)?;
        Ok(Self {
            probe,
            price,
            rows,
            width,
            slots: std::array::from_fn(|_| None),
        })
    }

    fn begin(&mut self, device: &ffi::Device, phase: usize) -> Result<(), Error> {
        const GRANTS: [u32; slot::SLOTS] = [2, 3, 4, 7, 8, 9];
        for (i, slot) in self.slots.iter_mut().enumerate() {
            let line = &self.price.lines[i];
            if line.buffer.life.first != phase || line.buffer.copies == 0 {
                continue;
            }
            let requested = self.probe.bytes(i);
            if slot.is_some() || requested as u64 != line.layout.bytes {
                return Err(Error::Verification);
            }
            permit(GRANTS[i])?;
            let reserved = line.reserved();
            device.check(reserved)?;
            let buffer = device.reserve(requested)?;
            let allocated = buffer.allocated()?;
            let name = line.buffer.name;
            eprintln!(
                "Metal buffer={name} requested={requested} allocated={allocated} reserved={reserved}"
            );
            if allocated < requested as u64 || allocated > reserved {
                return Err(Error::Budget);
            }
            *slot = Some(buffer);
        }
        Ok(())
    }

    fn finish(&mut self, phase: usize) {
        for (buffer, line) in self.slots.iter_mut().zip(&self.price.lines) {
            if phase == line.buffer.life.last {
                *buffer = None;
            }
        }
    }

    fn sample(
        &self,
        device: &ffi::Device,
        baseline: u64,
        phase: usize,
        staging: usize,
    ) -> Result<(), Error> {
        let mut live = 0u64;
        for (slot, line) in self.slots.iter().zip(&self.price.lines) {
            let life = line.buffer.life;
            let expected = line.buffer.copies > 0 && (life.first..=life.last).contains(&phase);
            if expected != slot.is_some() {
                return Err(Error::Verification);
            }
            if let Some(buffer) = slot {
                live = live.checked_add(buffer.allocated()?).ok_or(Error::Budget)?;
            }
        }
        // Sample the parent/worker RSS with every live resource still retained.
        permit(90 + phase as u32)?;
        let [current, _, _] = device.usage()?;
        let name = self.price.names[phase];
        let cost = self.price.phases[phase];
        let price = cost.device;
        let delta = measure(baseline, current, live, price)?;
        eprintln!(
            "Metal phase={name} price={price} live={live} delta={delta} current={current} host_price={} staging={staging}",
            cost.rss()
        );
        Ok(())
    }

    fn header(&self, op: Operation) -> Result<[u8; WORDS * 4], Error> {
        let mut addresses = [0; slot::SLOTS];
        for (address, buffer) in addresses.iter_mut().zip(&self.slots) {
            if let Some(buffer) = buffer {
                *address = buffer.address()?;
            }
        }
        let root = self
            .probe
            .record(op, |i| addresses[i])
            .map_err(|_| Error::Input)?;
        let mut bytes = [0; WORDS * 4];
        bytes.copy_from_slice(root.map(u32::to_le_bytes).as_flattened());
        Ok(bytes)
    }

    // SAFETY: only called before submission or after submit confirmed completion.
    // The trial owns every allocation. No mapped reference survives a launch.
    fn mapped(&mut self, slot: usize) -> Result<&mut [u8], Error> {
        let buffer = self.slots[slot].as_mut().ok_or(Error::Allocation)?;
        // SAFETY: the exclusive borrow prevents submission or release during access.
        unsafe { buffer.contents() }
    }

    fn check_index(&mut self) -> Result<(), Error> {
        let rows = self.rows;
        permutation(self.mapped(slot::INDEX)?, rows)
    }

    fn check_next(&mut self) -> Result<(), Error> {
        self.probe
            .verify_next(self.mapped(slot::NEXT)?)
            .map_err(|difference| {
                eprintln!("Metal next={difference:?}");
                Error::Verification
            })
    }

    fn check_copy(&mut self, slot: usize) -> Result<(), Error> {
        self.probe
            .verify_published(self.mapped(slot)?)
            .map_err(|_| Error::Verification)
    }

    fn check_step(&mut self) -> Result<(), Error> {
        self.check_index()?;
        self.check_copy(slot::PUBLISHED)?;
        self.check_next()?;
        if self.slots[slot::QUEUE].is_some() {
            untouched(self.mapped(slot::QUEUE)?)?;
        }
        let span = self.price.lines[slot::NEXT].layout.spans[1];
        let (before, after) = self.slots.split_at_mut(slot::SCRATCH);
        let next = before[slot::NEXT].as_mut().ok_or(Error::Allocation)?;
        let scratch = after[0].as_mut().ok_or(Error::Allocation)?;
        // SAFETY: Step has completed and the two owned buffers are distinct.
        let (a, b) = unsafe { (next.contents()?, scratch.contents()?) };
        let start = span.offset as usize;
        if a.get(start..start + span.bytes as usize) != Some(&*b) {
            return Err(Error::Verification);
        }
        Ok(())
    }

    fn verify(&mut self, op: Operation) -> Result<(), Error> {
        match op {
            Operation::Index => {
                self.check_index()?;
                self.check_copy(slot::PUBLISHED)
            }
            Operation::Step => self.check_step(),
            Operation::Read => {
                self.check_copy(slot::PUBLISHED)?;
                self.check_copy(slot::QUEUE)?;
                self.check_next()
            }
        }
    }

    fn launch(&mut self, session: &mut Session<'_>, op: Operation) -> Result<(), Error> {
        let grant = match op {
            Operation::Index => 6,
            Operation::Step => 10,
            Operation::Read => 11,
        };
        let header = self.header(op)?;
        self.mapped(slot::ROOT)?.copy_from_slice(&header);
        let _pool = ffi::Pool::open()?;
        let command =
            session
                .device
                .encode_indirect(session.pipeline, &self.slots, self.rows, self.width)?;
        submit(session.device, command, session.pending, grant)?;
        if self.mapped(slot::ROOT)? != header {
            return Err(Error::Verification);
        }
        self.verify(op)?;
        session.launches += 1;
        Ok(())
    }

    fn staging(&self, phase: usize) -> Result<Vec<u8>, Error> {
        if self.price.names[phase] != "upload" {
            return Ok(Vec::new());
        }
        let input = self.probe.input();
        if input.capacity() as u64 > self.price.phases[phase].pageable {
            return Err(Error::Budget);
        }
        Ok(input)
    }

    fn process(
        &mut self,
        session: &mut Session<'_>,
        phase: usize,
        staging: &[u8],
    ) -> Result<(), Error> {
        match self.price.names[phase] {
            "upload" => self.mapped(slot::PUBLISHED)?.copy_from_slice(staging),
            "index" => self.launch(session, Operation::Index)?,
            "step" => self.launch(session, Operation::Step)?,
            "publish" if self.slots[slot::QUEUE].is_some() => {
                self.launch(session, Operation::Read)?
            }
            "publish" => self.check_next()?,
            "download" => {
                self.check_next()?;
                if self.slots[slot::QUEUE].is_some() {
                    self.check_copy(slot::QUEUE)?;
                }
            }
            _ => return Err(Error::Input),
        }
        Ok(())
    }

    fn execute(&mut self, session: &mut Session<'_>, baseline: u64) -> Result<(), Error> {
        for phase in 0..self.price.names.len() {
            self.begin(session.device, phase)?;
            let staging = self.staging(phase)?;
            self.process(session, phase, &staging)?;
            self.sample(session.device, baseline, phase, staging.capacity())?;
            drop(staging);
            self.finish(phase);
        }
        if self.slots.iter().any(Option::is_some) || session.launches != self.probe.launches() {
            return Err(Error::Verification);
        }
        let [after, _, _] = session.device.usage()?;
        measure(baseline, after, 0, 0)?;
        eprintln!(
            "Metal released=1 launches={} after={after}",
            session.launches
        );
        Ok(())
    }
}

struct Session<'a> {
    device: &'a ffi::Device,
    pipeline: &'a ffi::Pipeline,
    pending: &'a mut bool,
    launches: u32,
}

// Account for the context, pipeline and the queue separately from HCVM.
// Creating a command initializes Metal bookkeeping without a GPU submission.
fn baseline(samples: [u64; 4]) -> Result<u64, Error> {
    if samples.contains(&0) {
        return Err(Error::Verification);
    }
    if samples.iter().any(|bytes| *bytes > 512 * super::MIB) {
        return Err(Error::Budget);
    }
    Ok(samples[3])
}

pub(super) fn context_cost(device: &ffi::Device, context: u64) -> Result<u64, Error> {
    let [pipeline, _, _] = device.usage()?;
    let queue = {
        let _pool = ffi::Pool::open()?;
        let _empty = device.command()?;
        device.usage()?[0]
    };
    let [idle, recommended, max] = device.usage()?;
    let base = baseline([context, pipeline, queue, idle])?;
    eprintln!(
        "Metal context={context} baseline={base} recommended={recommended} max={max} pipeline={pipeline} queue={queue}"
    );
    Ok(base)
}

pub(in crate::device::metal) fn run(
    library: &[u8],
    rows: u32,
    width: u32,
    reader: bool,
) -> Result<String, Error> {
    let mut trial = Trial::new(rows, width, reader)?;
    let mut pending = PENDING.try_lock().map_err(|_| Error::Dispatch)?;
    if *pending {
        return Err(Error::Dispatch);
    }
    permit(1)?;
    super::pressure()?;
    let _pool = ffi::Pool::open()?;
    let device = ffi::Device::open()?;
    let name = device.name()?;
    let [context, _, _] = device.usage()?;
    let pipeline = device.pipeline(library, c"hc_memory_v1", width)?;
    let baseline = context_cost(&device, context)?;
    device.check(trial.price.peak().device)?;
    let mut session = Session {
        device: &device,
        pipeline: &pipeline,
        pending: &mut pending,
        launches: 0,
    };
    trial.execute(&mut session, baseline)?;
    Ok(name)
}
