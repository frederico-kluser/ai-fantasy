//! Process boundary. The supervisor owns admission, monitoring and retreat.
//! Consume untrusted replies at the exact sizes derived from our own job.
use crate::{
    Mode,
    driver::device::{
        image::Image,
        link::Receipt,
        probe::{Batch, Job},
    },
};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

mod view;
pub use view::{Output, Record, Timing};
#[cfg(test)]
mod tests;

/// The first invalid boundary. No partial simulation is returned on failure.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Error {
    /// The module differs from the locally reviewed build.
    Image,
    /// Unsupported layout, batch size or geometry.
    Shape,
    /// The supervisor could not run or retreated.
    Worker,
    /// Truncated, corrupt, unexpected or extra output.
    Reply,
    /// Unreadable or invalid checkpoint.
    Archive,
    /// Earlier history diverged on replay.
    Diverged,
    /// A requested local compilation cache could not be verified.
    Cache,
}

#[derive(Debug, Clone, Copy)]
enum Selection {
    Reference,
    Local,
}

/// A trusted local supervisor binary and an independently checked module.
#[derive(Debug)]
pub struct Gpu {
    worker: PathBuf,
    root: PathBuf,
    image: Image,
    selection: Selection,
    cache: Option<crate::driver::cache::SessionCache>,
}

impl Gpu {
    /// Verify the reviewed module. Pass an explicit path to your trusted `hc-guard` executable.
    /// Neither device discovery nor a GPU allocation occurs here.
    ///
    /// # Errors
    /// Returns [Error::Image] if either the manifest or the PTX differs.
    pub fn open(worker: impl AsRef<Path>, root: impl AsRef<Path>) -> Result<Self, Error> {
        let root = root.as_ref().to_path_buf();
        let image = Image::open(&root).map_err(|_| Error::Image)?;
        Ok(Self {
            worker: worker.as_ref().to_path_buf(),
            root,
            image,
            selection: Selection::Reference,
            cache: None,
        })
    }
    /// Use a local NVIDIA adapter compatible with the reviewed CUDA target
    /// even when the commercial model differs from the reference machine.
    /// All simulation modes use this policy. The worker admits a unique device,
    /// retains all resource limits and reports a non-qualifying profile.
    ///
    /// # Errors
    /// Returns [Error::Image] on any mismatch with the reviewed PTX and recipe.
    pub fn open_local_cuda(
        worker: impl AsRef<Path>,
        root: impl AsRef<Path>,
    ) -> Result<Self, Error> {
        let mut client = Self::open(worker, root)?;
        client.selection = Selection::Local;
        Ok(client)
    }

    /// Opt in to a new private CUDA compilation cache during this client's life.
    /// Supply a trusted scratch directory owned by this account on the working
    /// volume. Do not modify it concurrently. Each call still uses a separate
    /// supervised process and a fresh device context. Default execution is cold.
    /// Cleanup is best effort, including after an interrupted client.
    ///
    /// # Errors
    /// Returns [Error::Cache] if a private directory cannot be established.
    pub fn with_jit_cache(mut self, parent: impl AsRef<Path>) -> Result<Self, Error> {
        self.cache = Some(
            crate::driver::cache::SessionCache::new(parent.as_ref()).map_err(|_| Error::Cache)?,
        );
        Ok(self)
    }

    fn command(&self) -> Result<Command, Error> {
        let mut cmd = Command::new(&self.worker);
        let operation = match self.selection {
            Selection::Reference => "simulate",
            Selection::Local => "simulate-local",
        };
        cmd.arg(operation).arg(&self.root);
        if let Some(cache) = &self.cache {
            let fd = cache.descriptor().map_err(|_| Error::Cache)?;
            cmd.arg("--session-cache").arg(fd.to_string());
        }
        Ok(cmd)
    }

