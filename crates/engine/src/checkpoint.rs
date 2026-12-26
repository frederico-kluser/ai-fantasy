//! Publish a complete private checkpoint without replacing an old one.
//! Files are staged on the same filesystem in a trusted directory.
use std::{
    fs::{File, OpenOptions, hard_link, remove_file},
    io,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

fn staging(dir: &Path, dest: &Path) -> io::Result<(PathBuf, File)> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    for _ in 0..16 {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".hc-{}-{n}.part", std::process::id()));
        if path.file_name() == dest.file_name() {
            continue;
        }
        let opened = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path);
        match opened {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

pub(crate) fn persist<E: From<io::Error>>(
    dest: &Path,
    save: impl FnOnce(&mut File) -> Result<(), E>,
) -> Result<(), E> {
    let dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let (temp, mut output) = staging(dir, dest)?;
    let ready = save(&mut output).and_then(|()| {
        output.sync_all()?;
        hard_link(&temp, dest)?;
        Ok(())
    });
    drop(output);
    remove_file(temp)?;
    ready?;
    File::open(dir)?.sync_all()?;
    Ok(())
}
