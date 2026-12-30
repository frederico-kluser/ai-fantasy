//! Directory identity on macOS. Query the parent's descriptor directly.
//! No cache path or device identity can be supplied over the worker pipe.

use super::{Metadata, MetadataExt, PathBuf, RawFd, denied, fs, io};
use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;

// Darwin sys/proc_info.h, vnode_fdinfowithpath on 64-bit macOS. Keep the
// unused fields opaque. The vnode contains vinfo_stat followed by fsid data.
#[repr(C)]
struct Descriptor {
    file_info: [u64; 3],
    device: u32,
    mode: u16,
    links: u16,
    inode: u64,
    remaining_vnode: [u64; 17],
    path: [u8; 1024],
}
const SIZE: i32 = size_of::<Descriptor>() as i32;
const _: () = assert!(SIZE == 1200 && std::mem::offset_of!(Descriptor, path) == 176);

// SAFETY: libSystem's Darwin unistd.h and libproc.h declarations on macOS.
unsafe extern "C" {
    fn geteuid() -> u32;
    fn getppid() -> i32;
    fn proc_pidfdinfo(pid: i32, fd: i32, kind: i32, output: *mut Descriptor, len: i32) -> i32;
}

pub(super) fn uid() -> u32 {
    // SAFETY: a scalar query with no arguments or retained storage.
    unsafe { geteuid() }
}

pub(super) fn parent() -> io::Result<u32> {
    // SAFETY: a scalar query for this calling process's direct parent.
    let pid = unsafe { getppid() };
    if pid <= 0 {
        return Err(denied());
    }
    Ok(pid as u32)
}

pub(super) fn directory(pid: u32, fd: RawFd) -> io::Result<(PathBuf, Metadata)> {
    const PROC_PIDFDVNODEPATHINFO: i32 = 2;
    let pid = i32::try_from(pid).map_err(|_| denied())?;
    // SAFETY: only integer fields. Zero is a valid value for every field.
    let mut info: Descriptor = unsafe { std::mem::zeroed() };
    // SAFETY: the fixed flavor returns one vnode_fdinfowithpath. The aligned,
    // exclusive output has exactly SIZE bytes and is not retained by libproc.
    let len = unsafe { proc_pidfdinfo(pid, fd, PROC_PIDFDVNODEPATHINFO, &mut info, SIZE) };
    if len != SIZE {
        return Err(denied());
    }
    let name = CStr::from_bytes_until_nul(&info.path).map_err(|_| denied())?;
    let path = PathBuf::from(OsStr::from_bytes(name.to_bytes()));
    let meta = fs::symlink_metadata(&path)?;
    if meta.dev() != u64::from(info.device) || meta.ino() != info.inode {
        return Err(denied());
    }
    Ok((path, meta))
}
