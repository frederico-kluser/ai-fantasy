//! Read launch limits and require the same identity in both inventory orders.

use super::{Adapter, Error, LocalId, identity, pick, probe};
use crate::{TARGET, capacity::MIB};
use hermeneutic_schema::ComputeCapability;
use std::fmt;

pub(super) trait Api {
    fn version(&self) -> Result<u32, Error>;
    fn count(&self) -> Result<usize, Error>;
    fn adapter(&self, n: usize) -> Result<Adapter, Error>;
    fn compute(&self, device: i32) -> Result<ComputeCapability, Error>;
    fn stats(&self, device: i32) -> Result<Stats, Error>;
    fn idle(&self, device: i32) -> Result<(), Error>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Limits {
    pub threads: u32,
    pub block: [u32; 3],
    pub grid: [u32; 3],
    pub shared: u32,
    pub warp: u32,
    pub processors: u32,
}

impl Limits {
    fn compatible(self) -> bool {
        self.threads >= 256
            && self.block[0] >= 256
            && !self.block.contains(&0)
            && !self.grid.contains(&0)
            && self.warp == 32
            && self.shared > 0
            && self.processors > 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stats {
    pub compute: ComputeCapability,
    pub bytes: u64,
    pub limits: Limits,
}

impl Stats {
    fn check(self) -> Result<(), Error> {
        if self.compute != TARGET {
            return Err(Error::Capability);
        }
        if self.bytes < (528 + 2048) * MIB {
            return Err(Error::Memory);
        }
        if !self.limits.compatible() {
            return Err(Error::Limits);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Reference,
    Local,
}

impl Policy {
    fn adapter(self, api: &impl Api, index: usize) -> Result<Adapter, Error> {
        let mut adapter = api.adapter(index)?;
        if let (
            Self::Local,
            Adapter::Nvidia {
                eligible, device, ..
            },
        ) = (self, &mut adapter)
        {
            *eligible = api.compute(*device)? == TARGET;
        }
        Ok(adapter)
    }

    fn resolve(self, list: &[Adapter], selected: LocalId) -> Result<identity::Chosen, Error> {
        let choice = match self {
            Self::Reference => pick(list, Some(selected))?,
            Self::Local => identity::pick_local(list)?,
        };
        if choice.id != selected {
            return Err(Error::UnknownSelector);
        }
        Ok(choice)
    }
}

/// Anonymous capabilities of one validated adapter, tagged by selection policy.
/// Contains neither a selector, an ordinal, a bus address nor a device handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    policy: Policy,
    version: u32,
    nvidia: usize,
    intel: usize,
    stats: Stats,
}

impl Profile {
    pub(super) fn allows(self, job: probe::Job) -> bool {
        self.policy == Policy::Reference || matches!(job, probe::Job::Batch(_))
    }

    /// Conservative remaining bytes before context creation. The CUDA
    /// addressable total may be smaller than NVML's framebuffer total.
    /// Charge all observed usage against both, even if some is reserved.
    #[must_use]
    pub fn available(&self, global_free: u64, charged: u64) -> u64 {
        global_free.min(self.stats.bytes.saturating_sub(charged))
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let model = match self.policy {
            Policy::Reference => "RTX4070Laptop",
            Policy::Local => "local-nvidia acceptance=false",
        };
        let architecture = self.stats.compute;
        let l = self.stats.limits;
        write!(
            f,
            "model={model} cc={}.{} api={} nvidia={} intel={} total_bytes={} ",
            architecture.major,
            architecture.minor,
            self.version,
            self.nvidia,
            self.intel,
            self.stats.bytes
        )?;
        write!(
            f,
            "max_threads={} block={:?} grid={:?} shared={} warp={} sm={} order=stable context=none",
            l.threads, l.block, l.grid, l.shared, l.warp, l.processors
        )
    }
}

pub(super) fn verify(api: &impl Api, selected: LocalId, intel: usize) -> Result<Profile, Error> {
    prepare(api, selected, intel).map(|(profile, _)| profile)
}

pub(super) fn prepare(
    api: &impl Api,
    selected: LocalId,
    intel: usize,
) -> Result<(Profile, i32), Error> {
    prepare_for(api, selected, intel, Policy::Reference)
}

pub(super) fn prepare_local(
    api: &impl Api,
    selected: LocalId,
    intel: usize,
) -> Result<(Profile, i32), Error> {
    prepare_for(api, selected, intel, Policy::Local)
}

fn prepare_for(
    api: &impl Api,
    selected: LocalId,
    intel: usize,
    policy: Policy,
) -> Result<(Profile, i32), Error> {
    let version = api.version()?;
    let nvidia = api.count()?;
    let mut list = Vec::new();
    let count = intel.checked_add(nvidia).ok_or(Error::Inventory)?;
    // The bounded inventory pipe can represent fewer than 100 UUID rows.
    if count > 128 {
        return Err(Error::Inventory);
    }
    list.try_reserve_exact(count)
        .map_err(|_| Error::Inventory)?;
    list.resize(intel, Adapter::Integrated);
    for i in 0..nvidia {
        list.push(policy.adapter(api, i)?);
    }
    let choice = policy.resolve(&list, selected)?;
    list.reverse();
    if policy.resolve(&list, selected)? != choice {
        return Err(Error::Inventory);
    }
    api.idle(choice.device)?;
    let stats = api.stats(choice.device)?;
    stats.check()?;
    api.idle(choice.device)?;
    Ok((
        Profile {
            policy,
            version,
            nvidia,
            intel,
            stats,
        },
        choice.device,
    ))
}

mod wire;
