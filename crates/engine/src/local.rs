//! Operations whose input and output contracts are shared across device backends.

use crate::Error;
use std::path::Path;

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
    #[cfg(target_os = "linux")]
    gpu: crate::Gpu,
    #[cfg(target_os = "macos")]
    worker: std::path::PathBuf,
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
                worker: worker.as_ref().to_owned(),
            })
        }
        #[cfg(target_os = "linux")]
        {
            Ok(Self {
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

    /// Generate independent Philox4x32 blocks. Each row contains two key words,
    /// low first, followed by four counter words in device order.
    ///
    /// # Errors
    /// Accepts 1 to 1,025 rows with a physical block width of 64, 128 or 256.
    /// A failed worker, missing GPU or incomplete batch returns no partial data.
    pub fn counters(&self, input: &[[u32; 6]], block: u32) -> Result<Vec<[u32; 4]>, Error> {
        if !(1..=1025).contains(&input.len()) || !matches!(block, 64 | 128 | 256) {
            return Err(Error::Shape);
        }
        #[cfg(target_os = "macos")]
        {
            use crate::driver::device::metal;
            metal::counters(&self.worker, input, block).map_err(|error| match error {
                metal::Error::Verification => Error::Reply,
                metal::Error::Input => Error::Shape,
                _ => Error::Worker,
            })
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
