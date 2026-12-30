//! One terminal diagnostic on the transfer page after its last kernel.
//! The first three 16-byte regions of the root can now hold independent
//! revisions. Neither a CUDA address nor a host pointer enters the ledger.

use super::{Error, Library, Raw, c_int, c_void, dispatch, ok, populated};
use dispatch::Pinned;
use hermeneutic_memory::arena::{Access, Arena, Handle};
use std::ptr;

#[cfg(test)]
mod mock;
#[cfg(test)]
mod tests;

const PAGE: usize = 4096;
const LANES: usize = 3;
type Block = [u8; 16];

// Load only for the arena probe. Ordinary jobs require no extra CUDA symbols.
table! {
    Copies,
    allocate:c"cuMemAllocHost_v2"(*mut Raw,usize),
    release:c"cuMemFreeHost"(Raw),
    upload:c"cuMemcpyHtoDAsync_v2"(u64,*const c_void,usize,Raw),
    download:c"cuMemcpyDtoHAsync_v2"(Raw,u64,usize,Raw),
    stream:c"cuStreamCreate"(*mut Raw,u32),
    close:c"cuStreamDestroy_v2"(Raw),
    finish:c"cuStreamSynchronize"(Raw),
    create:c"cuEventCreate"(*mut Raw,u32),
    destroy:c"cuEventDestroy_v2"(Raw),
    record:c"cuEventRecord"(Raw,Raw),
    wait:c"cuEventSynchronize"(Raw),
    drain:c"cuCtxSynchronize"(),
}

#[derive(Clone, Copy)]
enum Copying {
    Upload,
    Download(usize),
}

#[derive(Default)]
enum State {
    #[default]
    Idle,
    // A failed enqueue, record or fence never makes a page reusable.
    Uncertain,
    Pending(Copying),
    Readable,
}

#[derive(Default)]
struct Lane {
    host: Raw,
    stream: Raw,
    event: Raw,
    state: State,
    // Device bytes are meaningful only after an upload fence. The previous
    // root contents include addresses and must never be downloaded here.
    written: bool,
}

struct Ring<'a> {
    map: &'a Arena<1>,
    key: Handle,
    base: u64,
    calls: Copies,
    lanes: [Lane; LANES],
    allocated: u64,
    released: u64,
    closed: bool,
}

pub(super) fn run(
    map: &Arena<1>,
    key: Handle,
    base: u64,
    revisions: &[Block; 2],
) -> Result<[u64; 16], i32> {
    #[cfg(not(test))]
    let calls = Library::open(c"/usr/lib/libcuda.so.1")
        .and_then(Copies::load)
        .map_err(|_| -1)?;
    #[cfg(test)]
    let calls = mock::table();
    let mut ring = Ring::new(map, key, base, calls);
    let trial = ring
        .open()
        .and_then(|()| dispatch::transfers(&mut ring, revisions));
    let closed = ring.close();
    let mut ledger = trial?;
    ledger[0] = closed?;
    Ok(ledger)
}

impl<'a> Ring<'a> {
    fn new(map: &'a Arena<1>, key: Handle, base: u64, calls: Copies) -> Self {
        Self {
            map,
            key,
            base,
            calls,
            lanes: Default::default(),
            allocated: 0,
            released: 0,
            closed: false,
        }
    }

    fn open(&mut self) -> Result<(), i32> {
        if self.closed || self.allocated != 0 {
            return Err(-1);
        }
        for lane in &mut self.lanes {
            let mut handle = ptr::null_mut();
            // SAFETY: private current context and independent initialized
            // outputs. Adopt only successful allocations, one page per lane.
            ok(unsafe { (self.calls.allocate)(&mut handle, PAGE) })?;
            populated(handle)?;
            lane.host = handle;
            self.allocated += 1;
            lane.stream = create(self.calls.stream)?;
            lane.event = create(self.calls.create)?;
        }
        Ok(())
    }

    fn close(&mut self) -> Result<u64, i32> {
        if std::mem::replace(&mut self.closed, true) {
            return Err(-1);
        }
        let mut status = Ok(());
        if self.lanes.iter().any(Lane::busy) {
            // SAFETY: current private context. If quiescence cannot be
            // proved, leave every handle to context/process teardown.
            ok(unsafe { (self.calls.drain)() })?;
            status = Err(-1);
        }
        for lane in self.lanes.iter_mut().rev() {
            // SAFETY: every outstanding operation has finished. Consume each
            // acquired handle once, even if another release already failed.
            unsafe {
                status = status.and(retire(&mut lane.event, self.calls.destroy));
                status = status.and(retire(&mut lane.stream, self.calls.close));
                if !lane.host.is_null() {
                    let freed = retire(&mut lane.host, self.calls.release);
                    self.released += u64::from(freed.is_ok());
                    status = status.and(freed);
                }
            }
        }
        status?;
        if self.allocated != LANES as u64 || self.released != self.allocated {
            return Err(-1);
        }
        Ok(self.allocated * PAGE as u64)
    }

