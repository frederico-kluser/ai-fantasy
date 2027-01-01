//! Structural adapter for initial housing and food allocation on the GPU.
use super::{
    RouteError, Scenario, WorldMap,
    travel::{EDGES, SITES},
};
use crate::{Call, Error, LocalGpu, Rule};

const BUILDINGS: usize = 16;
const HEADER: usize = 11;

/// Initial stock at one known place. An allocation does not imply consumption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoodSupply {
    /// Stable place ID in the source map.
    pub place: u32,
    /// Available individual portions.
    pub portions: u32,
}

/// Occupants of a single building. Resident IDs are zero-based and contiguous.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Residence {
    /// Stable building ID from the unmodified map.
    pub building: u32,
    /// First resident ID assigned to this building.
    pub first: u32,
    /// Number of residents starting at [Residence::first].
    pub count: u32,
    /// Portions assigned to this range, starting at its first resident.
    pub portions: u32,
}

/// Device diagnosis for the requested population and starting conditions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// All residents have a bed and an initial portion.
    Ready,
    /// All residents have a bed. The requested food shortage is present.
    Crisis,
    /// The map does not have enough beds even before checking access.
    Housing {
        /// Additional beds required.
        missing: u32,
    },
    /// Too few beds are connected both ways to the supply location.
    Access {
        /// Additional accessible beds required.
        missing: u32,
    },
    /// A food shortage was not requested.
    Food,
    /// A shortage was requested but there is enough food.
    NoCrisis,
}

/// Initial occupation, kept separately from the source map. An incompatible
/// scenario leaves all stock at its source and publishes no occupied ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occupation {
    /// Unchanged population and crisis request.
    pub scenario: Scenario,
    /// Original stock and location.
    pub supply: FoodSupply,
    /// Readiness or the reason the requested village could not be occupied.
    pub readiness: Readiness,
    /// Portions actually allocated to residents.
    pub distributed: u32,
    /// Portions retained at the source.
    pub remaining: u32,
    /// Difference between requested population and available portions, floored at zero.
    pub shortage: u32,
    /// Occupied ranges in ascending building ID order.
    pub homes: Vec<Residence>,
}

impl Readiness {
    pub(super) fn decode(tag: u32, missing: u32) -> Option<Self> {
        match (tag, missing) {
            (0, 0) => Some(Self::Ready),
            (1, 0) => Some(Self::Crisis),
            (2, 1..) => Some(Self::Housing { missing }),
            (3, 1..) => Some(Self::Access { missing }),
            (4, 0) => Some(Self::Food),
            (5, 0) => Some(Self::NoCrisis),
            _ => None,
        }
    }
}

impl Occupation {
    /// Whether the device confirmed all requested conditions, including any crisis.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        matches!(self.readiness, Readiness::Ready | Readiness::Crisis)
    }

    // LocalGpu::evaluate has checked the echo, table sizes and balances.
    pub(super) fn decode(values: &[u32], supply: FoodSupply) -> Result<Self, Error> {
        let (header, rows) = values.split_first_chunk::<HEADER>().ok_or(Error::Reply)?;
        let homes = rows
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[building, first, count, portions]| Residence {
                building,
                first,
                count,
                portions,
            })
            .collect();
        Ok(Self {
            scenario: Scenario {
                population: header[1],
                crisis: header[2] != 0,
            },
            supply,
            readiness: Readiness::decode(header[5], header[6]).ok_or(Error::Reply)?,
            distributed: header[7],
            remaining: header[8],
            shortage: header[9],
            homes,
        })
    }
}

impl WorldMap<'_> {
    pub(super) fn occupation_request(&self, supply: FoodSupply) -> Result<Call, RouteError> {
        if self.authored || self.buildings.len() > BUILDINGS {
            return Err(Error::Shape.into());
        }
        let mut words = self.network([
            2,
            self.scenario.population,
            u32::from(self.scenario.crisis),
            self.slot(supply.place)?,
            supply.portions,
        ])?;
        words.push(self.buildings.len() as u32);
        for house in self.buildings {
            words.extend([house.id, self.slot(house.place)?, house.capacity]);
        }
        Ok(Call::new(Rule::Geography, &words)?)
    }
}

