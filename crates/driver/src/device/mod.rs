//! Reference and local adapter selection, context-free reports and isolated load checks.

#[allow(
    unsafe_code,
    reason = "Narrow audited Linux CUDA and dynamic-loader ABI"
)]
mod bindings;
pub(crate) use bindings::Meter;
mod identity;
mod profile;

#[cfg(test)]
mod tests;

pub use identity::LocalId;
use identity::{Adapter, pick};
pub use profile::Profile;
use profile::{Api, Limits, Stats, verify};

const MODEL: &str = "NVIDIA GeForce RTX 4070 Laptop GPU";

/// A selection error does not authorize a simulation, fallback or new context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// CUDA library or required driver version unavailable.
    Unavailable,
    /// Library present but the required entry point is absent.
    MissingSymbol,
    /// No CUDA device is present.
    NoDevice,
    /// The operating system or driver denied access.
    Permission,
    /// Multiple eligible adapters, no selector.
    Ambiguous,
    /// Duplicate stable identity in the inventory.
    Duplicate,
    /// Malformed or null local identifier.
    InvalidSelector,
    /// The selected adapter disappeared or was not visible.
    UnknownSelector,
    /// Another model cannot stand in for the reference.
    Model,
    /// The compute architecture does not match the compiled target.
    Capability,
    /// The probe geometry is unsupported.
    Limits,
    /// Insufficient device memory.
    Memory,
    /// A context was already active during the preflight.
    Context,
    /// The inventory, counter, or shape was invalid.
    Inventory,
    /// Invalid or incomplete private handoff.
    Protocol,
    /// Unclassified CUDA status. Never attach raw command output or a local ID.
    Driver(i32),
}

fn status(code: i32) -> Result<(), Error> {
    match code {
        0 => Ok(()),
        2 => Err(Error::Memory),
        100 => Err(Error::NoDevice),
        101 => Err(Error::UnknownSelector),
        800 => Err(Error::Permission),
        3 | 803 | 804 => Err(Error::Unavailable),
        other => Err(Error::Driver(other)),
    }
}

/// Resolve the locally requested identity from NVIDIA inventory output.
///
/// # Errors
///
/// Rejects ambiguity, malformed input or a missing or incompatible card.
pub(crate) fn from_inventory(text: &str, requested: Option<LocalId>) -> Result<LocalId, Error> {
    let candidates = inventory(text, |model| Ok(model == MODEL))?;
    Ok(pick(&candidates, requested)?.id)
}

/// Select the sole compatible NVIDIA card without an external selector.
pub(crate) fn from_local_inventory(text: &str) -> Result<LocalId, Error> {
    let candidates = inventory(text, compatible)?;
    Ok(identity::pick_local(&candidates)?.id)
}

fn compatible(text: &str) -> Result<bool, Error> {
    let (major, minor) = text.split_once('.').ok_or(Error::Inventory)?;
    let component = |s: &str| {
        if (s.len() > 1 && s.starts_with('0')) || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::Inventory);
        }
        s.parse::<u16>().map_err(|_| Error::Inventory)
    };
    let cc = hermeneutic_schema::ComputeCapability {
        major: component(major)?,
        minor: component(minor)?,
    };
    Ok(cc == crate::TARGET)
}

fn inventory(text: &str, eligible: fn(&str) -> Result<bool, Error>) -> Result<Vec<Adapter>, Error> {
    let mut candidates = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let (token, field) = line.split_once(',').ok_or(Error::Inventory)?;
        let id = LocalId::parse(token.trim())?;
        let device = n.try_into().map_err(|_| Error::Inventory)?;
        candidates.push(Adapter::Nvidia {
            id,
            eligible: eligible(field.trim())?,
            device,
        });
    }
    Ok(candidates)
}

// Count Intel graphics separately. CUDA does not enumerate the integrated GPU.
fn intel_count() -> Result<usize, Error> {
    let mut count = 0;
    let entries = std::fs::read_dir("/sys/class/drm").map_err(|_| Error::Inventory)?;
    for entry in entries {
        let entry = entry.map_err(|_| Error::Inventory)?;
        let name = entry.file_name();
        if !is_card(name.to_str().unwrap_or_default()) {
            continue;
        }
        let path = entry.path().join("device/vendor");
        let vendor = std::fs::read_to_string(path).map_err(|_| Error::Inventory)?;
        count += usize::from(vendor.trim() == "0x8086");
    }
    Ok(count)
}

