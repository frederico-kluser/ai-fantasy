//! Immutable geography generated on the GPU or supplied by a game. Import checks only the shape of the
//! request. Occupancy, access, travel and scenario feasibility belong to the GPU.
//!
//! Each table has its own ID space. IDs may be sparse, including zero. A route
//! goes in one direction. Add a separate route for a return trip.
//!
//! ```
//! use hermeneutic_core::world_map::{Building, Route, Scenario, WorldMap};
//!
//! let market = 42;
//! let home = 7;
//! let sites = [market, home];
//! let houses = [Building { id: 1, place: home, capacity: 4 }];
//! let paths = [Route { id: 5, from: market, to: home, seconds: 300 }];
//! let start = Scenario { population: 100, crisis: true };
//! let map = WorldMap::import(&sites, &houses, &paths, start).unwrap();
//! assert_eq!(map.routes()[0].seconds, 300);
//! assert_eq!(map.scenario(), start);
//! ```

pub mod authored;
mod occupation;
mod travel;
pub use occupation::{FoodSupply, Occupation, Readiness, Residence};
pub(crate) use travel::valid_reply;
pub use travel::{GeneratedMap, Itinerary, RouteError};

/// A building on the source map. Its occupants belong to the simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Building {
    /// Stable building ID.
    pub id: u32,
    /// ID of the place containing this building.
    pub place: u32,
    /// Occupancy limit supplied by the game.
    pub capacity: u32,
}

/// A directed connection between two places on the source map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    /// Stable route ID, independent of the two endpoints.
    pub id: u32,
    /// Origin place ID.
    pub from: u32,
    /// Destination place ID.
    pub to: u32,
    /// Positive travel duration in whole simulation seconds.
    pub seconds: u64,
}

/// Initial conditions requested by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenario {
    /// Requested number of founders, preserved even under a housing shortage.
    pub population: u32,
    /// Whether a crisis is an intentional starting condition.
    pub crisis: bool,
}

/// An import failure. All identifiers refer to the caller's original tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportError {
    /// Insufficient memory for temporary validation indexes.
    Capacity,
    /// A place ID occurs more than once.
    DuplicatePlace(u32),
    /// A building ID occurs more than once.
    DuplicateBuilding(u32),
    /// A route ID occurs more than once.
    DuplicateRoute(u32),
    /// A building refers to an unknown place.
    UnknownSite {
        /// Building ID.
        building: u32,
        /// Missing place ID.
        place: u32,
    },
    /// A route starts at an unknown place.
    UnknownOrigin {
        /// Route ID.
        route: u32,
        /// Missing origin ID.
        place: u32,
    },
    /// A route ends at an unknown place.
    UnknownDestination {
        /// Route ID.
        route: u32,
        /// Missing destination ID.
        place: u32,
    },
    /// The named route has zero travel time.
    InvalidDuration(u32),
}

/// Immutable view of validated game inputs, in the caller's original order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldMap<'a> {
    places: &'a [u32],
    buildings: &'a [Building],
    routes: &'a [Route],
    scenario: Scenario,
    authored: bool,
}

impl<'a> WorldMap<'a> {
    /// Validate the source tables without changing or taking ownership of them.
    ///
    /// # Errors
    ///
    /// Returns [ImportError] for repeated IDs within a table, missing place
    /// references, zero durations or failure to reserve validation storage.
    pub fn import(
        places: &'a [u32],
        buildings: &'a [Building],
        routes: &'a [Route],
        scenario: Scenario,
    ) -> Result<Self, ImportError> {
        let index = unique_ids(places.iter().copied(), ImportError::DuplicatePlace)?;
        unique_ids(
            buildings.iter().map(|b| b.id),
            ImportError::DuplicateBuilding,
        )?;
        unique_ids(routes.iter().map(|r| r.id), ImportError::DuplicateRoute)?;
        for building in buildings {
            if index.binary_search(&building.place).is_err() {
                return Err(ImportError::UnknownSite {
                    building: building.id,
                    place: building.place,
                });
            }
        }
        for route in routes {
            route.validate(&index)?;
        }
        Ok(Self {
            places,
            buildings,
            routes,
            scenario,
            authored: false,
        })
    }

    /// Original place IDs.
    #[must_use]
    pub fn places(&self) -> &'a [u32] {
        self.places
    }

    /// Original buildings and their occupancy limits.
    #[must_use]
    pub fn buildings(&self) -> &'a [Building] {
        self.buildings
    }

    /// Original directed connections and travel times.
    #[must_use]
    pub fn routes(&self) -> &'a [Route] {
        self.routes
    }

    /// Requested initial conditions before world generation.
    #[must_use]
    pub fn scenario(&self) -> Scenario {
        self.scenario
    }
}

// Index only the IDs. A large, sparse ID never controls the allocation size.
fn unique_ids(
    source: impl ExactSizeIterator<Item = u32>,
    duplicate: fn(u32) -> ImportError,
) -> Result<Vec<u32>, ImportError> {
    let mut ids = Vec::new();
    ids.try_reserve_exact(source.len())
        .map_err(|_| ImportError::Capacity)?;
    ids.extend(source);
    ids.sort_unstable();
    if let Some(pair) = ids.windows(2).find(|pair| pair[0] == pair[1]) {
        return Err(duplicate(pair[0]));
    }
    Ok(ids)
}

impl Route {
    fn validate(&self, places: &[u32]) -> Result<(), ImportError> {
        if places.binary_search(&self.from).is_err() {
            return Err(ImportError::UnknownOrigin {
                route: self.id,
                place: self.from,
            });
        }
        if places.binary_search(&self.to).is_err() {
            return Err(ImportError::UnknownDestination {
                route: self.id,
                place: self.to,
            });
        }
        if self.seconds == 0 {
            return Err(ImportError::InvalidDuration(self.id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod occupation_tests;
#[cfg(test)]
mod travel_tests;