    /// Submit independent packed inputs together. Block widths are 64, 128 or 256.
    /// The trace is written to standard error. No process is reused after retreat.
    ///
    /// # Errors
    /// Rejects unsupported dimensions before allocation, a failed supervisor or
    /// a response that does not match the entire submitted batch.
    pub fn run<const N: usize>(
        &self,
        mode: Mode,
        rows: &[[u32; N]],
        block: u32,
    ) -> Result<Output, Error> {
        if mode == Mode::Advance {
            return Err(Error::Shape);
        }
        self.submit(Request::pack(mode, rows, block)?)
    }
    pub(crate) fn submit_calls(
        &self,
        mode: Mode,
        calls: &[crate::Call],
        block: u32,
    ) -> Result<Output, Error> {
        self.submit(Request::calls(mode, calls, block)?)
    }
    pub(crate) fn continue_checked(
        &self,
        rows: &[(Record<'_>, [u32; 24])],
        block: u32,
    ) -> Result<Output, Error> {
        self.submit(Request::advance(rows, block)?)
    }
    fn submit(&self, packet: Request) -> Result<Output, Error> {
        let mut cmd = self.command()?;
        let name = packet.job.image_for(&packet.data);
        let image = if name.is_empty() {
            self.image
        } else {
            Image::open_for(&self.root, name).map_err(|_| Error::Image)?
        };
        packet.submit(&mut cmd, image)
    }
}

#[cfg(any(test, target_os = "macos"))]
pub(crate) fn history_input(calls: &[crate::Call], block: u32) -> Result<Vec<u8>, Error> {
    Ok(Request::calls(Mode::History, calls, block)?.data)
}

#[cfg(target_os = "macos")]
pub(crate) fn village_input(rows: &[[u32; 24]], block: u32) -> Result<Vec<u8>, Error> {
    Ok(Request::pack(Mode::Village, rows, block)?.data)
}

#[cfg(any(test, target_os = "macos"))]
pub(crate) fn advance_input(
    rows: &[(Record<'_>, [u32; 24])],
    block: u32,
) -> Result<Vec<u8>, Error> {
    Ok(Request::advance(rows, block)?.data)
}

struct Request {
    job: Job,
    mode: Mode,
    data: Vec<u8>,
}

impl Request {
    fn advance(rows: &[(Record<'_>, [u32; 24])], block: u32) -> Result<Self, Error> {
        let mode = Mode::Advance;
        let count = u32::try_from(rows.len()).map_err(|_| Error::Shape)?;
        let batch = Batch::new(mode, count, block).map_err(|_| Error::Shape)?;
        let mut data = Vec::with_capacity(batch.input_bytes());
        for (prior, next) in rows {
            data.extend_from_slice(prior.0);
            for word in next {
                data.extend_from_slice(&word.to_le_bytes())
            }
        }
        Ok(Self {
            mode,
            job: Job::Batch(batch),
            data,
        })
    }
    fn calls(mode: Mode, calls: &[crate::Call], block: u32) -> Result<Self, Error> {
        let n = u32::try_from(calls.len()).map_err(|_| Error::Shape)?;
        let batch = Batch::new(mode, n, block).map_err(|_| Error::Shape)?;
        let mut data = vec![0; batch.input_bytes()];
        let rows = data.chunks_exact_mut(4 * mode.inputs());
        for (call, row) in calls.iter().zip(rows) {
            if call.rule().mode() != mode || call.fields.len() > mode.inputs() {
                return Err(Error::Shape);
            }
            for (slot, word) in row
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(call.fields.iter())
            {
                *slot = word.to_le_bytes()
            }
        }
        Ok(Self {
            mode,
            job: Job::Batch(batch),
            data,
        })
    }
    fn pack<const N: usize>(mode: Mode, rows: &[[u32; N]], block: u32) -> Result<Self, Error> {
        if N != mode.inputs() {
            return Err(Error::Shape);
        }
        let n = u32::try_from(rows.len()).map_err(|_| Error::Shape)?;
        let batch = Batch::new(mode, n, block).map_err(|_| Error::Shape)?;
        let mut data = Vec::with_capacity(batch.input_bytes());
        for &word in rows.as_flattened() {
            data.extend_from_slice(&word.to_le_bytes());
        }
        Ok(Self {
            job: Job::Batch(batch),
            mode,
            data,
        })
    }
    fn send(&self, mut pipe: impl Write) -> Result<(), Error> {
        self.job.send(&mut pipe).map_err(|_| Error::Worker)?;
        pipe.write_all(&self.data).map_err(|_| Error::Worker)
    }
    fn receive(&self, mut pipe: impl Read, image: Image) -> Result<Output, Error> {
        let mut digest = [0; 64];
        pipe.read_exact(&mut digest).map_err(|_| Error::Reply)?;
        if digest != image.digest().as_bytes() {
            return Err(Error::Image);
        }
        let job = Job::receive(&mut pipe).map_err(|_| Error::Reply)?;
        if job != self.job {
            return Err(Error::Reply);
        }
        let proof = Receipt::receive(job, &mut pipe).map_err(|_| Error::Reply)?;
        if !matches!(pipe.read(&mut [0]), Ok(0)) {
            return Err(Error::Reply);
        }
        job.confirm(&proof.bytes, &proof.progress, &self.data)
            .map_err(|_| Error::Reply)?;
        Ok(Output::new(self.mode, proof))
    }
    fn submit(&self, cmd: &mut Command, image: Image) -> Result<Output, Error> {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| Error::Worker)?;
        // The child reads the entire, size-bounded input before emitting anything.
        // Drop both pipes even on a protocol fault before reaping the supervisor.
        let result = (|| {
            let output = child.stdout.take().ok_or(Error::Worker)?;
            self.send(child.stdin.take().ok_or(Error::Worker)?)?;
            self.receive(output, image)
        })();
        if !child.wait().map_err(|_| Error::Worker)?.success() {
            return Err(Error::Worker);
        }
        result
    }
}
