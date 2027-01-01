//! Linux CUDA ABI. Isolated diagnostic launches are confined to the execution submodule.
//! All handles stay on their originating thread. Only the owning context
//! may unload the module. The function is borrowed until unload.

use super::{Api, Driver, Error, Library, c_char, c_int, c_void};
use crate::device::{
    image::Image,
    link::{self, Fault, Link, Receipt, Stage},
    probe::Job,
};
use std::ptr;

type Raw = *mut c_void;

table! {
    Cuda,
    create:c"cuCtxCreate_v2"(*mut Raw,u32,i32),
    destroy:c"cuCtxDestroy_v2"(Raw),
    free:c"cuMemGetInfo_v2"(*mut usize,*mut usize),
    load:c"cuModuleLoadData"(*mut Raw,*const c_void),
    load_ex:c"cuModuleLoadDataEx"(*mut Raw,*const c_void,u32,*mut u32,*mut Raw),
    unload:c"cuModuleUnload"(Raw),
    find:c"cuModuleGetFunction"(*mut Raw,Raw,*const c_char),
    attribute:c"cuFuncGetAttribute"(*mut i32,i32,Raw),
}

impl Cuda {
    fn compile(&self, image: Image, job: Job) -> Result<Raw, i32> {
        let code = image.bytes().as_ptr().cast();
        let mut module = ptr::null_mut();
        if job.image() == hermeneutic_schema::batch::Mode::History.image() {
            // The large history module is compiled afresh for every supervised job.
            const CU_JIT_OPTIMIZATION_LEVEL: u32 = 7;
            let mut option = CU_JIT_OPTIMIZATION_LEVEL;
            let mut level = ptr::without_provenance_mut(1);
            // SAFETY: Linux CUDA uses a 32-bit option tag and stores this unsigned
            // scalar in the void* slot itself. Both arrays contain one element.
            // The validated, NUL-terminated PTX and all outputs outlive the call.
            ok(unsafe { (self.load_ex)(&mut module, code, 1, &mut option, &mut level) })?;
        } else {
            // SAFETY: static reviewed PTX and an exclusive, aligned module output.
            ok(unsafe { (self.load)(&mut module, code) })?;
        }
        populated(module)?;
        Ok(module)
    }
}

struct Session<'a> {
    driver: &'a Driver,
    device: i32,
    table: Cuda,
    context: Raw,
    members: Vec<Member>,
    module: Raw,
    function: Raw,
    other: Raw,
    job: Job,
}

fn ok(status: i32) -> Result<(), i32> {
    if status == 0 { Ok(()) } else { Err(status) }
}

// All program members are owned by the same context. The temporary
// lookup state is restored even if the entry or the ABI is rejected.
struct Member {
    job: Job,
    module: Raw,
    function: Raw,
    other: Raw,
}
impl Session<'_> {
    fn park(&mut self, next: Job) -> Member {
        use std::mem::replace;
        Member {
            job: replace(&mut self.job, next),
            module: replace(&mut self.module, ptr::null_mut()),
            function: replace(&mut self.function, ptr::null_mut()),
            other: replace(&mut self.other, ptr::null_mut()),
        }
    }
    fn restore(&mut self, saved: Member) {
        let member = self.park(saved.job);
        self.module = saved.module;
        self.function = saved.function;
        self.other = saved.other;
        if !member.module.is_null() {
            self.members.push(member);
        }
    }
    fn retire_members(&mut self) -> i32 {
        let mut status = 0;
        while let Some(member) = self.members.pop() {
            // SAFETY: only successful loads enter the stack. The parent
            // calls unload only after quiescence. No handle is reused.
            let code = unsafe { (self.table.unload)(member.module) };
            if status == 0 {
                status = code
            }
        }
        status
    }
}

fn populated(value: Raw) -> Result<(), i32> {
    if value.is_null() { Err(-1) } else { Ok(()) }
}

