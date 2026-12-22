//! Linux CUDA ABI. Isolated diagnostic launches are confined to the execution submodule.
//! All handles stay on their originating thread. Only the owning context
//! may unload the module. The function is borrowed until unload.

use super::{Api, Driver, Error, Library, c_char, c_int, c_void};
use crate::device::{
    image::Image,
    link::{self, Fault, Link, Receipt, Stage},
};
use std::ptr;

type Raw = *mut c_void;

table! {
    Cuda,
    create:c"cuCtxCreate_v2"(*mut Raw,u32,i32),
    destroy:c"cuCtxDestroy_v2"(Raw),
    free:c"cuMemGetInfo_v2"(*mut usize,*mut usize),
    load:c"cuModuleLoadData"(*mut Raw,*const c_void),
    unload:c"cuModuleUnload"(Raw),
    find:c"cuModuleGetFunction"(*mut Raw,Raw,*const c_char),
    attribute:c"cuFuncGetAttribute"(*mut i32,i32,Raw),
}

struct Session<'a> {
    driver: &'a Driver,
    device: i32,
    table: Cuda,
    context: Raw,
    module: Raw,
    function: Raw,
}

fn ok(status: i32) -> Result<(), i32> {
    if status == 0 { Ok(()) } else { Err(status) }
}

fn populated(value: Raw) -> Result<(), i32> {
    if value.is_null() { Err(-1) } else { Ok(()) }
}

pub(in crate::device) fn load(
    driver: &Driver,
    device: i32,
    image: Image,
    job: crate::device::probe::Job,
    permit: impl FnOnce() -> bool,
) -> Result<Receipt, Fault> {
    let table = Library::open(c"/usr/lib/libcuda.so.1")
        .and_then(Cuda::load)
        .map_err(|_| Fault::at(Stage::Load, -1))?;
    let mut session = Session {
        driver,
        device,
        table,
        context: ptr::null_mut(),
        module: ptr::null_mut(),
        function: ptr::null_mut(),
    };
    link::qualify(&mut session, image, |s| execution::run(s, job, permit))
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
        // SAFETY: exact reviewed PTX, immutable static bytes with one final
        // NUL. The module output is aligned, unique and initialized to null.
        ok(unsafe { (self.table.load)(&mut self.module, image.bytes().as_ptr().cast()) })?;
        populated(self.module)
    }

    fn find(&mut self) -> Result<(), i32> {
        populated(self.module)?;
        // SAFETY: stable C string and a live module in the current context.
        // The output cannot escape Session or outlive the borrowed module.
        ok(unsafe { (self.table.find)(&mut self.function, self.module, c"hc_abi_v1".as_ptr()) })?;
        populated(self.function)
    }

    fn binary(&mut self) -> Result<i32, i32> {
        populated(self.function)?;
        let mut binary = 0;
        // SAFETY: unique int output, CU_FUNC_ATTRIBUTE_BINARY_VERSION, live
        // function in this session. No function pointer is dereferenced.
        ok(unsafe { (self.table.attribute)(&mut binary, 6, self.function) })?;
        Ok(binary)
    }

    fn absent(&mut self) -> i32 {
        let mut missing = ptr::null_mut();
        // SAFETY: same lookup contract. The output is separate, never used
        // or invoked, even on an unexpected success.
        unsafe { (self.table.find)(&mut missing, self.module, c"hc_not_exported".as_ptr()) }
    }

    fn unload(&mut self) -> i32 {
        self.function = ptr::null_mut();
        let module = std::mem::replace(&mut self.module, ptr::null_mut());
        // SAFETY: successful load, all borrows ended, no launch in flight.
        // Ownership was removed before this single release attempt.
        unsafe { (self.table.unload)(module) }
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
