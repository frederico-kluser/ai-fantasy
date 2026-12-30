//! Keep one root resident. Only the opcode and its arguments change on the host.
use super::{Output, Slots, Walk, at, collect};
use crate::device::{
    link::{Fault, Stage},
    pressure::{Action, Hook},
    probe::{
        Job, Probe,
        memory::{
            Trace,
            publication::{FRAME, words},
        },
    },
};
use hermeneutic_memory::publication::{COMMANDS, Difference, initial, verify_step};

pub(crate) trait Publication: Slots {
    fn bind_publication(&mut self) -> Result<(), i32>;
    fn patch(&mut self, command: [u32; 4]) -> Result<(), i32>;
}

impl<E: Publication, P: FnMut() -> bool> Walk<'_, E, P> {
    fn publish_sequence(&mut self, mut hook: Option<Hook<'_>>) -> Result<Vec<u8>, Fault> {
        if hook.is_some() {
            authorize(&mut hook, Action::Reserve)?;
        } else {
            self.grant()?;
        }
        self.trace.resident[0] = self.resident()?;
        self.transfer.allocate(FRAME)?;
        self.transfer
            .engine
            .bind_publication()
            .map_err(at(Stage::Allocate))?;
        let root = initial(self.probe.block).map(u32::to_le_bytes);
        self.transfer.initialize(root.as_flattened())?;
        self.trace.before = self.transfer.progress.free;
        let mut reply = vec![0; Job::Memory(self.probe).size()];
        let frames = reply[Trace::BYTES..].as_chunks_mut::<FRAME>().0;
        for (step, frame) in frames.iter_mut().enumerate() {
            let event = step as u32 + 1;
            authorize(&mut hook, Action::Grant(event))?;
            self.inspect(step, frame)?;
            authorize(&mut hook, Action::Ack(event, frame))?;
        }
        self.observe(0)?;
        Ok(reply)
    }

    fn inspect(&mut self, step: usize, frame: &mut [u8; FRAME]) -> Result<(), Fault> {
        self.transfer.pending = true;
        self.transfer
            .engine
            .patch(COMMANDS[step])
            .map_err(at(Stage::Upload))?;
        self.fence()?;
        self.transfer.timed(Job::Memory(self.probe))?;
        self.transfer
            .engine
            .download(frame)
            .map_err(at(Stage::Download))?;
        // A damaged root must never become the input of the next launch.
        verify_step(self.probe.block, step, &words(frame)).map_err(|error| {
            let offset = match error {
                Difference::Word { step, word } => (Trace::BYTES + step * FRAME + 4 * word) as i32,
                _ => -1,
            };
            Fault::at(Stage::Protocol, offset)
        })
    }
}

pub(crate) fn publication(
    engine: &mut impl Publication,
    probe: Probe,
    permit: impl FnMut() -> bool,
) -> Result<Output, Fault> {
    if !probe.is_publication() {
        return Err(Fault::at(Stage::Protocol, -1));
    }
    collect(engine, probe, permit, |walk| walk.publish_sequence(None))
}

fn authorize(hook: &mut Option<Hook<'_>>, action: Action<'_>) -> Result<(), Fault> {
    if hook.as_mut().is_some_and(|gate| !gate(action)) {
        return Err(Fault::at(Stage::Permit, -1));
    }
    Ok(())
}

pub(crate) fn pressure(
    engine: &mut impl Publication,
    probe: Probe,
    hook: Hook<'_>,
) -> Result<Output, Fault> {
    if !probe.is_publication() {
        return Err(Fault::at(Stage::Protocol, -1));
    }
    collect(
        engine,
        probe,
        || false,
        |walk| walk.publish_sequence(Some(hook)),
    )
}
