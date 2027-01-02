//! Operations whose input and output contracts are shared across device backends.

use crate::Error;
use crate::driver::device::metal;
use crate::society::{Program, Row};
use std::path::Path;

mod history;
mod ledger;
use ledger::Ledger;
#[cfg(test)]
mod ledger_tests;
mod village;
pub use history::Decision;

/// Compiled backend. Opening a client alone does not attest to GPU availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Reviewed CUDA modules and supervisor on Linux.
    Cuda,
    /// Rust-generated Metal libraries embedded in the macOS worker.
    Metal,
}

/// Client for portable GPU operations. No host simulation or silent retry.
#[derive(Debug)]
pub struct LocalGpu {
    ledger: Ledger,
    #[cfg(target_os = "linux")]
    gpu: crate::Gpu,
    #[cfg(target_os = "macos")]
    worker: std::path::PathBuf,
}

/// Reuse the explicitly selected CUDA client and its supervision policy.
/// In particular, a reference client keeps the RTX model check at submission.
#[cfg(target_os = "linux")]
impl From<crate::Gpu> for LocalGpu {
    fn from(gpu: crate::Gpu) -> Self {
        Self {
            gpu,
            ledger: Ledger::default(),
        }
    }
}

impl LocalGpu {
    /// Select the native backend for this platform. Pass a trusted local
    /// hc-guard binary and the reviewed PTX root. Metal ignores the PTX path.
    ///
    /// # Errors
    /// Reports unavailable platforms and invalid CUDA artifacts.
    pub fn open(worker: impl AsRef<Path>, cuda_root: impl AsRef<Path>) -> Result<Self, Error> {
        #[cfg(target_os = "macos")]
        {
            let _ = cuda_root;
            Ok(Self {
                ledger: Ledger::default(),
                worker: worker.as_ref().to_owned(),
            })
        }
        #[cfg(target_os = "linux")]
        {
            Ok(Self {
                ledger: Ledger::default(),
                gpu: crate::Gpu::open_local_cuda(worker, cuda_root)?,
            })
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = (worker, cuda_root);
            Err(Error::Worker)
        }
    }

    /// Selected transport. The worker admits the device at submission.
    #[must_use]
    pub fn backend(&self) -> Backend {
        if cfg!(target_os = "macos") {
            Backend::Metal
        } else {
            Backend::Cuda
        }
    }

    /// Submit 1 to 1,025 independent HCS1 frames of at most 1,517 words each.
    /// A complete batch may contain both successes and typed device refusals.
    ///
    /// # Errors
    /// Fails on invalid extents, failed supervision or corrupt frames.
    /// Programs without a device implementation on this backend return
    /// [Error::Worker]. Currently only the Metal worker implements HCS1.
    pub fn society(
        &self,
        program: Program,
        input: &[Vec<u32>],
        block: u32,
    ) -> Result<Vec<Row>, Error> {
        let replies = self.submit_society(program, input, block)?;
        self.ledger.society(program, input, &replies)?;
        Ok(replies)
    }

    fn submit_society(
        &self,
        program: Program,
        input: &[Vec<u32>],
        block: u32,
    ) -> Result<Vec<Row>, Error> {
        geometry(input.len(), block)?;
        if input.iter().any(|row| row.len() > 1517) {
            return Err(Error::Shape);
        }
        #[cfg(target_os = "macos")]
        {
            metal::society(&self.worker, program as u32, input, block).map_err(metal_error)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = program;
            Err(Error::Worker)
        }
    }

    /// Generate independent Philox4x32 blocks. Each row contains two key words,
    /// low first, followed by four counter words in device order.
    ///
    /// # Errors
    /// Accepts 1 to 1,025 rows with a physical block width of 64, 128 or 256.
    /// A failed worker, missing GPU or incomplete batch returns no partial data.
    pub fn counters(&self, input: &[[u32; 6]], block: u32) -> Result<Vec<[u32; 4]>, Error> {
        geometry(input.len(), block)?;
        #[cfg(target_os = "macos")]
        {
            metal::counters(&self.worker, input, block).map_err(metal_error)
        }
        #[cfg(target_os = "linux")]
        {
            let calls = input
                .iter()
                .map(|row| crate::Call::new(crate::Rule::Counter, row))
                .collect::<Result<Vec<_>, _>>()?;
            let output = self.gpu.evaluate(&calls, block)?;
            (0..input.len()).map(|i| decode(&output, i)).collect()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Err(Error::Worker)
    }
}

#[cfg(target_os = "linux")]
fn decode(output: &crate::Output, index: usize) -> Result<[u32; 4], Error> {
    let result = output.outcome(index).ok_or(Error::Reply)?;
    if result.rule != crate::Rule::Counter || result.refusal.is_some() {
        return Err(Error::Reply);
    }
    result
        .values()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| Error::Reply)
}

fn geometry(rows: usize, block: u32) -> Result<(), Error> {
    if !(1..=1025).contains(&rows) || !matches!(block, 64 | 128 | 256) {
        return Err(Error::Shape);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn metal_error(error: metal::Error) -> Error {
    match error {
        metal::Error::Verification => Error::Reply,
        metal::Error::Input => Error::Shape,
        _ => Error::Worker,
    }
}
