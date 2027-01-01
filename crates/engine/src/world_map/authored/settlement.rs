//! Structural boundary of the authored settlement program.
use super::{AuthoredVillage, Initial, Use, Worker, fmt};
use crate::{
    LocalGpu,
    society::{Program, SocietyError},
    world_map::{
        FoodSupply, Readiness,
        travel::{EDGES, SITES},
    },
};

mod receipt;
mod wire;

/// Identity of the selected residence in the original layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// Building ID of a home already present.
    Existing(u32),
    /// Plot ID of a newly occupied site.
    Plot(u32),
}

/// A resident's starting account, address and food entitlement.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Settler {
    /// Founder account or a new account with zero balance.
    pub account: Worker,
    /// Address assigned on the device.
    pub home: Home,
    /// One portion was assigned. Consumption is a separate act.
    pub allocated: bool,
}

/// Private result for the coordinator. Nothing is published on refusal.
#[derive(PartialEq, Eq)]
pub struct Settlement<'a> {
    /// Unchanged residents, property, relationships and post definitions.
    pub initial: Initial<'a>,
    /// The device confirmed normal conditions or the requested crisis.
    pub readiness: Readiness,
    /// Number of assigned portions.
    pub distributed: u32,
    /// Stock retained at the supply location.
    pub remaining: u32,
    /// Number of residents without an initial portion.
    pub shortage: u32,
    /// Founders in original order followed by the generated residents.
    pub people: Vec<Settler>,
    /// Final assignments in original post order, including any vacancies.
    pub holders: Vec<Option<u32>>,
}

impl fmt::Debug for Settlement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Settlement").finish_non_exhaustive()
    }
}

/// Import is structural. These errors arise when requesting an occupation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettlementError {
    /// Outside the supported population or table sizes.
    Capacity,
    /// The supply location is missing from the village.
    UnknownSupply(u32),
    /// A device diagnosis prevents publication.
    Incompatible(Readiness),
    /// Number of supplied founders above the population requested.
    ExcessFounders(u32),
    /// Transport failure, device refusal or inconsistent receipt.
    Device(SocietyError),
}

const BAD: SettlementError = SettlementError::Device(SocietyError::Reply);
type Checked<T> = Result<T, SettlementError>;

impl<'a> AuthoredVillage<'a> {
    /// Reserve supplied accounts and homes, then fill permitted gaps on the GPU.
    /// Supports 1–128 residents, 16 sites, 32 roads, 32 residential entries
    /// (homes and plots together) and 32 posts. Stock is allocated once.
    ///
    /// # Errors
    /// Returns [SettlementError] if the request exceeds these bounds, the
    /// device rejects the scenario or a complete receipt cannot be verified.
    pub fn populate(
        &self,
        gpu: &LocalGpu,
        supply: FoodSupply,
        block: u32,
    ) -> Result<Settlement<'a>, SettlementError> {
        let words = self.request(supply)?;
        let reply = gpu
            .resolve(Program::Authored, &words, block)
            .map_err(SettlementError::Device)?;
        self.settlement(supply, &reply)
    }
}
