//! Allocation errors are injected at the call boundary. Never accept a
//! platform error as an expected control and never reduce real free memory.
use super::super::{PENDING, ffi, pressure, submit};
use super::{Error, FRAME, HEADER, Trial, oracle};
use crate::device::metal::worker::permit;
use oracle::{Failure, Reservations};

struct Session<'a> {
    device: &'a ffi::Device,
    pipeline: ffi::Pipeline,
    trial: Trial,
    reply: Vec<u8>,
}

impl Session<'_> {
    fn refused(&mut self, code: [u32; 3]) {
        self.reply[..HEADER].copy_from_slice(code.map(u32::to_le_bytes).as_flattened());
    }

    fn rejected(&mut self, error: Failure) -> Result<(), Error> {
        let (code, requested, available) = match error {
            Failure::Reservation {
                index,
                requested,
                available,
            } => (index, requested, available),
            Failure::Pressure {
                requested,
                available,
            } => (5, requested, available),
            Failure::State => return Err(Error::Verification),
        };
        self.refused([
            code,
            requested.try_into().map_err(|_| Error::Verification)?,
            available.try_into().map_err(|_| Error::Verification)?,
        ]);
        Ok(())
    }

    fn launch(
        &mut self,
        buffer: &mut ffi::Buffer,
        pending: &mut bool,
        op: u32,
    ) -> Result<[u32; 128], Error> {
        let command = self
            .device
            .encode(&self.pipeline, buffer, 1, self.trial.width)?;
        submit(self.device, command, pending, 14 + op)?;
        // SAFETY: submit observed the command's terminal success. The
        // shared allocation is private to this one supervised process.
        let bytes = unsafe { buffer.contents()? };
        let words = self.trial.check(op, bytes)?;
        self.reply.extend_from_slice(bytes);
        Ok(words)
    }

    fn sequence(
        &mut self,
        buffer: &mut ffi::Buffer,
        map: &mut Reservations,
        pending: &mut bool,
    ) -> Result<(), Error> {
        let base = buffer.address()?;
        map.check(base, false).map_err(|_| Error::Verification)?;
        let counted = self.launch(buffer, pending, 1)?;
        if counted[12] != 0 {
            return Ok(());
        }
        self.device.check(0)?;
        let Some(available) = self.trial.available(counted[5]) else {
            self.refused([6, 0, 0]);
            return Ok(());
        };
        if let Err(fault) = map.output(counted[13], available) {
            return self.rejected(fault);
        }
        map.check(base, true).map_err(|_| Error::Verification)?;
        if map.opcode(base).map_err(|_| Error::Verification)?
            != base.checked_add(8).ok_or(Error::Verification)?
        {
            return Err(Error::Verification);
        }
        // SAFETY: the previous dispatch has finished. Do not replace any
        // counts, offsets, capacity or output words with the host copy.
        let bytes = unsafe { buffer.contents()? };
        bytes[8..12].copy_from_slice(&2u32.to_le_bytes());
        self.launch(buffer, pending, 2)?;
        Ok(())
    }

    fn execute(&mut self, pending: &mut bool) -> Result<(), Error> {
        permit(2)?;
        let Trial {
            width,
            items,
            limit,
            injection,
        } = self.trial;
        let initial = oracle::initial(width, items, limit).map(u32::to_le_bytes);
        let Some(mut buffer) = self
            .trial
            .allocate(|| self.device.buffer(initial.as_flattened()))?
        else {
            self.refused([1, FRAME as u32, 0]);
            return Ok(());
        };
        let at = if (2..=4).contains(&injection) {
            injection
        } else {
            0
        };
        let mut map = match Reservations::open(buffer.address()?, at) {
            Ok(map) => map,
            Err(reason) => return self.rejected(reason),
        };
        let result = self.sequence(&mut buffer, &mut map, pending);
        if !*pending {
            map.finish().map_err(|_| Error::Verification)?;
        }
        result
    }
}

pub(in crate::device::metal) fn run(
    library: &[u8],
    case: u32,
    width: u32,
) -> Result<(String, Vec<u8>), Error> {
    let trial = Trial::new(case, width)?;
    let mut pending = PENDING.try_lock().map_err(|_| Error::Dispatch)?;
    if *pending {
        return Err(Error::Dispatch);
    }
    permit(1)?;
    pressure()?;
    let _pool = ffi::Pool::open()?;
    let device = ffi::Device::open()?;
    let name = device.name()?;
    let pipeline = device.pipeline(library, c"hc_memory_v1", width)?;
    let mut reply = Vec::with_capacity(trial.size());
    reply.resize(HEADER, 0);
    let mut session = Session {
        device: &device,
        pipeline,
        trial,
        reply,
    };
    session.execute(&mut pending)?;
    trial.verify(&session.reply)?;
    Ok((name, session.reply))
}
