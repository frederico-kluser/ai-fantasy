//! HCVM alone uses GPU addresses in a root record to refer to other buffers.
//! All allocations are private to this worker and shared with its device.

use super::{
    Bool, Buffer, Command, Device, Error, Id, Owned, Pipeline, budget, encode, objc_msgSend,
    pressure, require, sel_registerName,
};
use crate::device::probe::Probe;
use hermeneutic_memory::{Limits, probe::QUEUE};
use hermeneutic_schema::{
    batch::CANARY,
    memory::{Operation, WORDS},
};
use std::ptr;

type Ranges = [Option<(u64, usize)>; 6];
type Header = [u32; WORDS];

// MTLResourceUsage is an NSUInteger bit set on both 64-bit Darwin ABIs.
const READ: usize = 1;
const WRITE: usize = 2;

fn usage(unified: bool, values: [u64; 3]) -> Result<[u64; 3], Error> {
    if !unified {
        return Err(Error::Unavailable);
    }
    let [used, recommended, max] = values;
    budget(0, max, recommended, used)?;
    Ok(values)
}

fn size(len: usize, allocated: usize) -> Result<u64, Error> {
    if len == 0 || allocated < len {
        return Err(Error::Allocation);
    }
    if allocated as u64 > Limits::PROBE.buffers {
        return Err(Error::Budget);
    }
    Ok(allocated as u64)
}

// Root, published, index, next, scratch, reader queue. Inactive columns
// whose addresses are still live are declared read-only, never writable.
fn rights(ranges: Ranges) -> Result<(Operation, [usize; 6]), Error> {
    let live = ranges.map(|r| r.is_some());
    match live {
        [true, true, true, false, false, false] => {
            Ok((Operation::Index, [0, READ, WRITE, 0, 0, 0]))
        }
        [true, true, true, true, true, reader] => Ok((
            Operation::Step,
            [0, READ, READ, WRITE, READ | WRITE, usize::from(reader)],
        )),
        [true, true, false, true, false, true] => {
            Ok((Operation::Read, [0, READ, 0, READ, 0, WRITE]))
        }
        _ => Err(Error::Input),
    }
}

fn extent(base: u64, len: usize, expected: usize) -> Result<std::ops::Range<u64>, Error> {
    if base == 0 || !base.is_multiple_of(8) || len != expected || len == 0 {
        return Err(Error::Input);
    }
    Ok(base..base.checked_add(len as u64).ok_or(Error::Input)?)
}

fn addresses(probe: Probe, ranges: Ranges) -> Result<[u64; 6], Error> {
    let mut live = [const { 0..0 }; 6];
    for (i, slot) in ranges.into_iter().enumerate() {
        let Some((base, len)) = slot else { continue };
        let region = extent(base, len, probe.bytes(i))?;
        if live[..i]
            .iter()
            .any(|prior| prior.start < region.end && region.start < prior.end)
        {
            return Err(Error::Input);
        }
        live[i] = region;
    }
    Ok(live.map(|region| region.start))
}

fn access(rows: u32, block: u32, ranges: Ranges, header: Header) -> Result<[usize; 6], Error> {
    let (op, flags) = rights(ranges)?;
    let probe = Probe::new(rows, block, ranges[QUEUE].is_some()).map_err(|_| Error::Input)?;
    let bases = addresses(probe, ranges)?;
    let expected = probe
        .record(op, |slot| bases[slot])
        .map_err(|_| Error::Input)?;
    if header != expected {
        return Err(Error::Verification);
    }
    Ok(flags)
}

impl Device {
    /// Bytes allocated, recommended working set and maximum buffer length.
    pub(in crate::device::metal::runtime) fn usage(&self) -> Result<[u64; 3], Error> {
        pressure()?;
        // SAFETY: MTLDevice.hasUnifiedMemory returns the platform BOOL.
        let unified = unsafe { send!(self.id(), c"hasUnifiedMemory" -> Bool) };
        usage(unified != Bool::default(), self.counters())
    }

