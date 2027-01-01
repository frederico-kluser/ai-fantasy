//! Structural adapters. Only the GPU generates the map, selects edges and prices trips.
use super::{Building, Route, Scenario, WorldMap};
use crate::{Call, Error, LocalGpu, Refusal, Rule, clock::Event};

pub(super) const SITES: u32 = 16;
pub(super) const EDGES: u32 = 32;

/// Owned geography. Borrow its tables using [GeneratedMap::view].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedMap {
    places: Vec<u32>,
    buildings: Vec<Building>,
    routes: Vec<Route>,
    scenario: Scenario,
}

/// A directed path with an absolute deadline, as returned by the GPU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Itinerary {
    /// Stable origin ID.
    pub from: u32,
    /// Stable destination ID.
    pub to: u32,
    /// Start of the journey in whole simulation seconds.
    pub departure: u64,
    /// First second at which the journey can end.
    pub arrival: u64,
    /// Route IDs in travel order. Empty only for a trip to the current place.
    pub routes: Vec<u32>,
}

impl Itinerary {
    /// Prepare an independent arrival for [LocalGpu::advance_clock]. The caller
    /// supplies a unique event ID and keeps this itinerary for destination lookup.
    #[must_use]
    pub fn event(&self, id: u64, actor: u32) -> Event {
        Event {
            id,
            actor,
            phase: 0,
            resource: 0,
            priority: 0,
            start: self.departure,
            due: self.arrival,
        }
    }
}

/// Failure to generate, occupy or travel across a map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteError {
    /// The given place ID is absent from the source table.
    UnknownPlace(u32),
    /// Unsupported input shape, supervisor failure or malformed response.
    Transport(Error),
    /// Device rejection, including disconnected endpoints or a time overflow.
    Refused(Refusal),
}

impl From<Error> for RouteError {
    fn from(error: Error) -> Self {
        Self::Transport(error)
    }
}

fn join(low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

struct Tables<'a> {
    sites: &'a [u32],
    houses: &'a [[u32; 3]],
    paths: &'a [[u32; 5]],
}

// Each generated site after the first owns two consecutive opposite edges.
// Imported maps have independent capacities, directions and positive u64 costs.
fn generated_pair([out, back]: &[[u32; 5]; 2], child: u32) -> bool {
    let id = 2 * (child - 1);
    let parent = out[1];
    parent < child
        && out[..3] == [id, parent, child]
        && back[..3] == [id + 1, child, parent]
        && matches!(out[3..], [30..=541, 0])
        && matches!(back[3..], [30..=541, 0])
}

impl<'a> Tables<'a> {
    fn parse(words: &'a [u32]) -> Option<Self> {
        let [0, n @ 1..=SITES, data @ ..] = words else {
            return None;
        };
        let (sites, rest) = data.split_at_checked(*n as usize)?;
        let (count, rest) = rest.split_first()?;
        let (houses, rest) = rest.split_at_checked(3 * sites.len())?;
        let (m, paths) = rest.split_first()?;
        if count != n || *m != 2 * (n - 1) || paths.len() != 5 * *m as usize {
            return None;
        }
        Some(Self {
            sites,
            houses: houses.as_chunks().0,
            paths: paths.as_chunks().0,
        })
    }

    fn valid(&self, n: u32) -> bool {
        if !self.sites.iter().copied().eq(0..n) {
            return false;
        }
        let buildings = self
            .houses
            .iter()
            .zip(0..)
            .all(|(&[id, place, capacity], i)| {
                id == i && place == i && (8..=15).contains(&capacity)
            });
        let routes = self
            .paths
            .as_chunks::<2>()
            .0
            .iter()
            .zip(1..)
            .all(|(pair, child)| generated_pair(pair, child));
        buildings && routes
    }
}

impl GeneratedMap {
    /// Read the same immutable tables and initial conditions as [WorldMap::import].
    #[must_use]
    pub fn view(&self) -> WorldMap<'_> {
        WorldMap {
            places: &self.places,
            buildings: &self.buildings,
            routes: &self.routes,
            scenario: self.scenario,
            authored: false,
        }
    }

    // The supervisor response has passed valid_reply, including all references.
    pub(super) fn decode(words: &[u32], scenario: Scenario) -> Result<Self, Error> {
        let tables = Tables::parse(words).ok_or(Error::Reply)?;
        let buildings = tables
            .houses
            .iter()
            .map(|&[id, place, capacity]| Building {
                id,
                place,
                capacity,
            })
            .collect();
        let routes = tables
            .paths
            .iter()
            .map(|&[id, from, to, lo, hi]| Route {
                id,
                from,
                to,
                seconds: join(lo, hi),
            })
            .collect();
        Ok(Self {
            places: tables.sites.to_vec(),
            buildings,
            routes,
            scenario,
        })
    }
}

