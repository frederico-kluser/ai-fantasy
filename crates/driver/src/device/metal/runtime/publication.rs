//! A single retained Metal root. Only the command changes between events.
//! The full readback series also crosses the worker boundary for verification.
use super::super::worker;
use super::{Error, PENDING, ffi, pressure, submit};
use hermeneutic_memory::publication as oracle;

mod trace;

const FRAME: usize = 64 * 4;
pub(in crate::device::metal) const BYTES: usize = oracle::STEPS * FRAME;
pub(in crate::device::metal) const STAGES: [u32; oracle::STEPS + 3] = grants();

const fn grants() -> [u32; oracle::STEPS + 3] {
    let mut stages = [0; oracle::STEPS + 3];
    stages[0] = 1;
    stages[1] = 2;
    let mut step = 0;
    while step < oracle::STEPS {
        stages[2 + step] = 20 + step as u32;
        step += 1;
    }
    stages[oracle::STEPS + 2] = 5;
    stages
}

pub(super) fn prepare(bytes: &mut [u8], command: [u32; 4]) -> Result<(), Error> {
    if bytes.len() != FRAME {
        return Err(Error::Input);
    }
    let packet = command.map(u32::to_le_bytes);
    bytes[8..12].copy_from_slice(&packet[0]);
    bytes[20..32].copy_from_slice(packet[1..].as_flattened());
    Ok(())
}

fn discrepancy(error: oracle::Difference) -> Error {
    if let oracle::Difference::Word { step, word } = error {
        eprintln!(
            "Erro: publicação Metal divergente no evento {}, palavra {word} — Solução: interrompa a série e confira o registro",
            step + 1
        );
    }
    Error::Verification
}

fn decode(frame: &[u8; FRAME]) -> [u32; 64] {
    let words = frame.as_chunks::<4>().0;
    std::array::from_fn(|i| u32::from_le_bytes(words[i]))
}

pub(in crate::device::metal) fn checkpoint(
    width: u32,
    step: usize,
    frame: &[u8; FRAME],
) -> Result<(u32, u32), Error> {
    let words = decode(frame);
    oracle::verify_step(width, step, &words).map_err(discrepancy)?;
    let page = words[10];
    Ok((page, words[24 + 8 * page as usize]))
}

pub(in crate::device::metal) fn verify(width: u32, bytes: &[u8]) -> Result<String, Error> {
    if bytes.len() != BYTES {
        return Err(Error::Verification);
    }
    let frames: Vec<_> = bytes.as_chunks::<FRAME>().0.iter().map(decode).collect();
    oracle::verify(width, &frames).map_err(discrepancy)?;
    oracle::report(&frames).ok_or(Error::Verification)
}

struct Session<'a> {
    device: &'a ffi::Device,
    pipeline: &'a ffi::Pipeline,
    buffer: ffi::Buffer,
    width: u32,
}

impl Session<'_> {
    fn execute(
        &mut self,
        pending: &mut bool,
        hold: bool,
        trace: Option<&trace::Trace>,
    ) -> Result<(), Error> {
        if let Some(trace) = trace {
            trace.sample(self.device, &self.buffer, 0)?;
        }
        let mut out = [0; FRAME];
        for i in 0..oracle::STEPS {
            self.step(i, pending, &mut out)?;
            if let Some(trace) = trace {
                trace.sample(self.device, &self.buffer, i + 1)?;
            }
            worker::checkpoint(&out, hold && i == 46)?;
        }
        Ok(())
    }

    fn step(&mut self, i: usize, pending: &mut bool, out: &mut [u8; FRAME]) -> Result<(), Error> {
        let _pool = ffi::Pool::open()?;
        // SAFETY: the initial data is private, and each previous command
        // reached terminal success before we began writing the new request.
        prepare(unsafe { self.buffer.contents()? }, oracle::COMMANDS[i])?;
        let command = self
            .device
            .encode(self.pipeline, &self.buffer, 1, self.width)?;
        submit(self.device, command, pending, STAGES[i + 2])?;
        // SAFETY: wait observed completion before sharing any bytes. Never
        // feed the copy back into the next command or reinitialize the root.
        out.copy_from_slice(unsafe { self.buffer.contents()? });
        oracle::verify_step(self.width, i, &decode(out)).map_err(discrepancy)
    }
}

pub(in crate::device::metal) fn run(
    library: &[u8],
    width: u32,
    hold: bool,
) -> Result<String, Error> {
    if !matches!(width, 64 | 128 | 256) {
        return Err(Error::Input);
    }
    let mut pending = PENDING.try_lock().map_err(|_| Error::Dispatch)?;
    if *pending {
        return Err(Error::Dispatch);
    }
    worker::permit(1)?;
    pressure()?;
    let _pool = ffi::Pool::open()?;
    let device = ffi::Device::open()?;
    let name = device.name()?;
    let (pipeline, trace) = trace::pipeline(&device, library, width)?;
    worker::permit(2)?;
    let initial = oracle::initial(width).map(u32::to_le_bytes);
    let buffer = device.buffer(initial.as_flattened())?;
    let mut session = Session {
        device: &device,
        pipeline: &pipeline,
        buffer,
        width,
    };
    eprintln!("Metal HCPR device={name} width={width} held={hold}");
    let result = session.execute(&mut pending, hold, trace.as_ref());
    drop(session);
    trace::complete(result, || {
        trace.map_or(Ok(()), |trace| trace.finish(&device))
    })?;
    Ok(name)
}
