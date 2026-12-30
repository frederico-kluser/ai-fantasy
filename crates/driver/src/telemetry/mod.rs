//! Read-only Linux telemetry for the qualification machine.
//!
//! The supervisor thread never waits indefinitely on a driver or filesystem.
//! It owns no CUDA context. A lost reading must be passed as `None` to the monitor.

mod group;
mod parse;
mod reader;

#[cfg(test)]
mod tests;

use crate::capacity::{Available, Footprint, MIB, Pressure, Sample};
use std::process::{self, Child};
use std::time::Duration;

pub use reader::{Sampler, select, select_local};

/// Source of an unusable observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensor {
    /// Missing or malformed MemAvailable.
    Memory,
    /// Missing system-wide full stall counter.
    Pressure,
    /// Missing, shared or unbounded worker group, or missing supervisor data.
    Scope,
    /// Unexpected adapter, command failure or unusable VRAM reading.
    Device,
    /// Missing or malformed free bytes on the destination filesystem.
    Disk,
    /// No timely sample. The reader must not be reused.
    Deadline,
    /// Worker did not answer or its private channel failed.
    Worker,
}

/// A read-only reference to a worker in its own transient scope.
/// It cannot send signals or select an arbitrary process for termination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Worker {
    owner: u32,
    pid: u32,
    attempt: u64,
    limit: u64,
}

impl Worker {
    /// Capture a spawned child's PID for accounting only.
    #[must_use]
    pub fn of(child: &Child, attempt: u64) -> Self {
        Self {
            owner: process::id(),
            pid: child.id(),
            attempt,
            limit: Self::LIMIT,
        }
    }

    /// Use the separate cap for a worker admitted to create a CUDA context.
    #[must_use]
    pub fn for_context(self) -> Self {
        Self {
            limit: Self::CONTEXT_LIMIT,
            ..self
        }
    }

    /// Scope name for this supervisor and attempt.
    #[must_use]
    pub fn scope(attempt: u64) -> String {
        scope_name(process::id(), attempt)
    }

    fn name(self) -> String {
        scope_name(self.owner, self.attempt)
    }

    /// Check this child's own scope and its supervisor before accepting work.
    #[must_use]
    pub fn isolated(attempt: u64) -> bool {
        group::isolated(&|p| std::fs::read_to_string(p).ok(), process::id(), attempt).is_some()
    }

    /// Maximum RSS charge reserved for the diagnostic child.
    pub const LIMIT: u64 = 128 * MIB;
    /// GPU worker cap within the 512 MiB simultaneous reservation.
    pub const CONTEXT_LIMIT: u64 = 384 * MIB;
}

/// Resident bytes of the calling process.
pub(crate) fn resident() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    parse::kib(&status, "VmRSS:")
}

fn scope_name(owner: u32, attempt: u64) -> String {
    format!("hc-probe-{owner}-{attempt}.scope")
}

fn micros(value: Duration) -> Option<u64> {
    value.as_micros().try_into().ok()
}

fn assemble(
    at_us: u64,
    read: &dyn Fn(&str) -> Option<String>,
    worker: Option<Worker>,
    gpu: Option<(u64, u64)>,
    disk: &str,
) -> Result<Sample, Sensor> {
    let memory = read("/proc/meminfo").ok_or(Sensor::Memory)?;
    let ram = parse::kib(&memory, "MemAvailable:").ok_or(Sensor::Memory)?;
    let pressure = read("/proc/pressure/memory").ok_or(Sensor::Pressure)?;
    let system_us = parse::stall(&pressure).ok_or(Sensor::Pressure)?;
    let (device, charged) = gpu.ok_or(Sensor::Device)?;
    let disk = parse::disk(disk).ok_or(Sensor::Disk)?;
    let usage = group::read_usage(read, worker)?;
    Ok(Sample {
        at_us,
        free: Available { ram, device, disk },
        used: Footprint {
            rss: usage.rss,
            pinned: usage.pinned,
            device: charged,
            ..Footprint::default()
        },
        pressure: Pressure {
            system_us,
            group_us: usage.pressure,
            oom: usage.oom,
        },
    })
}
