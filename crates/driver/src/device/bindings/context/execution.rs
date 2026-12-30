//! The only kernel launch site. Handles never leave the current thread or context.

use super::{Error, Fault, Library, Link, Raw, Session, Stage, c_int, c_void, ok, populated};
use crate::device::probe::{
    Job,
    dispatch::{self, Engine, Event, Output},
};
mod arenas;
mod capacity;
mod child;
mod pinned;
mod publication;
mod slots;
use crate::device::probe::memory::SLOTS;
use hermeneutic_memory::arena::Access;
use hermeneutic_schema::batch::Mode;
use std::{ptr, time::Instant};

#[cfg(test)]
#[path = "../../tests/launch.rs"]
mod tests;

table! {
    Operations,
    prepare:c"cuFuncLoad"(Raw),
    count:c"cuFuncGetParamCount"(Raw,*mut usize),
    param:c"cuFuncGetParamInfo"(Raw,usize,*mut usize,*mut usize),
    allocate:c"cuMemAlloc_v2"(*mut u64,usize),
    release:c"cuMemFree_v2"(u64),
    upload:c"cuMemcpyHtoD_v2"(u64,*const c_void,usize),
    fill:c"cuMemsetD8_v2"(u64,u8,usize),
    download:c"cuMemcpyDtoH_v2"(*mut c_void,u64,usize),
    stream_create:c"cuStreamCreate"(*mut Raw,u32),
    stream_destroy:c"cuStreamDestroy_v2"(Raw),
    finish:c"cuStreamSynchronize"(Raw),
    create:c"cuEventCreate"(*mut Raw,u32),
    destroy:c"cuEventDestroy_v2"(Raw),
    record:c"cuEventRecord"(Raw,Raw),
    wait:c"cuEventSynchronize"(Raw),
    elapsed:c"cuEventElapsedTime_v2"(*mut f32,Raw,Raw),
    drain:c"cuCtxSynchronize"(),
}

table! {
    Launcher,
    launch:c"cuLaunchKernel"(Raw,u32,u32,u32,u32,u32,u32,u32,Raw,*mut Raw,*mut Raw),
}

// The standalone launch surface makes it possible to audit the argument
// packing without making the rest of the driver callable by tests.
trait Invoke {
    /// # Safety
    /// Live function from this context. The two arguments have been
    /// independently checked against the driver's parameter metadata.
    /// The live, non-null stream belongs to the same context.
    unsafe fn invoke(&self, function: Raw, job: Job, stream: Raw, args: &mut [Raw; 2]) -> i32;
}

impl Invoke for Launcher {
    unsafe fn invoke(&self, function: Raw, job: Job, stream: Raw, args: &mut [Raw; 2]) -> i32 {
        // SAFETY: the caller holds both argument values until launch returns.
        // One checked 1D grid on this live stream, no dynamic shared memory.
        unsafe {
            (self.launch)(
                function,
                job.grid(),
                1,
                1,
                job.block(),
                1,
                1,
                0,
                stream,
                args.as_mut_ptr(),
                ptr::null_mut(),
            )
        }
    }
}

#[derive(Default)]
struct Buffer {
    address: u64,
    len: usize,
}

impl Buffer {
    fn check(&self, len: usize) -> Result<(), i32> {
        if self.address == 0 || !self.address.is_multiple_of(8) || self.len != len || len == 0 {
            return Err(-1);
        }
        self.address.checked_add(len as u64).ok_or(-1)?;
        Ok(())
    }
}

fn parameter(index: usize, offset: usize, size: usize) -> Result<(), i32> {
    match (index, offset, size) {
        (0, 0, 8) | (1, 8, 4) => Ok(()),
        _ => Err(-1),
    }
}

fn elapsed_ns(ms: f32) -> Result<u64, i32> {
    if !ms.is_finite() || ms < 0.0 {
        return Err(-1);
    }
    Ok((f64::from(ms) * 1_000_000.0).ceil() as u64)
}

struct Kernel<'a, 'b> {
    session: &'a mut Session<'b>,
    calls: Operations,
    launcher: &'a dyn Invoke,
    rss: fn() -> Option<u64>,
    data: Buffer,
    publication: Option<publication::Root>,
    capacity: Option<capacity::Queue>,
    slots: [Buffer; SLOTS],
    allocations: u64,
    stream: Raw,
    events: [Raw; 2],
    phase: Option<(Mode, u32)>,
    clock: Instant,
}

fn operations() -> Result<(Operations, Launcher), Fault> {
    let calls = Library::open(c"/usr/lib/libcuda.so.1")
        .and_then(Operations::load)
        .map_err(|_| Fault::at(Stage::Parameters, -1))?;
    let launcher = Library::open(c"/usr/lib/libcuda.so.1")
        .and_then(Launcher::load)
        .map_err(|_| Fault::at(Stage::Parameters, -1))?;
    Ok((calls, launcher))
}