impl LocalGpu {
    /// Allocate founders to homes with a directed path to the supply and back.
    /// Connectivity is topological. Use [LocalGpu::route] to price a later trip.
    /// The GPU fills eligible buildings in ascending ID order and allocates up
    /// to one portion per person in resident order. An explicit crisis requires
    /// fewer portions than people. Incompatibilities return a [Readiness] diagnosis.
    ///
    /// # Errors
    /// Rejects a [crate::world_map::authored::AuthoredVillage] view. This allocator
    /// cannot honor fixed residents or distinguish stores from homes.
    /// Accepts 1 to 16 places, up to 32 routes and up to 16 buildings.
    /// The supply must name a known place. Zero population is refused by the
    /// device. The transport requires blocks of 64, 128 or 256 threads.
    pub fn occupy(
        &self,
        map: WorldMap<'_>,
        supply: FoodSupply,
        block: u32,
    ) -> Result<Occupation, RouteError> {
        let response = self.geography(map.occupation_request(supply)?, block)?;
        Ok(Occupation::decode(&response, supply)?)
    }
}

fn within_capacity(id: u32, count: u32, last: bool, buildings: &[[u32; 3]]) -> bool {
    // An allocated range can end early only at the population boundary.
    buildings.iter().any(|&[building, _, capacity]| {
        id == building && (1..=capacity).contains(&count) && (last || count == capacity)
    })
}

// Validate only the reported ranges. Never traverse routes or choose homes here.
fn ranges(rows: &[[u32; 4]], buildings: &[[u32; 3]]) -> Option<(u32, u32)> {
    let mut next = 0_u32;
    let mut total = 0_u32;
    let mut previous = None;
    for (i, &[id, first, count, portions]) in rows.iter().enumerate() {
        if first != next
            || previous >= Some(id)
            || !within_capacity(id, count, i + 1 == rows.len(), buildings)
        {
            return None;
        }
        if portions > count || (portions > 0 && first != total) {
            return None;
        }
        next = next.checked_add(count)?;
        total = total.checked_add(portions)?;
        previous = Some(id);
    }
    Some((next, total))
}

fn buildings(input: &[u32]) -> Option<&[[u32; 3]]> {
    let &[
        2,
        1..=u32::MAX,
        0..=1,
        source,
        _,
        n @ 1..=SITES,
        m @ 0..=EDGES,
        ..,
    ] = input
    else {
        return None;
    };
    let (&count, data) = input.get(7 + 5 * m as usize..)?.split_first()?;
    if source >= n || count as usize > BUILDINGS || data.len() != 3 * count as usize {
        return None;
    }
    Some(data.as_chunks().0)
}

fn consistent(header: &[u32; HEADER], housed: u32, served: u32) -> bool {
    let [_, pop, crisis, _, stock, tag, missing, sent, left, gap, _] = *header;
    if sent.checked_add(left) != Some(stock) || gap != pop.saturating_sub(stock) {
        return false;
    }
    let published = (housed, served) == (pop, sent) && sent.checked_add(gap) == Some(pop);
    let withheld = (housed, sent) == (0, 0);
    match (Readiness::decode(tag, missing), crisis, gap) {
        (Some(Readiness::Ready), 0, 0) | (Some(Readiness::Crisis), 1, 1..) => published,
        (Some(Readiness::Food), 0, 1..) | (Some(Readiness::NoCrisis), 1, 0) => withheld,
        (Some(Readiness::Housing { .. } | Readiness::Access { .. }), _, _) => {
            withheld && missing <= pop
        }
        _ => false,
    }
}

pub(super) fn valid_reply(input: &[u32], values: &[u32]) -> bool {
    let Some(source) = buildings(input) else {
        return false;
    };
    let Some((header, rows)) = values.split_first_chunk::<HEADER>() else {
        return false;
    };
    if header[..5] != input[..5]
        || header[10] as usize > source.len()
        || rows.len() != 4 * header[10] as usize
    {
        return false;
    }
    ranges(rows.as_chunks().0, source)
        .is_some_and(|(housed, served)| consistent(header, housed, served))
}
