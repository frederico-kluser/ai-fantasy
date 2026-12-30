//! One-row HCVM dispatch for the transfer, persistent and temporary pages.
// Test plan before implementation:
// 1. Compare each arena header with Probe::record, including 64-bit pointers.
// 2. Reject malformed pages, wrong owners, queue, entry, width and operation.
// 3. Refuse a stale or modified root before encoding and check resource usage.
// 4. Count attempts per device and refuse overflow instead of wrapping.

use super::{
    Buffer, Command, Device, Error, Id, Owned, Pipeline, Queue, encode, objc_msgSend, objc_retain,
    require, sel_registerName,
};
use hermeneutic_memory::probe::PAGE;
use hermeneutic_schema::memory::{self as wire, Operation};

type Header = [u8; 4 * wire::WORDS];

#[derive(Clone, Copy)]
struct Page {
    owner: Id,
    base: u64,
    len: usize,
}

fn describe(buffer: &Buffer) -> Result<Page, Error> {
    // SAFETY: MTLResource.device is borrowed while the resource is alive.
    let owner = unsafe { send!(buffer.handle.0, c"device" -> Id) };
    Ok(Page {
        owner,
        base: buffer.address()?,
        len: buffer.len,
    })
}

fn pages([root, persistent, temporary]: &[Buffer; 3]) -> Result<[Page; 3], Error> {
    Ok([describe(root)?, describe(persistent)?, describe(temporary)?])
}

fn validate(pages: &[Page; 3]) -> Result<(), Error> {
    require(pages[0].owner, Error::Input)?;
    for (i, page) in pages.iter().enumerate() {
        if page.owner != pages[0].owner || page.len as u64 != PAGE {
            return Err(Error::Input);
        }
        if page.base == 0 || !page.base.is_multiple_of(256) {
            return Err(Error::Input);
        }
        page.base.checked_add(PAGE).ok_or(Error::Input)?;
        if pages[..i]
            .iter()
            .any(|prior| prior.base.abs_diff(page.base) < PAGE)
        {
            return Err(Error::Input);
        }
    }
    Ok(())
}

// The single-row Probe::record layout without its dynamic price and span
// vectors. Each revision is three eight-byte-aligned columns over 24 bytes.
fn header(pages: [Page; 3], op: Operation, width: u32) -> Result<Header, Error> {
    if op == Operation::Read || !matches!(width, 64 | 128 | 256) {
        return Err(Error::Input);
    }
    validate(&pages)?;
    let [_, p, t] = pages.map(|page| page.base);
    let columns = [
        p,
        p + 8,
        p + 16,
        p + 24,
        p + 32,
        p + 40,
        0,
        0,
        0,
        p + 48,
        t + 776,
    ];
    let fields = [wire::MAGIC, wire::VERSION, op as u32, 1, width, 0];
    let mut bytes = [0; 4 * wire::WORDS];
    let (prefix, addresses) = bytes.split_at_mut(4 * wire::HEADER);
    prefix.copy_from_slice(fields.map(u32::to_le_bytes).as_flattened());
    addresses.copy_from_slice(columns.map(u64::to_le_bytes).as_flattened());
    Ok(bytes)
}

pub(in crate::device::metal::runtime) fn arena_header(
    buffers: &[Buffer; 3],
    op: Operation,
    width: u32,
) -> Result<Header, Error> {
    header(pages(buffers)?, op, width)
}

fn geometry(device: Id, queue: Id, pipeline: Id, width: Option<u32>) -> Result<u32, Error> {
    if device != queue {
        return Err(Error::Input);
    }
    if device != pipeline {
        return Err(Error::Pipeline);
    }
    width
        .filter(|n| matches!(n, 64 | 128 | 256))
        .ok_or(Error::Pipeline)
}

fn access(op: Operation, expected: &Header, actual: &Header) -> Result<[usize; 2], Error> {
    // MTLResourceUsage is an NSUInteger bit set. Persistent storage contains
    // both input and output columns. Only Step writes temporary storage.
    const READ: usize = 1;
    const WRITE: usize = 2;
    if expected != actual {
        return Err(Error::Verification);
    }
    match op {
        Operation::Index => Ok([READ | WRITE, READ]),
        Operation::Step => Ok([READ | WRITE, READ | WRITE]),
        Operation::Read => Err(Error::Input),
    }
}

impl Device {
    pub(in crate::device::metal::runtime) fn arena_queue(&self) -> Result<Queue, Error> {
        // SAFETY: live device, newCommandQueue returns an owned (+1) queue.
        let queue = unsafe { send!(self.id(), c"newCommandQueue" -> Id) };
        Ok(Queue {
            handle: Owned(require(queue, Error::Dispatch)?),
        })
    }

    fn arena_width(&self, queue: &Queue, pipeline: &Pipeline) -> Result<u32, Error> {
        // SAFETY: both objects own a reference to their device throughout
        // these property reads. Neither borrowed value escapes this check.
        unsafe {
            let owner = send!(queue.handle.0, c"device" -> Id);
            let target = send!(pipeline.state.0, c"device" -> Id);
            geometry(self.id(), owner, target, pipeline.memory_width)
        }
    }

    pub(in crate::device::metal::runtime) fn encode_arena(
        &self,
        queue: &Queue,
        pipeline: &Pipeline,
        buffers: &[Buffer; 3],
        op: Operation,
    ) -> Result<Command, Error> {
        let width = self.arena_width(queue, pipeline)?;
        let pages = pages(buffers)?;
        if pages[0].owner != self.id() {
            return Err(Error::Input);
        }
        let expected = header(pages, op, width)?;
        let actual = root(&buffers[0])?;
        let usage = access(op, &expected, &actual)?;
        // SAFETY: take a separate +1 reference to the existing queue, so
        // dropping a command never consumes the persistent queue handle.
        let retained = unsafe { objc_retain(queue.handle.0) };
        let command = Command::on(Owned(require(retained, Error::Dispatch)?))?;
        // SAFETY: three disjoint, checked pages on the correct device.
        // Declare both indirect resources to the retaining command before
        // dispatching the reviewed one-row kernel with its immutable root.
        unsafe {
            let encoder = require(
                send!(command.raw, c"computeCommandEncoder" -> Id),
                Error::Dispatch,
            )?;
            for (buffer, flags) in buffers[1..].iter().zip(usage) {
                send!(encoder, c"useResource:usage:" -> (), buffer.handle.0 => Id, flags => usize);
            }
            encode(encoder, pipeline, &buffers[0], 1, width);
        }
        Ok(command)
    }
}

fn root(buffer: &Buffer) -> Result<Header, Error> {
    if buffer.len != PAGE as usize {
        return Err(Error::Input);
    }
    // SAFETY: the initialized shared page covers the entire HCVM prefix.
    // The device only reads this prefix and the single worker updates it
    // exclusively between completed commands. Copy out without aliasing.
    unsafe {
        let data = require(send!(buffer.handle.0, c"contents" -> Id), Error::Allocation)?;
        Ok(std::ptr::read_unaligned(data.cast::<Header>()))
    }
}

#[cfg(test)]
mod tests;