pub(super) fn run(
    session: &mut Session<'_>,
    job: Job,
    input: &[u8],
    permit: impl FnMut() -> bool,
    hook: Option<crate::device::pressure::Hook<'_>>,
) -> Result<Output, Fault> {
    if job.count() == 0 {
        return Ok(Output::default());
    }
    let (calls, launcher) = operations()?;
    let mut kernel = Kernel {
        launcher: &launcher,
        rss: crate::telemetry::resident,
        session,
        calls,
        data: Buffer::default(),
        publication: None,
        capacity: None,
        slots: Default::default(),
        allocations: 0,
        stream: ptr::null_mut(),
        events: [ptr::null_mut(); 2],
        phase: None,
        clock: Instant::now(),
    };
    if let Some(hook) = hook {
        let Job::Memory(probe) = job else {
            return Err(Fault::at(Stage::Protocol, -1));
        };
        return dispatch::pressure(&mut kernel, probe, hook);
    }
    execute(&mut kernel, job, input, permit)
}

fn execute(
    kernel: &mut Kernel<'_, '_>,
    job: Job,
    input: &[u8],
    mut permit: impl FnMut() -> bool,
) -> Result<Output, Fault> {
    match job {
        Job::Batch(batch) => {
            let frame = batch
                .frame(input)
                .map_err(|_| Fault::at(Stage::Protocol, -1))?;
            kernel.prepare_program(&mut permit)?;
            dispatch::transfer(kernel, job, frame, permit)
        }
        Job::Memory(p) if p.capacity_job().is_some() => dispatch::capacity(kernel, p, permit),
        Job::Memory(p) if p.is_publication() => dispatch::publication(kernel, p, permit),
        Job::Memory(p) if p.is_arena() => dispatch::arenas(kernel, p, permit),
        Job::Memory(p) => dispatch::measure(kernel, p, permit),
        _ => dispatch::run(kernel, job, permit),
    }
}

impl Kernel<'_, '_> {
    fn argument(&self, index: usize) -> Result<(), i32> {
        let (mut pos, mut size) = (usize::MAX, 0);
        // SAFETY: live function, index below the verified count, two exclusive
        // initialized size_t outputs. The driver never retains these addresses.
        ok(unsafe { (self.calls.param)(self.session.function, index, &mut pos, &mut size) })?;
        parameter(index, pos, size)
    }

    fn obtain(&mut self, len: usize) -> Result<Buffer, i32> {
        self.allocations = self.allocations.checked_add(1).ok_or(-1)?;
        let mut address = 0;
        // SAFETY: one bounded allocation, current admitted context, initialized
        // CUdeviceptr output. Only this transfer can release the returned handle.
        ok(unsafe { (self.calls.allocate)(&mut address, len) })?;
        if address == 0 {
            return Err(-1);
        }
        Ok(Buffer { address, len })
    }

    fn free(&self, old: Buffer) -> i32 {
        if old.address == 0 {
            return -1;
        }
        // SAFETY: no pending launches or copies. Exact allocation base,
        // removed before release. No interior or host pointer can reach free.
        unsafe { (self.calls.release)(old.address) }
    }
}

impl Engine for Kernel<'_, '_> {
    fn queue(&mut self, job: Job, rows: &mut [u32]) -> Result<(), i32> {
        self.control(job, rows)
    }
    fn select(&mut self, phase: Option<(Mode, u32)>) -> Result<(), i32> {
        self.choose(phase)
    }
    fn parameters(&mut self) -> Result<(), i32> {
        let f = self.session.function;
        populated(f)?;
        let mut count = 0;
        // SAFETY: borrowed function, live context. Resolve lazy loading before
        // timing or allocating, then obtain a count in an exclusive size_t.
        unsafe {
            ok((self.calls.prepare)(f))?;
            ok((self.calls.count)(f, &mut count))?;
        }
        if count != 2 {
            return Err(-1);
        }
        self.argument(0)?;
        self.argument(1)
    }

    fn available(&mut self) -> Result<u64, i32> {
        self.session.free()
    }

    fn allocate(&mut self, size: usize) -> Result<(), i32> {
        if size == 0 || size != self.session.job.frame() || self.data.address != 0 {
            return Err(-1);
        }
        if self.session.job.capacity_injection() == 1 {
            return Err(-601);
        }
        let physical = match self.session.job {
            Job::Memory(p) if p.is_arena() || p.is_publication() || p.capacity_job().is_some() => {
                hermeneutic_memory::probe::PAGE as usize
            }
            _ => size,
        };
        self.data = self.obtain(physical)?;
        // Only the root prefix can be uploaded or passed to a launch.
        self.data.len = size;
        Ok(())
    }

    fn upload(&mut self, data: &[u8]) -> Result<(), i32> {
        self.check_data(data.len(), Access::Write)?;
        // SAFETY: entire initialized slice and distinct live device allocation
        // of the same length. No host borrow escapes. DMA is fenced next.
        ok(unsafe { (self.calls.upload)(self.data.address, data.as_ptr().cast(), data.len()) })
    }