pub(in crate::device) fn load(
    driver: &Driver,
    device: i32,
    image: Image,
    request: (Job, &[u8], Option<crate::device::pressure::Hook<'_>>),
    permit: impl FnMut() -> bool,
) -> Result<Receipt, Fault> {
    let (job, input, hook) = request;
    let table = Library::open(c"/usr/lib/libcuda.so.1")
        .and_then(Cuda::load)
        .map_err(|_| Fault::at(Stage::Load, -1))?;
    let mut session = Session {
        driver,
        device,
        table,
        context: ptr::null_mut(),
        members: Vec::new(),
        module: ptr::null_mut(),
        function: ptr::null_mut(),
        other: ptr::null_mut(),
        job,
    };
    link::qualify(&mut session, image, |s| {
        execution::run(s, job, input, permit, hook)
    })
}

impl Session<'_> {
    fn lookup(&self, name: &'static std::ffi::CStr) -> Result<Raw, i32> {
        populated(self.module)?;
        let mut handle = ptr::null_mut();
        // SAFETY: static name and live module in the current context.
        // The handle is borrowed only until this session unloads the module.
        ok(unsafe { (self.table.find)(&mut handle, self.module, name.as_ptr()) })?;
        populated(handle)?;
        Ok(handle)
    }

    fn version(&self, handle: Raw) -> Result<i32, i32> {
        populated(handle)?;
        let mut version = 0;
        // SAFETY: exclusive int output, CU_FUNC_ATTRIBUTE_BINARY_VERSION,
        // function borrowed from this module. No host dereference.
        ok(unsafe { (self.table.attribute)(&mut version, 6, handle) })?;
        Ok(version)
    }
}

impl Link for Session<'_> {
    fn create(&mut self) -> Result<(), i32> {
        self.driver.idle(self.device).map_err(|_| -1)?;
        // SAFETY: live initialized driver, device from this driver's inventory,
        // unique aligned output, CU_CTX_SCHED_BLOCKING_SYNC. This thread
        // keeps the created context current until its paired destruction.
        ok(unsafe { (self.table.create)(&mut self.context, 4, self.device) })?;
        populated(self.context)
    }

    fn free(&mut self) -> Result<u64, i32> {
        populated(self.context)?;
        let mut free = 0;
        let mut total = 0;
        // SAFETY: current context. Two exclusive initialized size_t outputs
        // with no retained borrows or outstanding device operations.
        ok(unsafe { (self.table.free)(&mut free, &mut total) })?;
        if total == 0 || free > total {
            return Err(-1);
        }
        Ok(free as u64)
    }

    fn load(&mut self, image: Image) -> Result<(), i32> {
        populated(self.context)?;
        self.module = self.table.compile(image, self.job)?;
        Ok(())
    }

    fn find(&mut self) -> Result<(), i32> {
        let name = self.job.entry();
        let other = if name == c"hc_abi_v1" {
            c"hc_dispatch_v1"
        } else {
            c"hc_abi_v1"
        };
        let selected = self.lookup(name)?;
        let second = self.lookup(other)?;
        if selected == second {
            return Err(-1);
        }
        self.function = selected;
        self.other = second;
        Ok(())
    }

    fn binary(&mut self) -> Result<i32, i32> {
        let selected = self.version(self.function)?;
        let other = self.version(self.other)?;
        if selected != other {
            return Err(-1);
        }
        Ok(selected)
    }

    fn absent(&mut self) -> i32 {
        let mut missing = ptr::null_mut();
        // SAFETY: same lookup contract. The output is separate, never used
        // or invoked, even on an unexpected success.
        unsafe { (self.table.find)(&mut missing, self.module, c"hc_not_exported".as_ptr()) }
    }

    fn unload(&mut self) -> i32 {
        let first = self.retire_members();
        self.function = ptr::null_mut();
        self.other = ptr::null_mut();
        let module = std::mem::replace(&mut self.module, ptr::null_mut());
        // SAFETY: successful load, all borrows ended, no launch in flight.
        // Ownership was removed before this single release attempt.
        let parent = unsafe { (self.table.unload)(module) };
        if first == 0 { parent } else { first }
    }

    fn destroy(&mut self) -> i32 {
        let context = std::mem::replace(&mut self.context, ptr::null_mut());
        // SAFETY: the owner paired this context with exactly one create.
        // No module or function handle can be reused after this point.
        unsafe { (self.table.destroy)(context) }
    }

    fn inactive(&mut self) -> i32 {
        match self.driver.idle(self.device) {
            Ok(()) => 0,
            Err(_) => -1,
        }
    }
}

#[cfg(test)]
#[path = "../tests/context.rs"]
mod tests;

mod execution;
