//! CAL-01. Author the reference village using the same GPU rules for both modes.
//!
//! [Design::form] preserves the creator's settlement, adds independent abilities,
//! tools and unclaimed work periods. It never signs employment contracts.
//! [Trial::preview] explores one window of time without changing the village.
use crate::{
    LocalGpu,
    production::Workshop,
    resident::Need,
    society::{Program, SocietyError},
    world_map::{
        FoodSupply,
        authored::{AuthoredVillage, Settlement, SettlementError, Use},
    },
};
use std::{fmt, ops::RangeInclusive};

pub mod calibration;
mod needs;
pub use needs::{Choice, Outcome, Preview, Trial};
mod founding;
pub use founding::{Aptitude, Foundation, Opening};
#[cfg(test)]
mod tests;
mod wire;

/// A failed request publishes no settlement or partial assignments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The selected building does not exist.
    UnknownBuilding(u32),
    /// The map or its authorized vacancies cannot support this settlement.
    Settlement(SettlementError),
    /// Includes invalid parameters, failed dispatches and malformed replies.
    Device(SocietyError),
}

impl From<SocietyError> for Error {
    fn from(value: SocietyError) -> Self {
        Self::Device(value)
    }
}

const BAD: Error = Error::Device(SocietyError::Reply);
type Result<T> = std::result::Result<T, Error>;

/// Initial resources and the terms of work at one serial food station.
/// Each value is an integer. [Catalog::limits] gives the inclusive intervals.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Values<T = u32> {
    /// Portions before the initial allocation of up to one per resident.
    pub portions: T,
    /// Whole units of material available to the station.
    pub materials: T,
    /// Whole units of money initially held by the station.
    pub cash: T,
    /// Working seconds to complete a portion.
    pub seconds_per_portion: T,
    /// Whole material units consumed per portion.
    pub inputs_per_portion: T,
    /// Whole units of money per second of completed work.
    pub wage_per_second: T,
    /// Consecutive work periods to offer. They need not be filled.
    pub vacancies: T,
    /// Tools to issue, at most one per newly generated person.
    pub tools: T,
}

/// Fixed rules and inclusive parameter bounds returned by the device.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Catalog {
    /// Ranges before checking the scenario and number of new residents.
    pub limits: Values<RangeInclusive<u32>>,
    /// Required population of this profile.
    pub people: u32,
    /// Maximum duration of each work period and need preview in seconds.
    pub window: u32,
    /// Hunger points accumulated per elapsed hour.
    pub hunger_per_hour: u32,
    /// Wear points accumulated per hour of tool use.
    pub wear_per_hour: u32,
    /// Minimum deficit in points for a need to compete.
    pub threshold: u32,
    /// Time required to eat, in seconds.
    pub meal_seconds: u32,
    /// Time required to repair a tool, in seconds.
    pub repair_seconds: u32,
    /// Hunger points relieved by a completed meal.
    pub relief: u32,
}

impl Catalog {
    /// Read the versioned bounds and fixed values of the active program.
    ///
    /// # Errors
    /// Rejects failed submissions and invalid range tables.
    pub fn load(gpu: &LocalGpu, block: u32) -> Result<Self> {
        let reply = gpu.resolve(Program::Parameters, &[0], block)?;
        Self::decode(&reply)
    }
}

/// Assisted starting stock. The choice must agree with the declared crisis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Food {
    /// 120 portions for 100 residents.
    Enough,
    /// 60 portions for 100 residents.
    Shortage,
}

/// Assisted working time per portion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Pace {
    /// Ten minutes per portion.
    Standard,
    /// Five minutes per portion.
    Fast,
}

/// Two ways to request the same canonical fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Settings {
    /// Choose starting food and productivity.
    Assisted(Food, Pace),
    /// Supply every adjustable integer directly.
    Explicit(Values),
}

/// Creator-supplied choices for the existing map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Design {
    /// Key for the independent resident draws.
    pub seed: u64,
    /// Existing workshop building ID. Its site must be nonzero because
    /// resource zero does not serialize shifts on the event clock. The
    /// authored map may still use site zero for other purposes.
    pub workshop: u32,
    /// Assisted choices or a complete explicit configuration.
    pub settings: Settings,
}

/// Independent ceilings and joint potential if every available period is staffed.
/// This estimate consumes no materials and pays no wages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Forecast {
    /// Canonical values accepted by the device.
    pub values: Values,
    /// Food portions possible within the offered periods alone.
    pub by_time: u32,
    /// Food portions possible with the materials alone.
    pub by_material: u32,
    /// Food portions affordable at the offered wage.
    pub by_cash: u32,
    /// Maximum portions under all three constraints.
    pub potential: u32,
    /// Whole units of money required for that potential output.
    pub payroll: u32,
}

impl Design {
    /// Inspect productivity and resources before generating anyone.
    ///
    /// # Errors
    /// Rejects missing or unusable sites, contradictory choices and failed requests.
    pub fn assess(
        self,
        gpu: &LocalGpu,
        village: &AuthoredVillage<'_>,
        block: u32,
    ) -> Result<Forecast> {
        self.review(gpu, village, block)
            .map(|(forecast, _)| forecast)
    }
}
