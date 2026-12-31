//! Darwin 64-bit Objective-C ABI. Handles and selectors stay on this thread.

use super::{Error, budget};
use std::cell::Cell;
use std::ffi::{CStr, c_char, c_void};
use std::ptr::{self, NonNull};

type Id = *mut c_void;
// objc.h specifies a native bool on Apple silicon and signed char on Intel.
#[cfg(target_arch = "aarch64")]
type Bool = bool;
#[cfg(not(target_arch = "aarch64"))]
type Bool = i8;

#[repr(C)]
struct Size(usize, usize, usize);

// SAFETY: platform frameworks used by Metal discovery and NSString.
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {}

// SAFETY: link the platform Foundation framework only.
#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {}

// SAFETY: the default device is returned with +1 ownership.
#[link(name = "Metal", kind = "framework")]
unsafe extern "C" {
    fn MTLCreateSystemDefaultDevice() -> Id;
}

// SAFETY: Darwin SDK declarations. Every message is cast to the exact ABI of
// the selected method before calling. No selectors come from callers.
#[link(name = "objc")]
unsafe extern "C" {
    fn sel_registerName(name: *const c_char) -> Id;
    fn objc_getClass(name: *const c_char) -> Id;
    fn objc_msgSend();
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(pool: Id);
    fn objc_retain(value: Id) -> Id;
    fn objc_release(value: Id);
    fn dispatch_data_create(data: *const u8, size: usize, queue: Id, destructor: Id) -> Id;
    fn dispatch_release(value: Id);
    fn sysctlbyname(key: *const c_char, data: Id, size: *mut usize, new: Id, n: usize) -> i32;
}

// A fixed prototype matters on Apple silicon, especially for MTLSize.
// Each invocation requires an unsafe block at the reviewed call site.
macro_rules! send {
    ($obj:expr, $sel:literal -> $ret:ty $(, $arg:expr => $ty:ty)*) => {{
        let function = std::mem::transmute::<
            unsafe extern "C" fn(),
            unsafe extern "C" fn(Id, Id $(, $ty)*) -> $ret,
        >(objc_msgSend);
        function($obj, sel_registerName($sel.as_ptr()) $(, $arg)*)
    }};
}

mod arena;
mod indirect;
pub(super) use arena::arena_header;

pub(super) fn pressure() -> Result<(), Error> {
    let mut level = 0u32;
    let mut size = size_of_val(&level);
    let key = c"kern.memorystatus_vm_pressure_level";
    // SAFETY: fixed read-only name and one exclusive, initialized four-byte
    // output with its own size slot. No pointer survives the call.
    let status = unsafe {
        sysctlbyname(
            key.as_ptr(),
            ptr::from_mut(&mut level).cast(),
            &mut size,
            ptr::null_mut(),
            0,
        )
    };
    if status == 0 && size == 4 && level == 1 {
        return Ok(());
    }
    Err(Error::Pressure)
}

pub(super) struct Pool(Id);

impl Pool {
    pub(super) fn open() -> Result<Self, Error> {
        // SAFETY: push and pop are paired in LIFO order on the calling thread.
        let token = unsafe { objc_autoreleasePoolPush() };
        Ok(Self(require(token, Error::Unavailable)?))
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        // SAFETY: this thread's token is consumed only once, after all owners.
        unsafe { objc_autoreleasePoolPop(self.0) }
    }
}

fn require(object: Id, error: Error) -> Result<Id, Error> {
    NonNull::new(object).map(NonNull::as_ptr).ok_or(error)
}

// Only +1 returns are placed in Owned. Autoreleased encoders and NSString
// values are borrowed only within the calling worker's current pool.
struct Owned(Id);

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: each +1 return is released exactly once.
        unsafe { objc_release(self.0) }
    }
}

pub(super) struct Device {
    handle: Owned,
    allocations: Cell<u64>,
}
pub(super) struct Queue {
    handle: Owned,
}

fn record_allocation(count: &Cell<u64>) -> Result<(), Error> {
    count.set(count.get().checked_add(1).ok_or(Error::Budget)?);
    Ok(())
}

