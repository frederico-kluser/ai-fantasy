//! Linux x86-64, CUDA Driver API and NVML. See the isolated loading submodule for context use.
//! All output pointers refer to exclusive, initialized, aligned local objects.
//! These device queries complete synchronously and never retain host pointers.

use super::{Adapter, Api, Error, Limits, LocalId, MODEL, Stats, status};
use hermeneutic_schema::ComputeCapability;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{self, NonNull};

#[link(name = "dl")]
// SAFETY: glibc's three loader functions on the qualified Linux ABI.
unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

struct Library(NonNull<c_void>);

impl Library {
    fn open(name: &CStr) -> Result<Self, Error> {
        // SAFETY: name is NUL-terminated, alive during the call and fixed by
        // this module. RTLD_NOW is 2. No callers may supply a search path.
        let raw = unsafe { dlopen(name.as_ptr(), 2) };
        NonNull::new(raw).map(Self).ok_or(Error::Unavailable)
    }

    fn symbol(&self, name: &CStr) -> Result<*mut c_void, Error> {
        // SAFETY: a borrowed live loader handle and a NUL-terminated symbol.
        // Only the table below can use the address, for the same handle.
        let address = unsafe { dlsym(self.0.as_ptr(), name.as_ptr()) };
        if address.is_null() {
            return Err(Error::MissingSymbol);
        }
        Ok(address)
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: unique owner of one successful dlopen. No function pointer
        // escapes its table and no query remains in flight at release.
        unsafe {
            dlclose(self.0.as_ptr());
        }
    }
}

#[repr(C)]
struct Uuid {
    bytes: [u8; 16],
}

// Keep each exported name and its exact signature on one line. No generic
// library or runtime signature is accepted from the rest of the crate.
macro_rules! table {
    ($kind:ident, $($field:ident : $symbol:literal ($($arg:ty),*)),* $(,)?) => {
        pub(super) struct $kind {
            $($field: unsafe extern "C" fn($($arg),*)->c_int,)*
            _library: Library,
        }

        impl $kind{
            fn load(library:Library)->Result<Self,Error>{
                Ok(Self{
                    $($field:{
                        let address=library.symbol($symbol)?;
                        // SAFETY: dlsym returned a non-null code address from
                        // the matching system library with this exact Linux C ABI.
                        // The table owns the library until after its last call.
                        unsafe{std::mem::transmute::<*mut c_void,unsafe extern "C" fn($($arg),*)->c_int>(address)}
                    },)*
                    _library:library,
                })
            }
        }
    };
}

table! {
    Driver,
    init: c"cuInit"(u32),
    version: c"cuDriverGetVersion"(*mut i32),
    count: c"cuDeviceGetCount"(*mut i32),
    device: c"cuDeviceGet"(*mut i32,i32),
    name: c"cuDeviceGetName"(*mut c_char,i32,i32),
    uuid: c"cuDeviceGetUuid_v2"(*mut Uuid,i32),
    attribute: c"cuDeviceGetAttribute"(*mut i32,i32,i32),
    bytes: c"cuDeviceTotalMem_v2"(*mut usize,i32),
    current: c"cuCtxGetCurrent"(*mut *mut c_void),
    primary: c"cuDevicePrimaryCtxGetState"(i32,*mut u32,*mut i32),
}

impl Driver {
    pub(super) fn open() -> Result<Self, Error> {
        let api = Self::load(Library::open(c"/usr/lib/libcuda.so.1")?)?;
        // SAFETY: the entire table is live. cuInit requires zero flags.
        status(unsafe { (api.init)(0) })?;
        Ok(api)
    }

    fn attribute(&self, device: i32, key: i32) -> Result<u32, Error> {
        let mut value = 0;
        // SAFETY: initialized int and a documented CUdevice_attribute tag.
        status(unsafe { (self.attribute)(&mut value, key, device) })?;
        value.try_into().map_err(|_| Error::Inventory)
    }

