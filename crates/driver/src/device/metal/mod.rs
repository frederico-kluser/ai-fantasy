//! Bounded Metal workloads compiled from the same Rust kernels.

mod memory;
#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "Audited Metal and Darwin Objective-C ABI")]
mod runtime;

/// Failure before publishing any device results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// No supported physical GPU or backend on this host.
    Unavailable,
    /// The system is under memory pressure.
    Pressure,
    /// The device budget is insufficient.
    Budget,
    /// The embedded device library could not be loaded.
    Library,
    /// The kernel or its geometry is unsupported.
    Pipeline,
    /// No buffer was allocated.
    Allocation,
    /// Command creation or execution failed.
    Dispatch,
    /// The device output disagreed with the reference or damaged a guard.
    Verification,
    /// The command exceeded its wall clock limit.
    Timeout,
    /// Invalid extent, shape or domain.
    Input,
}

mod counter;
#[cfg(test)]
mod tests;

#[cfg(target_os = "macos")]
mod supervisor;
#[cfg(target_os = "macos")]
mod worker;
#[cfg(target_os = "macos")]
pub use supervisor::{check, counters};
#[cfg(target_os = "macos")]
pub use worker::serve;

fn request([job, rows, block]: [u32; 3]) -> Result<usize, Error> {
    if !matches!(block, 64 | 128 | 256) || !(1..=counter::LIMIT as u32).contains(&rows) {
        return Err(Error::Input);
    }
    match job {
        1 => Ok(0),
        2 if rows == memory::ROWS => Ok(0),
        3 => Ok(rows as usize * 24),
        _ => Err(Error::Input),
    }
}