pub(super) struct Pipeline {
    state: Owned,
    grid: super::Grid,
    // Restrict indirect dispatch to the reviewed HCVM entry and geometry.
    memory_width: Option<u32>,
}
// MTLPipeline.h declares MTLShaderValidation as NSInteger. The default
// policy (0) is not evidence of instrumentation on this particular pipeline.
pub(super) fn validation(state: Option<isize>) -> Result<(), Error> {
    match state {
        Some(1) => Ok(()),
        _ => Err(Error::Pipeline),
    }
}

fn audit(state: &Owned, entry: &CStr, block: u32) -> Result<(), Error> {
    if std::env::var_os("HC_METAL_REQUIRE_VALIDATION").is_none() {
        return Ok(());
    }
    // SAFETY: state owns a live MTLComputePipelineState. Query the
    // optional selector before calling it. The result is a signed integer.
    let current = unsafe {
        let method = sel_registerName(c"shaderValidation".as_ptr());
        let responds = send!(state.0, c"respondsToSelector:" -> Bool, method => Id);
        (responds != Bool::default()).then(|| send!(state.0, c"shaderValidation" -> isize))
    };
    validation(current).inspect_err(|_| {
        eprintln!("Erro: validação de shader inativa — Solução: confira o perfil Metal e a instrumentação da fila");
    })?;
    let name = entry.to_str().map_err(|_| Error::Pipeline)?;
    eprintln!("Metal shader_validation=enabled entry={name} width={block}");
    Ok(())
}

pub(super) struct Buffer {
    handle: Owned,
    len: usize,
}

fn string(text: &CStr) -> Result<Id, Error> {
    // SAFETY: NSString's UTF8 factory copies the live NUL-terminated argument.
    unsafe {
        let class = require(objc_getClass(c"NSString".as_ptr()), Error::Library)?;
        let name = send!(class, c"stringWithUTF8String:" -> Id, text.as_ptr() => *const c_char);
        require(name, Error::Library)
    }
}

impl Device {
    pub(super) fn open() -> Result<Self, Error> {
        // SAFETY: system-owned factory. Retain the device until after submission.
        let id = unsafe { MTLCreateSystemDefaultDevice() };
        let device = Self {
            handle: Owned(require(id, Error::Unavailable)?),
            allocations: Cell::new(0),
        };
        device.check(0)?;
        Ok(device)
    }

    /// Calls to either MTLBuffer factory on this device, including failures.
    pub(super) fn allocations(&self) -> u64 {
        self.allocations.get()
    }

    pub(super) fn name(&self) -> Result<String, Error> {
        // SAFETY: device owns its NSString property. Copy its NUL-terminated
        // UTF-8 representation before leaving this thread's autorelease pool.
        unsafe {
            let name = require(send!(self.id(), c"name" -> Id), Error::Unavailable)?;
            let text = send!(name, c"UTF8String" -> *const c_char);
            if text.is_null() {
                return Err(Error::Unavailable);
            }
            CStr::from_ptr(text)
                .to_str()
                .map(str::to_owned)
                .map_err(|_| Error::Unavailable)
        }
    }

    fn id(&self) -> Id {
        self.handle.0
    }

    pub(super) fn check(&self, bytes: u64) -> Result<(), Error> {
        pressure()?;
        let [used, limit, max] = self.counters();
        budget(bytes, max, limit, used)
    }

    fn counters(&self) -> [u64; 3] {
        // SAFETY: scalar MTLDevice properties on the same live device.
        unsafe {
            let max = send!(self.id(), c"maxBufferLength" -> usize);
            let limit = send!(self.id(), c"recommendedMaxWorkingSetSize" -> u64);
            let used = send!(self.id(), c"currentAllocatedSize" -> usize);
            [used as u64, limit, max as u64]
        }
    }

