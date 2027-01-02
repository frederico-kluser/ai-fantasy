//! Immutable village inputs supplied by a creator before generation.
//!
//! The coordinator keeps the whole [AuthoredVillage], including private balances.
//! Import checks table structure and references. Filling vacancies, constructing
//! on plots, testing reachability and resolving shortages all belong to the GPU.
use super::{Building, ImportError, Route, Scenario, WorldMap};
use crate::production::Worker;
use std::{fmt, num::NonZeroU32};

mod check;
pub mod services;
mod settlement;
pub use settlement::{Home, Settlement, SettlementError, Settler};

/// Place coordinates in signed whole units of [Layout::centimetres_per_unit].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    /// Stable place ID.
    pub id: u32,
    /// Horizontal coordinate.
    pub x: i32,
    /// Vertical coordinate.
    pub y: i32,
}

/// Intended use of an existing building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// A home may already have fixed residents.
    Home {
        /// Whether the generator may fill the remaining beds.
        fill: bool,
    },
    /// A trading venue without residential beds.
    Market,
    /// A production site without residential beds.
    Workshop,
}

/// Existing premises. Occupancy limits use people, even outside homes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Premise {
    /// Stable building ID.
    pub id: u32,
    /// Existing place ID.
    pub place: u32,
    /// A missing limit is invalid. A declared zero is preserved.
    pub capacity: Option<u32>,
    /// The creator's fixed designation.
    pub usage: Use,
}

/// A site where the creator expressly permits a new home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plot {
    /// Stable plot ID in a separate namespace from existing buildings.
    pub id: u32,
    /// Existing place ID.
    pub place: u32,
    /// Required upper bound on new beds.
    pub capacity: Option<u32>,
}

/// Unchanged geography and explicit building permissions, in source order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout<'a> {
    /// Whole centimetres represented by a single coordinate step.
    pub centimetres_per_unit: NonZeroU32,
    /// Placed locations.
    pub sites: &'a [Site],
    /// Existing buildings.
    pub premises: &'a [Premise],
    /// Only these lots may be built on.
    pub plots: &'a [Plot],
    /// Directed connections with independent travel times in seconds.
    pub routes: &'a [Route],
}

/// A resident whose identity, starting account and home are fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Founder {
    /// Resident ID and initial whole currency units.
    pub account: Worker,
    /// A residential building ID.
    pub home: u32,
}

/// A directed relationship declared by the creator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bond {
    /// Stable relationship ID.
    pub id: u32,
    /// Resident ID at the origin.
    pub from: u32,
    /// Resident ID at the destination.
    pub to: u32,
    /// Relationship category from the creator's catalog.
    pub kind: u32,
}

/// A unique lot of resources belonging to one founder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asset {
    /// Stable lot ID, independent of its owner and category.
    pub id: u32,
    /// Category from the resource catalog.
    pub kind: u32,
    /// Resident ID of the sole owner.
    pub owner: u32,
    /// Number of whole units.
    pub quantity: NonZeroU32,
}

/// A fixed post at a building, either assigned or open to generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Post {
    /// Stable post ID.
    pub id: u32,
    /// Existing building ID.
    pub building: u32,
    /// Role from the creator's catalog. It grants no authority by itself.
    pub role: u32,
    /// A fixed resident ID or an explicitly open vacancy.
    pub holder: Option<u32>,
}

/// Supplied records only. Generated state must be stored separately.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Initial<'a> {
    /// Residents with fixed homes and balances.
    pub people: &'a [Founder],
    /// Relationships between fixed residents.
    pub bonds: &'a [Bond],
    /// Initial property.
    pub assets: &'a [Asset],
    /// Declared positions.
    pub posts: &'a [Post],
}

impl fmt::Debug for Initial<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Initial").finish_non_exhaustive()
    }
}

/// Namespace of an identifier in an import diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Table {
    /// Geographic location.
    Place,
    /// Existing premises.
    Building,
    /// Authorized building lot.
    Plot,
    /// Fixed resident.
    Person,
    /// Directed relationship.
    Bond,
    /// Property lot.
    Asset,
    /// Declared position.
    Post,
}

/// Import reports the offending source ID without publishing a partial village.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VillageError {
    /// The original map validation failed, including failure to reserve storage.
    Map(ImportError),
    /// A repeated ID in one input table.
    Duplicate(Table, u32),
    /// A reference names a missing ID in this table.
    Missing(Table, u32),
    /// The building or plot has no stated occupancy limit.
    UnknownCapacity(Table, u32),
    /// A resident's building is not a home.
    NotHome(u32),
    /// The same resource lot was assigned to different owners.
    OwnershipConflict(u32),
}

/// A validated, immutable source for village generation.
pub struct AuthoredVillage<'a> {
    layout: Layout<'a>,
    initial: Initial<'a>,
    scenario: Scenario,
    places: Vec<u32>,
    buildings: Vec<Building>,
}

impl fmt::Debug for AuthoredVillage<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthoredVillage").finish_non_exhaustive()
    }
}

impl<'a> AuthoredVillage<'a> {
    /// Import the creator's tables without generating any residents or changing
    /// the requested population. Feasibility is a separate device operation.
    ///
    /// # Errors
    /// Returns [VillageError] on invalid geography, duplicate IDs, missing
    /// capacities, broken references, incompatible ownership or storage failure.
    pub fn import(
        layout: Layout<'a>,
        initial: Initial<'a>,
        scenario: Scenario,
    ) -> Result<Self, VillageError> {
        let places = check::project(layout.sites, |site| Ok(site.id))?;
        let buildings = check::project(layout.premises, check::building)?;
        WorldMap::import(&places, &buildings, layout.routes, scenario)
            .map_err(VillageError::Map)?;
        check::references(layout, initial)?;
        Ok(Self {
            layout,
            initial,
            scenario,
            places,
            buildings,
        })
    }

    /// Original coordinates, scale, permissions, roads and buildings.
    #[must_use]
    pub fn layout(&self) -> Layout<'a> {
        self.layout
    }

    /// Original residents, positions, relationships and property.
    #[must_use]
    pub fn initial(&self) -> Initial<'a> {
        self.initial
    }

    /// Geography for routing. The anonymous housing allocator rejects this
    /// view because it cannot represent the creator's constraints.
    #[must_use]
    pub fn map(&self) -> WorldMap<'_> {
        WorldMap {
            places: &self.places,
            buildings: &self.buildings,
            routes: self.layout.routes,
            scenario: self.scenario,
            authored: true,
        }
    }
}

#[cfg(test)]
mod tests;