fn is_card(name: &str) -> bool {
    name.strip_prefix("card")
        .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

/// Read a profile in an admitted, isolated probe worker before context creation.
///
/// # Errors
///
/// Driver and identity failures are returned as distinct typed errors.
/// The caller must also check free VRAM through the live monitor.
pub fn inspect(selected: LocalId) -> Result<Profile, Error> {
    let api = bindings::Driver::open()?;
    verify(&api, selected, intel_count()?)
}

pub mod image;

pub mod link;

/// An anonymous preflight tied to the current process, thread and driver handle.
/// It has no active context. The supervisor must recheck pressure and available
/// memory before requesting any further action in this worker.
pub struct Ready {
    api: bindings::Driver,
    device: i32,
    profile: Profile,
    attempt: u64,
}

impl Ready {
    /// Qualify one supervised worker. Keep its exact device until release.
    ///
    /// # Errors
    ///
    /// Reject a foreign scope or a failed device preflight.
    pub fn prepare(attempt: u64, selected: LocalId) -> Result<Self, Error> {
        Self::prepare_with(attempt, selected, profile::prepare)
    }

    /// Qualify the sole compatible local NVIDIA card for simulation batches.
    /// The resulting profile cannot authorize reference qualification.
    ///
    /// # Errors
    ///
    /// Reject a foreign scope, changed identity, ambiguity or failed preflight.
    pub fn prepare_local(attempt: u64, selected: LocalId) -> Result<Self, Error> {
        Self::prepare_with(attempt, selected, profile::prepare_local)
    }

    fn prepare_with(
        attempt: u64,
        selected: LocalId,
        prepare: impl FnOnce(&bindings::Driver, LocalId, usize) -> Result<(Profile, i32), Error>,
    ) -> Result<Self, Error> {
        if !crate::telemetry::Worker::isolated(attempt) {
            return Err(Error::Protocol);
        }
        let api = bindings::Driver::open()?;
        let (profile, device) = prepare(&api, selected, intel_count()?)?;
        Ok(Self {
            api,
            device,
            profile,
            attempt,
        })
    }

    /// Return only the measured profile to the supervisor.
    #[must_use]
    pub fn profile(&self) -> Profile {
        self.profile
    }

    /// Inspect the reviewed embedded image after the second admission.
    /// Consumes this attempt. Never accepts a path, pointer or foreign PTX.
    ///
    /// # Errors
    ///
    /// Reject a stale worker, a missing entry or any resource failure.
    pub fn load(self, digest: &[u8; 64]) -> Result<link::Receipt, link::Fault> {
        self.run(digest, probe::Job::Load, || false)
    }

    /// Execute one reviewed diagnostic on this worker. A nonempty frame
    /// requires a fresh permission immediately before device reservation.
    ///
    /// # Errors
    ///
    /// Reject an unexpected digest, failed admission or incomplete operation.
    /// The supervisor must still verify the returned bytes against the job.
    pub fn run(
        self,
        digest: &[u8; 64],
        job: probe::Job,
        permit: impl FnMut() -> bool,
    ) -> Result<link::Receipt, link::Fault> {
        self.execute(digest, job, &[], permit)
    }

    /// Execute an exact, fixed-size payload in the admitted worker.
    /// No caller addresses or executable bytes can be supplied.
    ///
    /// # Errors
    ///
    /// Reject a wrong extent, unverified image, stale admission or driver failure.
    pub fn execute(
        self,
        digest: &[u8; 64],
        job: probe::Job,
        input: &[u8],
        permit: impl FnMut() -> bool,
    ) -> Result<link::Receipt, link::Fault> {
        self.supervised(digest, (job, None), input, permit)
    }

    fn supervised(
        self,
        digest: &[u8; 64],
        (job, hook): (probe::Job, Option<pressure::Hook<'_>>),
        input: &[u8],
        permit: impl FnMut() -> bool,
    ) -> Result<link::Receipt, link::Fault> {
        if job.payload_size() != input.len() || !crate::telemetry::Worker::isolated(self.attempt) {
            return Err(link::Fault::at(link::Stage::Protocol, -1));
        }
        let image = image::Image::embedded_for(job.image_for(input))
            .map_err(|_| link::Fault::at(link::Stage::Load, -1))?;
        if !self.profile.allows(job) || image.digest().as_bytes() != digest {
            return Err(link::Fault::at(link::Stage::Protocol, -1));
        }
        bindings::load(&self.api, self.device, image, (job, input, hook), permit)
    }
}

pub mod pressure;
pub mod probe;

pub mod metal;
