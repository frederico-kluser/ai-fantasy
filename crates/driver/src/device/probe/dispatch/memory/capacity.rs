//! COUNT must complete and pass the full oracle before any EMIT operation.
//! The second authorization and reading are required even for a refusal.
use super::{Output, Slots, Walk, at, collect};
use crate::{
    capacity::GIB,
    device::{
        link::{Fault, Stage},
        probe::{
            Job, Probe,
            memory::{
                Trace,
                capacity::{FRAME, Request},
            },
        },
    },
};
use hermeneutic_memory::{capacity::initial, probe::PAGE};

pub(crate) trait Capacity: Slots {
    fn bind_capacity(&mut self) -> Result<(), Fault>;
    fn reserve_output(&mut self, items: u32) -> Result<(), Fault>;
    fn emit_opcode(&mut self) -> Result<(), i32>;
}

impl<E: Capacity, P: FnMut() -> bool> Walk<'_, E, P> {
    fn trial(&mut self, request: Request) -> Result<Vec<u8>, Fault> {
        self.grant()?;
        self.trace.resident[0] = self.resident()?;
        self.transfer.allocate(FRAME).map_err(|f| {
            if request.injection == 1 && f.step == Stage::Allocate && f.code == -601 {
                Fault::at(Stage::InjectedCapacity, -601)
            } else {
                f
            }
        })?;
        self.transfer.engine.bind_capacity()?;
        let root = initial(self.probe.block, request.items, request.limit).map(u32::to_le_bytes);
        self.transfer.initialize(root.as_flattened())?;
        self.trace.before = self.transfer.progress.free;
        let mut reply = vec![0; Job::Memory(self.probe).size()];
        let frames = reply[Trace::BYTES..].as_chunks_mut::<FRAME>().0;
        let count = self.checkpoint(request, 0, &mut frames[0])?;
        self.observe(0)?;
        self.grant()?;
        self.margin()?;
        if count[12] == 0 {
            self.transfer.engine.reserve_output(count[13])?;
            self.transfer.pending = true;
            self.transfer
                .engine
                .emit_opcode()
                .map_err(at(Stage::Upload))?;
            self.fence()?;
            self.checkpoint(request, 1, &mut frames[1])?;
        }
        self.observe(1)?;
        Ok(reply)
    }

    // The page is already reserved. Preserve physical headroom and refuse
    // unexpected usage before touching the output, even in a negative trial.
    fn margin(&mut self) -> Result<(), Fault> {
        let fresh = self
            .transfer
            .engine
            .available()
            .map_err(at(Stage::Memory))?;
        let minimum = (2 * GIB).max(self.trace.before.saturating_sub(PAGE));
        for free in [self.trace.phases[0], fresh] {
            if !(minimum..=self.trace.before).contains(&free) {
                return Err(Fault::at(Stage::Memory, -1));
            }
        }
        Ok(())
    }

    fn checkpoint(
        &mut self,
        request: Request,
        step: usize,
        frame: &mut [u8; FRAME],
    ) -> Result<[u32; 128], Fault> {
        self.transfer.timed(Job::Memory(self.probe))?;
        self.transfer
            .engine
            .download(frame)
            .map_err(at(Stage::Download))?;
        request
            .checkpoint(self.probe.block, step, frame)
            .map_err(|offset| Fault::at(Stage::Protocol, offset as i32))
    }
}

pub(crate) fn capacity(
    engine: &mut impl Capacity,
    probe: Probe,
    permit: impl FnMut() -> bool,
) -> Result<Output, Fault> {
    let request = probe
        .capacity_job()
        .ok_or_else(|| Fault::at(Stage::Protocol, -1))?;
    collect(engine, probe, permit, |walk| walk.trial(request))
}
