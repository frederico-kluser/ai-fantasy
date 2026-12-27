//! Secondary buffers of the memory probe. Their addresses never leave this
//! module, except inside the root record that the same context reads.

use super::{Buffer, Job, Kernel, ok};
use crate::device::probe::{Probe, dispatch::Slots};
use hermeneutic_schema::{batch::CANARY, memory::Operation};

impl Kernel<'_, '_> {
    /// Release what a refused or failed phase left behind. The caller proved
    /// quiescence. The first failing status is kept.
    pub(super) fn retire_all(&mut self) -> i32 {
        let mut status = 0;
        for slot in 0..self.slots.len() {
            let old = std::mem::take(&mut self.slots[slot]);
            if old.address != 0 {
                let code = self.free(old);
                status = if status == 0 { code } else { status };
            }
        }
        status
    }

    fn probe(&self) -> Result<Probe, i32> {
        match self.session.job {
            Job::Memory(probe) => Ok(probe),
            _ => Err(-1),
        }
    }

    /// Live address of a buffer with exactly the requested extent.
    fn live(&self, slot: usize, len: usize) -> Result<u64, i32> {
        let buffer = self.slots.get(slot).ok_or(-1)?;
        buffer.check(len)?;
        Ok(buffer.address)
    }
}

impl Slots for Kernel<'_, '_> {
    fn reserve(&mut self, slot: usize) -> Result<(), i32> {
        let len = self.probe()?.bytes(slot);
        let unused = self.slots.get(slot).is_some_and(|b| b.address == 0);
        if len == 0 || !unused {
            return Err(-1);
        }
        self.slots[slot] = self.obtain(len)?;
        let address = self.live(slot, len)?;
        // SAFETY: whole extent of the allocation above, in the same context.
        // The caller fences the default stream before any launch reads it.
        ok(unsafe { (self.calls.fill)(address, CANARY, len) })
    }

    fn write(&mut self, slot: usize, bytes: &[u8]) -> Result<(), i32> {
        let address = self.live(slot, bytes.len())?;
        // SAFETY: initialized slice and live allocation of the same length.
        // The caller keeps the slice until the copy is fenced.
        ok(unsafe { (self.calls.upload)(address, bytes.as_ptr().cast(), bytes.len()) })
    }

    fn point(&mut self, operation: Operation) -> Result<(), i32> {
        let record = self
            .probe()?
            .record(operation, |slot| self.slots[slot].address);
        super::Engine::upload(self, record.map(u32::to_le_bytes).as_flattened())
    }

    fn read(&mut self, slot: usize, bytes: &mut [u8]) -> Result<(), i32> {
        let address = self.live(slot, bytes.len())?;
        // SAFETY: every launch completed. Live allocation and exclusive output
        // of the same length for this synchronous copy.
        ok(unsafe { (self.calls.download)(bytes.as_mut_ptr().cast(), address, bytes.len()) })
    }

    fn retire(&mut self, slot: usize) -> Result<(), i32> {
        let old: Buffer = std::mem::take(self.slots.get_mut(slot).ok_or(-1)?);
        ok(self.free(old))
    }

    fn resident(&mut self) -> Result<u64, i32> {
        crate::telemetry::resident().ok_or(-1)
    }
}
