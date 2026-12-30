//! Phases of the memory probe. Each one waits for a fresh authorization,
//! changes only the reservations named by the plan and reads the free memory
//! while they are still alive. The supervisor samples the same set before it
//! answers the next request.

pub(crate) mod arenas;
pub(crate) mod capacity;
pub(crate) mod publication;
use super::{Engine, Output, Transfer, at, checked};
use crate::device::link::{Fault, Stage};
use crate::device::probe::memory::{INDEX, NEXT, PUBLISHED, QUEUE, SCRATCH, Trace};
use crate::device::probe::{Job, Probe};
use hermeneutic_schema::memory::{Operation, WORDS};

/// Secondary buffers, named by their position in the plan. Addresses stay
/// inside the engine.
pub(crate) trait Slots: Engine {
    /// Reserve the exact extent of a buffer and cover it with the fill pattern.
    fn reserve(&mut self, slot: usize) -> Result<(), i32>;
    fn write(&mut self, slot: usize, bytes: &[u8]) -> Result<(), i32>;
    /// Send a root record with the buffers that are alive now.
    fn point(&mut self, operation: Operation) -> Result<(), i32>;
    fn read(&mut self, slot: usize, bytes: &mut [u8]) -> Result<(), i32>;
    fn retire(&mut self, slot: usize) -> Result<(), i32>;
    /// Resident bytes of this process.
    fn resident(&mut self) -> Result<u64, i32>;
}

struct Walk<'a, E: Slots, P> {
    transfer: Transfer<'a, E>,
    probe: Probe,
    permit: P,
    trace: Trace,
}

impl<E: Slots, P: FnMut() -> bool> Walk<'_, E, P> {
    fn run(&mut self) -> Result<Vec<u8>, Fault> {
        self.upload()?;
        self.index()?;
        self.step()?;
        self.publish()?;
        self.download()
    }

    fn grant(&mut self) -> Result<(), Fault> {
        if (self.permit)() {
            Ok(())
        } else {
            Err(Fault::at(Stage::Permit, -1))
        }
    }

    fn upload(&mut self) -> Result<(), Fault> {
        self.grant()?;
        let input = self.probe.input();
        self.trace.resident[0] = self.resident()?;
        // No column is alive yet. Every launch sends its own record.
        self.transfer.open(&[0; 4 * WORDS])?;
        self.trace.before = self.transfer.progress.free;
        self.reserve(&[PUBLISHED])?;
        self.transfer
            .engine
            .write(PUBLISHED, &input)
            .map_err(at(Stage::Upload))?;
        self.fence()?;
        self.observe(0)
    }

    fn index(&mut self) -> Result<(), Fault> {
        self.grant()?;
        self.reserve(&[INDEX])?;
        self.launch(Operation::Index)?;
        self.observe(1)
    }

    fn step(&mut self) -> Result<(), Fault> {
        self.grant()?;
        self.reserve(&[NEXT, SCRATCH])?;
        if self.probe.reader() {
            self.reserve(&[QUEUE])?;
        }
        self.launch(Operation::Step)?;
        self.observe(2)
    }

    // The reader still needs the old revision, so it outlives the step.
    fn publish(&mut self) -> Result<(), Fault> {
        self.grant()?;
        self.retire(&[INDEX, SCRATCH])?;
        if self.probe.reader() {
            self.launch(Operation::Read)?;
        } else {
            self.retire(&[PUBLISHED])?;
        }
        self.observe(3)
    }

    fn download(&mut self) -> Result<Vec<u8>, Fault> {
        self.grant()?;
        if self.probe.reader() {
            self.retire(&[PUBLISHED])?;
        }
        let mut reply = vec![0; Job::Memory(self.probe).size()];
        let rows = &mut reply[Trace::BYTES..];
        let (next, rest) = rows.split_at_mut(self.probe.bytes(NEXT));
        let engine = &mut self.transfer.engine;
        engine.read(NEXT, next).map_err(at(Stage::Download))?;
        if self.probe.reader() {
            engine.read(QUEUE, rest).map_err(at(Stage::Download))?;
        }
        self.observe(4)?;
        Ok(reply)
    }

    fn reserve(&mut self, slots: &[usize]) -> Result<(), Fault> {
        for &slot in slots {
            // The fill may still be running when the call returns.
            self.transfer.pending = true;
            self.transfer
                .engine
                .reserve(slot)
                .map_err(at(Stage::Allocate))?;
        }
        Ok(())
    }

    fn retire(&mut self, slots: &[usize]) -> Result<(), Fault> {
        for &slot in slots {
            self.transfer.engine.retire(slot).map_err(at(Stage::Free))?;
        }
        Ok(())
    }

    // The copy still counts as pending, so a later failure drains again.
    fn fence(&mut self) -> Result<(), Fault> {
        let engine = &mut self.transfer.engine;
        engine.uploaded().map_err(at(Stage::Uploaded))
    }

    fn launch(&mut self, operation: Operation) -> Result<(), Fault> {
        self.transfer.pending = true;
        self.transfer
            .engine
            .point(operation)
            .map_err(at(Stage::Upload))?;
        self.fence()?;
        self.transfer.timed(Job::Memory(self.probe))
    }

    fn resident(&mut self) -> Result<u64, Fault> {
        self.transfer.engine.resident().map_err(at(Stage::Memory))
    }

    fn observe(&mut self, phase: usize) -> Result<(), Fault> {
        self.trace.phases[phase] = self
            .transfer
            .engine
            .available()
            .map_err(at(Stage::Memory))?;
        self.trace.resident[phase + 1] = self.resident()?;
        Ok(())
    }
}

/// Run the five phases, release everything and read the free memory again.
pub(crate) fn measure(
    engine: &mut impl Slots,
    probe: Probe,
    permit: impl FnMut() -> bool,
) -> Result<Output, Fault> {
    if probe.is_arena() || probe.is_publication() || probe.capacity_job().is_some() {
        return Err(Fault::at(Stage::Protocol, -1));
    }
    collect(engine, probe, permit, |walk| walk.run())
}

fn collect<E: Slots, P: FnMut() -> bool>(
    engine: &mut E,
    probe: Probe,
    permit: P,
    run: impl FnOnce(&mut Walk<'_, E, P>) -> Result<Vec<u8>, Fault>,
) -> Result<Output, Fault> {
    engine.parameters().map_err(at(Stage::Parameters))?;
    let mut walk = Walk {
        transfer: Transfer::new(engine),
        probe,
        permit,
        trace: Trace::default(),
    };
    let result = run(&mut walk);
    walk.transfer.release();
    let progress = walk.transfer.progress;
    let mut bytes = checked(progress, result)?;
    let after = walk.transfer.engine.available().map_err(at(Stage::Memory));
    walk.trace.after = after.map_err(|fault| Fault { progress, ..fault })?;
    walk.trace.store(&mut bytes);
    Ok(Output { bytes, progress })
}
