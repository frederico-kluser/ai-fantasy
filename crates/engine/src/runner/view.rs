//! Borrowed, checked views of a single contiguous transfer.
use super::{Mode, Receipt};

/// Per-launch peaks and totals from one supervised batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    /// Maximum nanoseconds elapsed between the two recorded device events.
    pub gpu_ns: u64,
    /// Maximum host microseconds between event submission and confirmed completion.
    pub wall_us: u64,
    /// Completed kernel launches, including control invocations.
    pub launches: u32,
    /// Total time in recorded GPU intervals, excluding loading and I/O.
    pub total_gpu_ns: u64,
    /// Total host time during those launch intervals, excluding queue reads.
    pub total_wall_us: u64,
    /// Exact device buffer size. Does not include the CUDA context.
    pub buffer_bytes: usize,
    /// Free VRAM reported immediately before the allocation.
    pub free_before: u64,
}

/// A confirmed device response. Reading never advances the simulation.
#[derive(Debug)]
pub struct Output {
    pub(crate) mode: Mode,
    bytes: Vec<u8>,
    /// Execution measurements, excluded from deterministic world data.
    pub timing: Timing,
}

impl Output {
    pub(super) fn new(mode: Mode, proof: Receipt) -> Self {
        let p = proof.progress;
        let (launches, total_gpu_ns, total_wall_us) = match p.program.launches {
            0 => (1, p.gpu_ns, p.wall_us),
            n => (n, p.program.gpu_ns, p.program.wall_us),
        };
        let timing = Timing {
            launches,
            total_gpu_ns,
            total_wall_us,
            gpu_ns: p.gpu_ns,
            wall_us: p.wall_us,
            buffer_bytes: proof.bytes.len(),
            free_before: p.free,
        };
        Self {
            mode,
            bytes: proof.bytes,
            timing,
        }
    }
    #[cfg(any(test, target_os = "linux"))]
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
    /// Number of independent simulations.
    #[must_use]
    pub fn count(&self) -> usize {
        self.bytes.len() / (self.mode.stride() * 4)
    }
    /// Borrow results without copying the full batch.
    #[must_use]
    pub fn record(&self, index: usize) -> Option<Record<'_>> {
        if index >= self.count() {
            return None;
        }
        let step = self.mode.stride() * 4;
        Some(Record(&self.bytes[index * step..(index + 1) * step]))
    }
}

/// One row. No device address is exposed to the caller.
#[derive(Clone, Copy, Debug)]
pub struct Record<'a>(pub(crate) &'a [u8]);

impl Record<'_> {
    /// Read a word at an absolute row offset, including the transport header.
    #[must_use]
    pub fn get(self, i: usize) -> Option<u32> {
        let start = i.checked_mul(4)?;
        let bytes = self.0.get(start..)?.first_chunk::<4>()?;
        Some(u32::from_le_bytes(*bytes))
    }
    pub(crate) fn word(self, i: usize) -> u32 {
        self.get(i).expect("internal offset in validated layout")
    }
}