    fn library(&self, bytes: &[u8]) -> Result<Owned, Error> {
        // SAFETY: null destructor copies the embedded bytes. The returned +1
        // dispatch data stays alive through library creation, then is released.
        unsafe {
            let null: Id = ptr::null_mut();
            let data = dispatch_data_create(bytes.as_ptr(), bytes.len(), null, null);
            let data = require(data, Error::Library)?;
            let lib = send!(self.id(), c"newLibraryWithData:error:" -> Id,
                data => Id, ptr::null_mut() => *mut Id);
            dispatch_release(data);
            Ok(Owned(require(lib, Error::Library)?))
        }
    }

    pub(super) fn pipeline(
        &self,
        bytes: &[u8],
        entry: &CStr,
        block: u32,
    ) -> Result<Pipeline, Error> {
        let lib = self.library(bytes)?;
        let name = string(entry)?;
        // SAFETY: reviewed entry name and live library on this same device.
        // The optional NSError output is null and all +1 returns are owned.
        unsafe {
            let f = send!(lib.0, c"newFunctionWithName:" -> Id, name => Id);
            let function = Owned(require(f, Error::Pipeline)?);
            let raw = send!(self.id(), c"newComputePipelineStateWithFunction:error:" -> Id,
                function.0 => Id, ptr::null_mut() => *mut Id);
            let state = Owned(require(raw, Error::Pipeline)?);
            if send!(state.0, c"maxTotalThreadsPerThreadgroup" -> usize) < block as usize {
                return Err(Error::Pipeline);
            }
            audit(&state, entry, block)?;
            Ok(Pipeline {
                state,
                grid: super::Grid::new(entry),
                memory_width: (entry == c"hc_memory_v1").then_some(block),
            })
        }
    }

    pub(super) fn buffer(&self, bytes: &[u8]) -> Result<Buffer, Error> {
        let len = bytes.len();
        self.check(len as u64)?;
        record_allocation(&self.allocations)?;
        // SAFETY: zero options selects shared storage. Metal copies all
        // initialized host bytes and owns the copy before returning.
        unsafe {
            let value = send!(self.id(), c"newBufferWithBytes:length:options:" -> Id,
                bytes.as_ptr() => *const u8, len => usize, 0 => usize);
            let handle = Owned(require(value, Error::Allocation)?);
            if send!(handle.0, c"length" -> usize) != len {
                return Err(Error::Allocation);
            }
            Ok(Buffer { handle, len })
        }
    }
}

impl Buffer {
    pub(super) fn address(&self) -> Result<u64, Error> {
        // SAFETY: require GPU addressing before using the macOS 13+ selector.
        let base = unsafe {
            let selector = sel_registerName(c"gpuAddress".as_ptr());
            if send!(self.handle.0, c"respondsToSelector:" -> Bool, selector => Id)
                == Bool::default()
            {
                return Err(Error::Unavailable);
            }
            send!(self.handle.0, c"gpuAddress" -> u64)
        };
        if base == 0 || !base.is_multiple_of(8) || base.checked_add(self.len as u64).is_none() {
            return Err(Error::Allocation);
        }
        Ok(base)
    }

    /// # Safety
    /// Caller holds the only CPU access and no command is in flight.
    pub(super) unsafe fn contents(&mut self) -> Result<&mut [u8], Error> {
        // SAFETY: private shared storage initialized in full by buffer() or reserve(),
        // checked length, exclusively borrowed until the returned slice dies.
        unsafe {
            let data = send!(self.handle.0, c"contents" -> Id);
            let base = require(data, Error::Allocation)?;
            Ok(std::slice::from_raw_parts_mut(base.cast(), self.len))
        }
    }
}

pub(super) struct Command {
    _queue: Owned,
    raw: Id,
}

impl Device {
    pub(super) fn encode(
        &self,
        pipeline: &Pipeline,
        buffer: &Buffer,
        rows: u32,
        block: u32,
    ) -> Result<Command, Error> {
        let command = self.command()?;
        // SAFETY: the pipeline and buffer outlive encoding. The retained
        // command owns their GPU resources through completion.
        unsafe {
            let encoder = require(
                send!(command.raw, c"computeCommandEncoder" -> Id),
                Error::Dispatch,
            )?;
            encode(encoder, pipeline, buffer, rows, block);
        }
        Ok(command)
    }