    /// Create one exclusive MTLBuffer without allocating a second host copy.
    pub(in crate::device::metal::runtime) fn reserve(&self, len: usize) -> Result<Buffer, Error> {
        let bytes = size(len, len)?;
        let [used, limit, max] = self.usage()?;
        budget(bytes, max, limit, used)?;
        super::record_allocation(&self.allocations)?;
        // SAFETY: checked nonempty extent, zero options select shared storage.
        // A new +1 resource is owned even on every subsequent refusal. Fill
        // raw bytes before permitting any Rust slice or command to see them.
        let buffer = unsafe {
            let raw = send!(self.id(), c"newBufferWithLength:options:" -> Id,
                            len => usize, 0 => usize);
            let handle = Owned(require(raw, Error::Allocation)?);
            if send!(handle.0, c"length" -> usize) != len
                || send!(handle.0, c"storageMode" -> usize) != 0
            {
                return Err(Error::Allocation);
            }
            let ptr = require(send!(handle.0, c"contents" -> Id), Error::Allocation)?;
            ptr::write_bytes(ptr.cast::<u8>(), CANARY, len);
            Buffer { handle, len }
        };
        buffer.allocated()?;
        self.check(0)?;
        Ok(buffer)
    }

    fn ranges(&self, buffers: &[Option<Buffer>; 6]) -> Result<Ranges, Error> {
        let mut ranges = [None; 6];
        for (slot, buffer) in ranges.iter_mut().zip(buffers) {
            let Some(buffer) = buffer else { continue };
            // SAFETY: borrowed MTLResource.device is compared while the
            // resource, its owner and this device are all live.
            if unsafe { send!(buffer.handle.0,c"device" -> Id) } != self.id() {
                return Err(Error::Input);
            }
            *slot = Some((buffer.address()?, buffer.len));
        }
        Ok(ranges)
    }

    pub(in crate::device::metal::runtime) fn encode_indirect(
        &self,
        pipeline: &Pipeline,
        buffers: &[Option<Buffer>; 6],
        rows: u32,
        block: u32,
    ) -> Result<Command, Error> {
        // SAFETY: MTLComputePipelineState.device returns a borrowed device.
        let owner = unsafe { send!(pipeline.state.0,c"device" -> Id) };
        if owner != self.id() || pipeline.memory_width != Some(block) {
            return Err(Error::Pipeline);
        }
        let root = buffers[0].as_ref().ok_or(Error::Input)?;
        let flags = access(rows, block, self.ranges(buffers)?, root.header()?)?;
        let command = self.command()?;
        // SAFETY: exact HCVM header, disjoint live same-device allocations and
        // checked one-dimensional geometry. The retaining command buffer owns
        // every indirect resource declared here until completion.
        unsafe {
            let encoder = require(
                send!(command.raw,c"computeCommandEncoder" -> Id),
                Error::Dispatch,
            )?;
            for (resource, usage) in buffers.iter().zip(flags).skip(1) {
                if let Some(buffer) = resource {
                    send!(encoder,c"useResource:usage:" -> (), buffer.handle.0 => Id,usage => usize);
                }
            }
            encode(encoder, pipeline, root, rows, block);
        }
        Ok(command)
    }
}

impl Buffer {
    pub(in crate::device::metal::runtime) fn allocated(&self) -> Result<u64, Error> {
        // SAFETY: MTLResource.allocatedSize is an NSUInteger on this live object.
        let occupied = unsafe { send!(self.handle.0,c"allocatedSize" -> usize) };
        size(self.len, occupied)
    }

    fn header(&self) -> Result<Header, Error> {
        if self.len != size_of::<Header>() {
            return Err(Error::Input);
        }
        // SAFETY: HCVM roots are initialized in full, updated only by the
        // worker between completed commands and read-only on the device.
        unsafe {
            let data = require(send!(self.handle.0,c"contents" -> Id), Error::Allocation)?;
            Ok(ptr::read_unaligned(data.cast::<Header>()))
        }
    }
}

#[cfg(test)]
mod tests;