    fn limits(&self, device: i32) -> Result<Limits, Error> {
        let get = |key| self.attribute(device, key);
        Ok(Limits {
            threads: get(1)?,
            block: [get(2)?, get(3)?, get(4)?],
            grid: [get(5)?, get(6)?, get(7)?],
            shared: get(8)?,
            warp: get(10)?,
            processors: get(16)?,
        })
    }
}

impl Api for Driver {
    fn version(&self) -> Result<u32, Error> {
        let mut version = 0;
        // SAFETY: one writable C int. No alias and no outstanding use.
        status(unsafe { (self.version)(&mut version) })?;
        if version <= 0 {
            return Err(Error::Unavailable);
        }
        Ok(version as u32)
    }

    fn count(&self) -> Result<usize, Error> {
        let mut n = 0;
        // SAFETY: one writable C int. Check the sign before allocation.
        status(unsafe { (self.count)(&mut n) })?;
        n.try_into().map_err(|_| Error::Inventory)
    }

    fn adapter(&self, n: usize) -> Result<Adapter, Error> {
        let ordinal = i32::try_from(n).map_err(|_| Error::Inventory)?;
        let mut device = 0;
        // SAFETY: output CUdevice is an int. The caller enumerates 0..count.
        status(unsafe { (self.device)(&mut device, ordinal) })?;
        let mut name = [0_u8; 128];
        // SAFETY: exact initialized array length in bytes. c_char has size
        // and alignment 1. The NUL search below is bounded by that array.
        status(unsafe { (self.name)(name.as_mut_ptr().cast(), name.len() as i32, device) })?;
        let text = CStr::from_bytes_until_nul(&name).map_err(|_| Error::Inventory)?;
        let mut uuid = Uuid { bytes: [0; 16] };
        // SAFETY: CUuuid is a C struct containing exactly 16 chars.
        status(unsafe { (self.uuid)(&mut uuid, device) })?;
        Ok(Adapter::Nvidia {
            id: LocalId::new(uuid.bytes)?,
            device,
            eligible: text.to_bytes() == MODEL.as_bytes(),
        })
    }

    fn compute(&self, device: i32) -> Result<ComputeCapability, Error> {
        let component =
            |key| u16::try_from(self.attribute(device, key)?).map_err(|_| Error::Inventory);
        Ok(ComputeCapability {
            major: component(75)?,
            minor: component(76)?,
        })
    }

    fn stats(&self, device: i32) -> Result<Stats, Error> {
        let compute = self.compute(device)?;
        let mut bytes = 0;
        // SAFETY: the _v2 entry writes exactly one size_t (usize on Linux).
        status(unsafe { (self.bytes)(&mut bytes, device) })?;
        Ok(Stats {
            compute,
            bytes: bytes as u64,
            limits: self.limits(device)?,
        })
    }

    fn idle(&self, device: i32) -> Result<(), Error> {
        let mut current = ptr::null_mut();
        let mut flags = 0;
        let mut active = 0;
        // SAFETY: one pointer-sized output. Never dereference the CUcontext.
        status(unsafe { (self.current)(&mut current) })?;
        // SAFETY: separate unsigned-int and int outputs, no retain or activation.
        status(unsafe { (self.primary)(device, &mut flags, &mut active) })?;
        if !current.is_null() || active != 0 {
            return Err(Error::Context);
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn unavailable_library() -> Result<Driver, Error> {
    Driver::load(Library::open(c"/dev/null/no-driver.so")?)
}

#[cfg(test)]
impl Library {
    // The mock callbacks own a real loader handle with no CUDA symbols.
    fn system() -> Result<Self, Error> {
        #[cfg(target_os = "macos")]
        let library = c"/usr/lib/libSystem.B.dylib";
        #[cfg(not(target_os = "macos"))]
        let library = c"libc.so.6";
        Self::open(library)
    }
}

#[cfg(test)]
pub(super) fn incomplete_library() -> Result<Driver, Error> {
    Driver::load(Library::system()?)
}

#[cfg(test)]
#[path = "tests/bindings.rs"]
mod tests;

mod nvml;
pub(crate) use nvml::Meter;

mod context;
pub(super) use context::load;
