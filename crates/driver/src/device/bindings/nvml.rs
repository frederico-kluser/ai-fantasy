//! One persistent NVML session owned by the sensor thread. The CUDA
//! worker cannot replace or call this meter. All output storage is local.

use super::{Error, Library, LocalId};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr;

type Device = *mut c_void;
const VERSION: u32 = (2 << 24) | size_of::<Memory>() as u32;

#[repr(C)]
#[derive(Default)]
struct Memory {
    version: u32,
    padding: u32,
    total: u64,
    reserved: u64,
    free: u64,
    used: u64,
}

impl Memory {
    fn charge(self) -> Result<(u64, u64), Error> {
        let charged = self.total.checked_sub(self.free).ok_or(Error::Inventory)?;
        if self.version != VERSION
            || self.total == 0
            || self.reserved > charged
            || self.used > charged
        {
            return Err(Error::Inventory);
        }
        // Includes all unavailable bytes, even if the driver accounts its
        // reserved pages separately or includes them in "used".
        Ok((self.free, charged))
    }
}

fn check(code: i32) -> Result<(), Error> {
    match code {
        0 => Ok(()),
        4 => Err(Error::Permission),
        6 | 15 => Err(Error::NoDevice),
        1 | 9 | 12 | 13 => Err(Error::Unavailable),
        _ => Err(Error::Inventory),
    }
}

fn find<H>(
    id: LocalId,
    count: u32,
    read: impl Fn(u32) -> Result<(LocalId, H), Error>,
) -> Result<H, Error> {
    if count == 0 {
        return Err(Error::NoDevice);
    }
    if count > 128 {
        return Err(Error::Inventory);
    }
    let mut found = None;
    for index in 0..count {
        let (actual, handle) = read(index)?;
        if actual == id && found.replace(handle).is_some() {
            return Err(Error::Duplicate);
        }
    }
    found.ok_or(Error::UnknownSelector)
}

table! {
    Nvml,
    init:c"nvmlInit_v2"(),
    shutdown:c"nvmlShutdown"(),
    count:c"nvmlDeviceGetCount_v2"(*mut u32),
    device:c"nvmlDeviceGetHandleByIndex_v2"(u32,*mut Device),
    uuid:c"nvmlDeviceGetUUID"(Device,*mut c_char,u32),
    memory:c"nvmlDeviceGetMemoryInfo_v2"(Device,*mut Memory),
}

pub(crate) struct Meter {
    table: Nvml,
    active: bool,
}

impl Meter {
    pub(crate) fn open() -> Result<Self, Error> {
        let table = Nvml::load(Library::open(c"/usr/lib/libnvidia-ml.so.1")?)?;
        // SAFETY: the full table is live. Successful initialization owns one
        // reference, released by Drop on the same thread.
        check(unsafe { (table.init)() })?;
        Ok(Self {
            table,
            active: true,
        })
    }

    fn device(&self, index: u32) -> Result<(LocalId, Device), Error> {
        let mut device = ptr::null_mut();
        // SAFETY: exclusive aligned pointer output, index below count. The
        // opaque handle is only passed back to this initialized NVML session.
        check(unsafe { (self.table.device)(index, &mut device) })?;
        if device.is_null() {
            return Err(Error::Inventory);
        }
        let mut bytes = [0u8; 128];
        // SAFETY: initialized writable byte array, exact size, checked NUL.
        check(unsafe { (self.table.uuid)(device, bytes.as_mut_ptr().cast(), bytes.len() as u32) })?;
        let text = CStr::from_bytes_until_nul(&bytes).map_err(|_| Error::Inventory)?;
        let id = LocalId::parse(text.to_str().map_err(|_| Error::Inventory)?)?;
        Ok((id, device))
    }

    pub(crate) fn read(&self, id: LocalId) -> Result<(u64, u64), Error> {
        let mut count = 0;
        // SAFETY: one initialized and exclusively borrowed unsigned int.
        check(unsafe { (self.table.count)(&mut count) })?;
        let device = find(id, count, |index| self.device(index))?;
        let mut value = Memory {
            version: VERSION,
            ..Memory::default()
        };
        // SAFETY: verified opaque handle and exclusive aligned 40-byte v2
        // structure, including version and initialized padding. Synchronous.
        check(unsafe { (self.table.memory)(device, &mut value) })?;
        value.charge()
    }

    pub(crate) fn close(mut self) -> Result<(), Error> {
        self.release()
    }

    fn release(&mut self) -> Result<(), Error> {
        if !self.active {
            return Ok(());
        }
        self.active = false;
        // SAFETY: paired with the successful init, after all queries return
        // and before the table releases its loader handle.
        check(unsafe { (self.table.shutdown)() })
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

#[cfg(test)]
#[path = "../tests/meter.rs"]
mod tests;
