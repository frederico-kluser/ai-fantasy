//! Versioned little-endian journal. Its outer checksum catches damaged
//! storage before a GPU is opened. It does not authenticate the writer.
//! Simulation markers and transitions are always supplied by the device.
use super::{
    session::Log,
    wire::{Reader, packet},
    *,
};
use std::io::{ErrorKind, Read, Write};

const MAGIC: &[u8; 8] = b"HCS1LE\r\n";
const VERSION: u32 = 1;
const OVERHEAD: usize = 6;

fn checksum(data: &[u8]) -> u64 {
    let mut sum = 0xcbf29ce484222325u64;
    for &byte in data {
        sum = (sum ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    sum
}

pub(super) fn store(mut to: impl Write, tag: &[u8; 8], limit: usize, body: Vec<u32>) -> Check<()> {
    let words = bound(body.len(), limit - OVERHEAD)?;
    let mut bytes = Vec::with_capacity((OVERHEAD + body.len()) * 4);
    bytes.extend(tag);
    bytes.extend(VERSION.to_le_bytes());
    bytes.extend(words.to_le_bytes());
    for word in body {
        bytes.extend(word.to_le_bytes())
    }
    let stamp = checksum(&bytes[16..]);
    bytes.extend(stamp.to_le_bytes());
    to.write_all(&bytes)
        .and_then(|()| to.flush())
        .map_err(|_| Failure::Io)
}
impl Session {
    /// Write one complete private session in native HCS1 format.
    /// Use an unpublished file, synchronize it and publish atomically.
    /// The checksum covers storage damage. Reopening also replays every
    /// command and compares the resulting records on the preferred GPU.
    ///
    /// # Errors
    /// Returns an error on a short write, a failed flush or an oversized file.
    pub fn save(&self, to: impl Write) -> Check<()> {
        store(to, MAGIC, MAX_WORDS, self.body())
    }
    fn body(&self) -> Vec<u32> {
        let mut data = Vec::with_capacity(self.log.words() + self.state.words().len() + 3);
        packet(&mut data, &self.log.recipe);
        data.extend_from_slice(&self.log.opening);
        data.push(self.len() as u32);
        for line in self.steps() {
            packet(&mut data, &line.input);
            packet(&mut data, &line.body)
        }
        packet(&mut data, self.state.words());
        data
    }
}

/// Reference data only. There is no conversion to a confirmed session.
pub(super) struct Saved {
    pub log: Log,
    pub final_state: Words,
}

fn exact(from: &mut impl Read, buf: &mut [u8]) -> Check<()> {
    from.read_exact(buf).map_err(|e| match e.kind() {
        ErrorKind::UnexpectedEof => Failure::Format,
        _ => Failure::Io,
    })
}
fn number(from: &mut impl Read) -> Check<u32> {
    let mut buf = [0; 4];
    exact(from, &mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

pub(super) fn data(mut from: impl Read, tag: &[u8; 8], limit: usize) -> Check<Vec<u32>> {
    let mut magic = [0; 8];
    exact(&mut from, &mut magic)?;
    if magic != *tag || number(&mut from)? != VERSION {
        return Err(Failure::Format);
    }
    let n = number(&mut from)? as usize;
    bound(n, limit - OVERHEAD)?;
    let mut bytes = vec![0; n * 4];
    exact(&mut from, &mut bytes)?;
    let mut end = [0; 8];
    exact(&mut from, &mut end)?;
    if checksum(&bytes) != u64::from_le_bytes(end) {
        return Err(Failure::Format);
    }
    if from.read(&mut [0]).map_err(|_| Failure::Io)? != 0 {
        return Err(Failure::Format);
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect())
}
fn command(r: &mut Reader<'_>) -> Check<Words> {
    let data = r.block()?;
    let Some(&tag) = data.first() else {
        return Err(Failure::Format);
    };
    if [1, 3, 2, 2, 5, 12].get(tag as usize) != Some(&data.len()) {
        return Err(Failure::Format);
    }
    Ok(data.into())
}

pub(super) fn read(from: impl Read) -> Check<Saved> {
    let inputs = data(from, MAGIC, MAX_WORDS)?;
    let mut r = Reader(&inputs);
    let setup = r.block()?;
    bound(setup.len(), Mode::Cast.inputs() - 2)?;
    let mut log = Log::open(setup.into(), &mut r)?;
    let count = r.count()?;
    bound(count, MAX_STEPS)?;
    let mut lines = Vec::with_capacity(count);
    for _ in 0..count {
        let input = command(&mut r)?;
        let body = r.block()?;
        bound(body.len(), Mode::Play.values())?;
        lines.push(Step::read(input, body)?)
    }
    log.steps = lines.into();
    let expected = r.block()?;
    r.close()?;
    State::read(expected)?;
    Ok(Saved {
        log,
        final_state: expected.into(),
    })
}

#[cfg(unix)]
impl Session {
    /// Synchronize a private checkpoint in a trusted local directory,
    /// then publish under a new name. Existing revisions stay immutable.
    /// The filesystem must support hard links and directory synchronization.
    ///
    /// # Errors
    /// An existing target, storage or synchronization failure returns
    /// [Failure::Io]. If the final directory sync fails the new name may
    /// already be visible. The previous revision is never overwritten.
    pub fn publish(&self, path: impl AsRef<std::path::Path>) -> Check<()> {
        persist(path.as_ref(), |output| self.save(output))
    }
}

#[cfg(unix)]
pub(super) fn persist(
    dest: &std::path::Path,
    save: impl FnOnce(&mut std::fs::File) -> Check<()>,
) -> Check<()> {
    use std::{
        fs::{File, OpenOptions, hard_link, remove_file},
        os::unix::fs::OpenOptionsExt,
        path::Path,
    };
    let dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = dir.join(format!(".hc-scene-{}.part", std::process::id()));
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)
        .map_err(|_| Failure::Io)?;
    let ready = save(&mut output)
        .and_then(|()| output.sync_all().map_err(|_| Failure::Io))
        .and_then(|()| hard_link(&temp, dest).map_err(|_| Failure::Io));
    drop(output);
    remove_file(temp).map_err(|_| Failure::Io)?;
    ready?;
    File::open(dir)
        .and_then(|file| file.sync_all())
        .map_err(|_| Failure::Io)
}