    fn address(&self, slot: usize, access: Access) -> Result<u64, i32> {
        if slot >= LANES {
            return Err(-1);
        }
        let bytes = size_of::<Block>() as u64;
        let offset = (slot as u64).checked_mul(bytes).ok_or(-1)?;
        self.map
            .address(&self.key, access, (offset, bytes), self.base)
            .map_err(|_| -1)
    }

    fn available(&mut self, slot: usize) -> Result<&mut Lane, i32> {
        if self.closed
            || self.allocated != LANES as u64
            || self
                .lanes
                .iter()
                .any(|l| matches!(l.state, State::Uncertain))
            || self.lanes.iter().filter(|l| l.busy()).count() >= 2
        {
            return Err(-1);
        }
        let lane = self.lanes.get_mut(slot).ok_or(-1)?;
        if lane.busy() || lane.event.is_null() {
            return Err(-1);
        }
        // Assume the driver may retain both endpoints even when the call
        // reports a deferred error from earlier work.
        lane.state = State::Uncertain;
        Ok(lane)
    }

    fn record(&mut self, slot: usize, direction: Copying) -> Result<(), i32> {
        let lane = &mut self.lanes[slot];
        // SAFETY: unique event in the same stream as the asynchronous copy.
        ok(unsafe { (self.calls.record)(lane.event, lane.stream) })?;
        lane.state = State::Pending(direction);
        Ok(())
    }
}

impl Lane {
    fn busy(&self) -> bool {
        matches!(self.state, State::Pending(_) | State::Uncertain)
    }
}

impl Pinned for Ring<'_> {
    fn upload(&mut self, slot: usize, bytes: &Block) -> Result<(), i32> {
        let dst = self.address(slot, Access::Write)?;
        if self.lanes.iter().any(|lane| {
            matches!(lane.state,
            State::Pending(Copying::Download(source)) if source == slot)
        }) {
            return Err(-1);
        }
        let upload = self.calls.upload;
        let lane = self.available(slot)?;
        lane.written = false;
        // SAFETY: exclusive pinned page with no pending DMA. Copy the stack
        // value first. Only the page and the checked root range outlive this
        // call, and neither can be reused before its event and stream fence.
        unsafe {
            lane.host.cast::<Block>().write(*bytes);
            ok(upload(dst, lane.host, bytes.len(), lane.stream))?;
        }
        self.record(slot, Copying::Upload)
    }

    fn download(&mut self, slot: usize, source: usize) -> Result<(), i32> {
        let src = self.address(source, Access::Read)?;
        if !self.lanes[source].written {
            return Err(-1);
        }
        let download = self.calls.download;
        let lane = self.available(slot)?;
        // SAFETY: checked, completed upload at the source. Poison stale host
        // bytes before requesting DMA. Both endpoints are held until wait.
        unsafe {
            lane.host.cast::<Block>().write([0xa5; 16]);
            ok(download(lane.host, src, size_of::<Block>(), lane.stream))?;
        }
        self.record(slot, Copying::Download(source))
    }

    fn wait(&mut self, slot: usize) -> Result<(), i32> {
        if self.closed {
            return Err(-1);
        }
        let lane = self.lanes.get_mut(slot).ok_or(-1)?;
        let State::Pending(direction) = lane.state else {
            return Err(-1);
        };
        lane.state = State::Uncertain;
        // SAFETY: the lane owns both live handles, the event was recorded
        // after the transfer. Neither endpoint is exposed on either error.
        unsafe {
            ok((self.calls.wait)(lane.event))?;
            ok((self.calls.finish)(lane.stream))?;
        }
        match direction {
            Copying::Upload => {
                lane.written = true;
                lane.state = State::Idle;
            }
            Copying::Download(_) => lane.state = State::Readable,
        }
        Ok(())
    }

    fn read(&self, slot: usize) -> Result<Block, i32> {
        let lane = self.lanes.get(slot).ok_or(-1)?;
        if self.closed || !matches!(lane.state, State::Readable) {
            return Err(-1);
        }
        // SAFETY: initialized pinned bytes after the two completion checks.
        // Return a value, never an alias to memory that can be recycled.
        Ok(unsafe { lane.host.cast::<Block>().read() })
    }
}

impl Drop for Ring<'_> {
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.close();
        }
    }
}

fn create(call: unsafe extern "C" fn(*mut Raw, u32) -> i32) -> Result<Raw, i32> {
    let mut handle = ptr::null_mut();
    // SAFETY: current context and exclusive output. Flag 1 requests a
    // nonblocking stream or a blocking-sync event, respectively.
    ok(unsafe { call(&mut handle, 1) })?;
    populated(handle)?;
    Ok(handle)
}

unsafe fn retire(handle: &mut Raw, release: unsafe extern "C" fn(Raw) -> i32) -> Result<(), i32> {
    if handle.is_null() {
        return Ok(());
    }
    // SAFETY: caller provides the matching destructor after quiescence.
    ok(unsafe { release(std::mem::replace(handle, ptr::null_mut())) })
}