    fn uploaded(&mut self) -> Result<(), i32> {
        // SAFETY: current private context. Await completion of the default
        // stream copy before the nonblocking stream may read the allocation.
        ok(unsafe { (self.calls.drain)() })
    }

    fn stream(&mut self) -> Result<(), i32> {
        if !self.stream.is_null() {
            return Err(-1);
        }
        // SAFETY: exclusive, null-initialized output. Create exactly one
        // CU_STREAM_NON_BLOCKING in the current private context.
        ok(unsafe { (self.calls.stream_create)(&mut self.stream, 1) })?;
        populated(self.stream)
    }

    fn event(&mut self, event: Event) -> Result<(), i32> {
        let handle = &mut self.events[event as usize];
        if !handle.is_null() {
            return Err(-1);
        }
        // SAFETY: unique null-initialized output and current context.
        // CU_EVENT_BLOCKING_SYNC enables timing and avoids a busy host wait.
        ok(unsafe { (self.calls.create)(handle, 1) })?;
        populated(*handle)
    }

    fn now_us(&self) -> u64 {
        self.clock
            .elapsed()
            .as_micros()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn record(&mut self, event: Event) -> Result<(), i32> {
        let handle = self.events[event as usize];
        populated(handle)?;
        populated(self.stream)?;
        // SAFETY: a live event on this context's private stream. Both events
        // and the intervening launch use this single ordered stream.
        ok(unsafe { (self.calls.record)(handle, self.stream) })
    }

    fn submit(&mut self, job: Job) -> Result<(), i32> {
        self.check_data(job.frame(), Access::Read)?;
        populated(self.stream)?;
        let (function, mut count) = self.arguments(job)?;
        let mut ptr_value = self.data.address;
        if job != self.session.job || job.grid() == 0 {
            return Err(-1);
        }
        let mut args: [Raw; 2] = [
            ptr::from_mut(&mut ptr_value).cast(),
            ptr::from_mut(&mut count).cast(),
        ];
        // SAFETY: the verified function has (CUdeviceptr, u32) parameters.
        // The driver copies argument values during this call. Only the opaque
        // device address and count (or validated private row mask) reach the GPU. The allocation stays live
        // through synchronization. The job matches the resolved entry and
        // the exact allocation. The sealed job constructor bounds grid and
        // allocation together. Every entry checks the range before access.
        ok(unsafe { self.launcher.invoke(function, job, self.stream, &mut args) })
    }

    fn wait(&mut self) -> Result<(), i32> {
        let handle = self.events[Event::End as usize];
        populated(handle)?;
        // SAFETY: live completion event, already recorded after submission.
        ok(unsafe { (self.calls.wait)(handle) })
    }

    fn finish(&mut self) -> Result<(), i32> {
        populated(self.stream)?;
        // SAFETY: live private queue. Check its own deferred status after
        // the event, before any readback or use of the event duration.
        ok(unsafe { (self.calls.finish)(self.stream) })
    }

    fn elapsed(&mut self) -> Result<u64, i32> {
        let [a, b] = self.events;
        populated(a)?;
        populated(b)?;
        let mut ms = f32::NAN;
        // SAFETY: both events completed on this context, timing enabled,
        // exclusive aligned float output. Timing is never simulation state.
        ok(unsafe { (self.calls.elapsed)(&mut ms, a, b) })?;
        elapsed_ns(ms)
    }

    fn download(&mut self, bytes: &mut [u8]) -> Result<(), i32> {
        self.check_data(bytes.len(), Access::Read)?;
        // SAFETY: submission completed, device allocation still live, output
        // exclusively borrowed and exactly sized for this synchronous copy.
        ok(unsafe {
            (self.calls.download)(bytes.as_mut_ptr().cast(), self.data.address, bytes.len())
        })
    }

    fn drain(&mut self) -> i32 {
        // SAFETY: this private context is still current and accepts no new work.
        unsafe { (self.calls.drain)() }
    }

    fn close(&mut self, event: Event) -> i32 {
        let handle = std::mem::replace(&mut self.events[event as usize], ptr::null_mut());
        if handle.is_null() {
            return -1;
        }
        // SAFETY: this event was created by the matched table, all work is
        // quiescent and the handle was removed before the single release.
        unsafe { (self.calls.destroy)(handle) }
    }

    fn close_stream(&mut self) -> i32 {
        let stream = std::mem::replace(&mut self.stream, ptr::null_mut());
        if stream.is_null() {
            return -1;
        }
        // SAFETY: the queue is quiescent and both events have been retired
        // or reported as failures. Consume this unique handle exactly once.
        unsafe { (self.calls.stream_destroy)(stream) }
    }

    fn release(&mut self) -> i32 {
        let slots = self.retire_all();
        // A later allocation could reuse the same numeric address.
        self.publication = None;
        let claims = self.finish_capacity();
        let old = std::mem::take(&mut self.data);
        let primary = self.free(old);
        [slots, claims, primary]
            .into_iter()
            .find(|&code| code != 0)
            .unwrap_or(0)
    }
}
