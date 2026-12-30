//! Private, opt-in CUDA compilation cache. A trusted local client owns the
//! directory for the lifetime of one engine. No path is accepted over IPC.

use crate::capacity::MIB;
use std::{
    ffi::OsStr,
    fs::{self, File, Metadata},
    io::{self, ErrorKind},
    os::{
        fd::{AsRawFd, RawFd},
        unix::fs::{DirBuilderExt, MetadataExt},
    },
    path::{Path, PathBuf},
    process::{self, Command},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "Darwin descriptor and process identity queries")]
mod darwin;

const LIMIT: u64 = 64 * MIB;
/// Cache plus headroom for a transient second copy during compilation.
pub const RESERVE: u64 = 2 * LIMIT;
static NEXT: AtomicU64 = AtomicU64::new(0);

fn denied() -> io::Error {
    ErrorKind::PermissionDenied.into()
}

fn local(path: &Path) -> io::Result<Metadata> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() || meta.mode() & 0o022 != 0 {
        return Err(denied());
    }
    #[cfg(target_os = "macos")]
    let uid = darwin::uid();
    #[cfg(not(target_os = "macos"))]
    let uid = fs::metadata("/proc/self")?.uid();
    if meta.uid() != uid || meta.dev() != fs::metadata(".")?.dev() {
        return Err(denied());
    }
    Ok(meta)
}

fn confirm(path: &Path, opened: Metadata) -> io::Result<()> {
    let found = local(path)?;
    if found.ino() != opened.ino()
        || found.dev() != opened.dev()
        || found.mode() & 0o777 != 0o700
        || path.canonicalize()? != path
    {
        return Err(denied());
    }
    Ok(())
}

/// Owns a new directory under a trusted, local scratch parent. Cleanup is
/// best effort. A replaced path is left alone even if that leaks cache files.
#[derive(Debug)]
pub struct SessionCache {
    path: PathBuf,
    dir: File,
}

impl SessionCache {
    /// Create an empty directory. Never adopt an existing directory.
    ///
    /// # Errors
    /// Rejects an unowned, shared-writable or off-volume parent, or any
    /// failure to create and verify a private directory.
    pub fn new(parent: &Path) -> io::Result<Self> {
        let root = parent.canonicalize()?;
        local(&root)?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = root.join(format!(".hc-jit-{}-{id}", process::id()));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        let dir = File::open(&path)?;
        confirm(&path, dir.metadata()?)?;
        Ok(Self { path, dir })
    }

    /// Number in the client process. Keep this object alive through worker exit.
    ///
    /// # Errors
    /// Rejects changes of directory identity, location or access mode.
    pub fn descriptor(&self) -> io::Result<RawFd> {
        confirm(&self.path, self.dir.metadata()?)?;
        Ok(self.dir.as_raw_fd())
    }
}

impl Drop for SessionCache {
    fn drop(&mut self) {
        if self.descriptor().is_ok() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

#[cfg(any(test, not(target_os = "macos")))]
fn parent(status: &str) -> Option<u32> {
    status
        .lines()
        .find_map(|s| s.strip_prefix("PPid:"))?
        .trim()
        .parse()
        .ok()
        .filter(|&pid| pid > 0)
}

fn attach(pid: u32, fd: RawFd) -> io::Result<WorkerCache> {
    #[cfg(target_os = "macos")]
    let (path, opened) = darwin::directory(pid, fd)?;
    #[cfg(not(target_os = "macos"))]
    let (path, handle) = {
        let handle = PathBuf::from(format!("/proc/{pid}/fd/{fd}"));
        (fs::read_link(&handle)?, handle)
    };
    let name = path
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(denied)?;
    let id = name
        .strip_prefix(&format!(".hc-jit-{pid}-"))
        .ok_or_else(denied)?;
    if !path.is_absolute() || id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(denied());
    }
    local(path.parent().ok_or_else(denied)?)?;
    #[cfg(not(target_os = "macos"))]
    let opened = handle.metadata()?;
    confirm(&path, opened)?;
    Ok(WorkerCache(path))
}

/// A supervisor's loan of its direct parent's private compilation directory.
pub struct WorkerCache(PathBuf);

impl WorkerCache {
    /// Verify the directory handle against the process that started us.
    ///
    /// # Errors
    /// Rejects malformed requests, missing parents and unverifiable paths.
    pub fn receive(arg: &OsStr) -> io::Result<Self> {
        let raw = arg.to_str().ok_or_else(denied)?;
        if !raw.bytes().all(|b| b.is_ascii_digit()) {
            return Err(denied());
        }
        let fd = raw.parse::<RawFd>().map_err(|_| denied())?;
        #[cfg(target_os = "macos")]
        let pid = darwin::parent()?;
        #[cfg(not(target_os = "macos"))]
        let pid = parent(&fs::read_to_string("/proc/self/status")?).ok_or_else(denied)?;
        attach(pid, fd)
    }
}

/// Explicitly isolate worker cache settings from the ambient environment.
/// The default and every qualification command run cold.
pub fn configure(child: &mut Command, cache: Option<&WorkerCache>) {
    child
        .env_remove("CUDA_CACHE_PATH")
        .env_remove("CUDA_CACHE_MAXSIZE");
    if let Some(dir) = cache {
        child
            .env("CUDA_CACHE_DISABLE", "0")
            .env("CUDA_CACHE_MAXSIZE", LIMIT.to_string())
            .env("CUDA_CACHE_PATH", &dir.0);
    } else {
        child.env("CUDA_CACHE_DISABLE", "1");
    }
}

#[cfg(test)]
mod tests;