    pub(super) fn copy(&self, from: &Buffer, to: &Buffer) -> Result<Command, Error> {
        if from.len < 16 || to.len < 16 || from.handle.0 == to.handle.0 {
            return Err(Error::Input);
        }
        let command = self.command()?;
        // SAFETY: distinct live Metal buffers, aligned offsets zero and a
        // checked extent. Both are retained by this command until completion.
        unsafe {
            let encoder = require(
                send!(command.raw, c"blitCommandEncoder" -> Id),
                Error::Dispatch,
            )?;
            send!(encoder, c"copyFromBuffer:sourceOffset:toBuffer:destinationOffset:size:" -> (),
                from.handle.0 => Id, 0 => usize, to.handle.0 => Id, 0 => usize, 16 => usize);
            send!(encoder, c"endEncoding" -> ());
        }
        Ok(command)
    }

    pub(super) fn command(&self) -> Result<Command, Error> {
        Command::on(self.arena_queue()?.handle)
    }
}

unsafe fn encode(encoder: Id, pipeline: &Pipeline, buffer: &Buffer, rows: u32, block: u32) {
    let groups = Size(pipeline.grid.groups(rows, block) as usize, 1, 1);
    let threads = Size(block as usize, 1, 1);
    // SAFETY: checked 1-D geometry and frame. Bind the shared buffer at
    // index zero and copy the 32-bit row count into index one. The reviewed
    // library bounds every access by count. Cooperative pilots use one
    // group per row and retain the original row count in buffer one.
    unsafe {
        send!(encoder, c"setComputePipelineState:" -> (), pipeline.state.0 => Id);
        send!(encoder, c"setBuffer:offset:atIndex:" -> (),
            buffer.handle.0 => Id, 0 => usize, 0 => usize);
        send!(encoder, c"setBytes:length:atIndex:" -> (),
            ptr::from_ref(&rows) => *const u32, 4 => usize, 1 => usize);
        send!(encoder, c"dispatchThreadgroups:threadsPerThreadgroup:" -> (),
            groups => Size, threads => Size);
        send!(encoder, c"endEncoding" -> ());
    }
}

impl Command {
    fn on(queue: Owned) -> Result<Self, Error> {
        // SAFETY: the queue is live. Own the autoreleased command until
        // drop even across pool boundaries and require retained GPU resources.
        unsafe {
            let raw = require(send!(queue.0, c"commandBuffer" -> Id), Error::Dispatch)?;
            if send!(raw, c"retainedReferences" -> Bool) == Bool::default() {
                return Err(Error::Dispatch);
            }
            Ok(Self {
                _queue: queue,
                raw: objc_retain(raw),
            })
        }
    }

    pub(super) fn commit(&self) {
        // SAFETY: encoded once with no outstanding CPU borrow or other writer.
        unsafe { send!(self.raw, c"commit" -> ()) }
    }

    pub(super) fn status(&self) -> usize {
        // SAFETY: the command is retained until drop.
        unsafe { send!(self.raw, c"status" -> usize) }
    }
}

impl Drop for Command {
    fn drop(&mut self) {
        // SAFETY: consume exactly the +1 from Command::on before the queue.
        unsafe { objc_release(self.raw) }
    }
}

impl Buffer {
    /// # Safety
    /// The caller must observe terminal success on the owning command and
    /// prevent any other command from writing this buffer until return.
    pub(super) unsafe fn sample(&self) -> Result<[u8; 16], Error> {
        if self.len < 16 {
            return Err(Error::Input);
        }
        // SAFETY: shared storage, initialized, checked extent, no concurrent write.
        unsafe {
            let data = send!(self.handle.0, c"contents" -> Id);
            let base = require(data, Error::Allocation)?;
            Ok(ptr::read_unaligned(base.cast()))
        }
    }
}
