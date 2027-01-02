//! Bounded Metal workloads compiled from the same Rust kernels.

use hermeneutic_schema::rule::Rule;

#[cfg(any(target_os = "macos", test))]
mod memory;
#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "Audited Metal and Darwin Objective-C ABI")]
mod runtime;

/// Failure before publishing any device results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// No supported physical GPU or backend on this host.
    Unavailable,
    /// The parent denied the next publication at a verified boundary.
    Stopped,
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

#[cfg(any(target_os = "macos", test))]
mod counter;
#[cfg(any(target_os = "macos", test))]
mod pages;
#[cfg(any(target_os = "macos", test))]
mod play;
#[cfg(test)]
mod play_tests;
#[cfg(any(target_os = "macos", test))]
mod rules;
#[cfg(test)]
mod tests;
#[cfg(any(target_os = "macos", test))]
mod village;

#[cfg(target_os = "macos")]
mod supervisor;
#[cfg(target_os = "macos")]
mod worker;
#[cfg(target_os = "macos")]
pub use play::serve_game;
#[cfg(target_os = "macos")]
pub use supervisor::{check, counters, history, measure, measure_arenas, society, villages};
#[cfg(target_os = "macos")]
pub use worker::serve;

/// Whether this rule is included in the reviewed Metal History libraries.
/// This reports protocol support, independently of local device availability.
#[must_use]
pub fn supports(rule: Rule) -> bool {
    matches!(
        rule,
        Rule::Draw
            | Rule::Counter
            | Rule::Branch
            | Rule::Reconstruct
            | Rule::Join
            | Rule::Reflection
            | Rule::Timeline
            | Rule::Geography
            | Rule::Resident
            | Rule::Planning
            | Rule::Production
            | Rule::Encounter
            | Rule::Trade
    )
}

#[cfg(any(target_os = "macos", test))]
fn request(cmd @ [job, rows, block]: [u32; 3]) -> Result<usize, Error> {
    match job {
        pages::JOB => pages::size(rows, block),
        village::FOUND | village::ADVANCE => Ok(village::batch(cmd)?.input_bytes()),
        8 | 9 => crate::device::probe::Probe::new(rows, block, job == 9)
            .map(|_| 0)
            .map_err(|_| Error::Input),
        _ => probe_request(job, rows, block),
    }
}

#[cfg(any(target_os = "macos", test))]
fn probe_request(job: u32, rows: u32, block: u32) -> Result<usize, Error> {
    if !matches!(block, 64 | 128 | 256) || !(1..=counter::LIMIT as u32).contains(&rows) {
        return Err(Error::Input);
    }
    match job {
        1 => Ok(0),
        2 if rows == memory::ROWS => Ok(0),
        3 => Ok(rows as usize * 24),
        4 => Ok(rules::batch(rows, block)?.input_bytes()),
        5 | 10 if rows == 1 => Ok(0),
        6 if rows <= 10 => Ok(0),
        7 if rows == 47 => Ok(0),
        _ => Err(Error::Input),
    }
}
