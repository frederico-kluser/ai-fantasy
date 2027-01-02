//! Only the coordinator manages these files in its private working directory.
//! No caller-supplied paths. Durable publication precedes the game reply.
use hermeneutic_core::world::LIMIT;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    let m = fs::symlink_metadata(path)?;
    if !m.is_file() || m.nlink() != 1 || m.len() > LIMIT as u64 {
        return Err(ErrorKind::InvalidData.into());
    }
    let file = File::open(path)?;
    let opened = file.metadata()?;
    if (opened.dev(), opened.ino()) != (m.dev(), m.ino()) {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut bytes = Vec::new();
    file.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() != m.len() as usize || bytes.is_empty() {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

fn stage(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)?;
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    if result.is_err() {
        fs::remove_file(path)?
    }
    result
}

pub struct Store {
    dir: PathBuf,
    lock: File,
    initial: Option<Vec<u8>>,
    live: Option<Vec<u8>>,
}

impl Store {
    pub fn open(dir: &Path, source: Option<&str>) -> io::Result<Self> {
        let lock = File::open(dir)?;
        lock.try_lock().map_err(io::Error::from)?;
        let initial = source.map(|name| read(&dir.join(name))).transpose()?;
        let live = match source {
            Some("live.hcu") => initial.clone(),
            _ if dir.join("live.hcu").try_exists()? => return Err(ErrorKind::AlreadyExists.into()),
            _ => None,
        };
        Ok(Self {
            lock,
            dir: dir.to_owned(),
            initial,
            live,
        })
    }

    pub fn input(&self) -> Option<&[u8]> {
        self.initial.as_deref()
    }

    fn publish(&self, name: &str, data: &[u8], replace: bool) -> io::Result<()> {
        let dest = self.dir.join(name);
        let tmp = self.dir.join(format!(".hc-{}.part", std::process::id()));
        stage(&tmp, data)?;
        if replace {
            if let Err(e) = fs::rename(&tmp, &dest) {
                fs::remove_file(&tmp)?;
                return Err(e);
            }
        } else {
            let result = fs::hard_link(&tmp, &dest);
            fs::remove_file(tmp)?;
            result?;
        }
        self.lock.sync_all()
    }

    pub fn commit(&mut self, bytes: &[u8]) -> io::Result<()> {
        if let Some(old) = &self.live {
            if read(&self.dir.join("live.hcu"))? != *old {
                return Err(ErrorKind::InvalidData.into());
            }
            if bytes == old {
                return Ok(());
            }
        }
        self.publish("live.hcu", bytes, self.live.is_some())?;
        self.initial = None;
        self.live = Some(bytes.to_owned());
        Ok(())
    }

    pub fn snapshot(&self, id: u8) -> io::Result<()> {
        let state = self.live.as_ref().ok_or(ErrorKind::InvalidData)?;
        self.publish(&format!("save-{id}.hcu"), state, false)
    }
}