// Check the receipt against only the edges named by the GPU. The host
// never searches for a path or chooses among alternatives.
fn linked_duration(
    edges: &[[u32; 5]],
    path: &[u32],
    mut site: u32,
    to: u32,
    n: u32,
) -> Option<u64> {
    if site >= n || path.len() >= n as usize {
        return None;
    }
    let mut seen = 1_u32 << site;
    let mut total = 0_u64;
    for id in path {
        let &[_, from, next, lo, hi] = edges.iter().find(|row| row[0] == *id)?;
        if from != site || next >= n || seen & (1 << next) != 0 {
            return None;
        }
        let seconds = join(lo, hi);
        if seconds == 0 {
            return None;
        }
        total = total.checked_add(seconds)?;
        site = next;
        seen |= 1 << site;
    }
    (site == to).then_some(total)
}

fn itinerary(input: &[u32], values: &[u32]) -> bool {
    let [
        1,
        from,
        to,
        low,
        high,
        n @ 1..=SITES,
        m @ 0..=EDGES,
        edges @ ..,
    ] = input
    else {
        return false;
    };
    let [1, a, b, c, d, path @ ..] = values else {
        return false;
    };
    if edges.len() != 5 * *m as usize || (low, high) != (a, b) {
        return false;
    }
    linked_duration(edges.as_chunks().0, path, *from, *to, *n)
        .and_then(|duration| join(*a, *b).checked_add(duration))
        == Some(join(*c, *d))
}

pub(crate) fn valid_reply(call: &Call, values: &[u32]) -> bool {
    match &call.fields[2..] {
        [0, _, _, n @ 1..=SITES] => Tables::parse(values).is_some_and(|table| table.valid(*n)),
        input @ [2, ..] => super::occupation::valid_reply(input, values),
        input => itinerary(input, values),
    }
}

impl WorldMap<'_> {
    pub(super) fn slot(&self, id: u32) -> Result<u32, RouteError> {
        if self.places.len() > SITES as usize || self.routes.len() > EDGES as usize {
            return Err(Error::Shape.into());
        }
        self.places
            .iter()
            .position(|&place| place == id)
            .map(|i| i as u32)
            .ok_or(RouteError::UnknownPlace(id))
    }

    pub(super) fn network(&self, prefix: [u32; 5]) -> Result<Vec<u32>, RouteError> {
        let mut words = Vec::with_capacity(7 + self.routes.len() * 5);
        words.extend(prefix);
        words.extend([self.places.len() as u32, self.routes.len() as u32]);
        for route in self.routes {
            words.extend([
                route.id,
                self.slot(route.from)?,
                self.slot(route.to)?,
                route.seconds as u32,
                (route.seconds >> 32) as u32,
            ]);
        }
        Ok(words)
    }

    pub(super) fn request(&self, [from, to]: [u32; 2], start: u64) -> Result<Call, RouteError> {
        let words = self.network([
            1,
            self.slot(from)?,
            self.slot(to)?,
            start as u32,
            (start >> 32) as u32,
        ])?;
        Ok(Call::new(Rule::Geography, &words)?)
    }
}

impl LocalGpu {
    pub(super) fn geography(&self, request: Call, block: u32) -> Result<Vec<u32>, RouteError> {
        let mut rows = self.evaluate(&[request], block)?;
        let row = rows.pop().ok_or(Error::Reply)?;
        if let Some(reason) = row.refusal {
            return Err(RouteError::Refused(reason));
        }
        Ok(row.values)
    }

    /// Generate 1 to 16 connected sites, one building per site and directed
    /// paths in both directions. The scenario is preserved for later occupancy.
    /// The seed is a map key, independent of the event clock's stream.
    ///
    /// # Errors
    /// Invalid site counts give [Refusal::Range] or [Refusal::Capacity].
    /// The local supervisor accepts blocks of 64, 128 or 256 threads.
    pub fn generate_map(
        &self,
        seed: u64,
        sites: u32,
        scenario: Scenario,
        block: u32,
    ) -> Result<GeneratedMap, RouteError> {
        let words = [0, seed as u32, (seed >> 32) as u32, sites];
        let reply = self.geography(Call::new(Rule::Geography, &words)?, block)?;
        Ok(GeneratedMap::decode(&reply, scenario)?)
    }

    /// Find the fastest trip between two place IDs supplied as `[from, to]`.
    /// Equal durations prefer the lexicographically smallest route ID sequence.
    /// Accepts up to 16 sites and 32 directed routes, with the same block
    /// widths as [LocalGpu::generate_map]. Source tables stay unchanged.
    ///
    /// # Errors
    /// Unknown IDs give [RouteError::UnknownPlace]. The GPU returns
    /// [Refusal::Missing] for disconnection and [Refusal::Range] if no arrival
    /// fits in a u64. Transport errors include tables over the supported limit.
    pub fn route(
        &self,
        map: WorldMap<'_>,
        endpoints: [u32; 2],
        departure: u64,
        block: u32,
    ) -> Result<Itinerary, RouteError> {
        let words = self.geography(map.request(endpoints, departure)?, block)?;
        let [1, _, _, low, high, routes @ ..] = &words[..] else {
            return Err(Error::Reply.into());
        };
        Ok(Itinerary {
            from: endpoints[0],
            to: endpoints[1],
            departure,
            arrival: join(*low, *high),
            routes: routes.to_vec(),
        })
    }
}
