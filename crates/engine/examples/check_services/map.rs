//! One street junction, two staffed destinations, independent reverse edges.
use super::*;
use hermeneutic_core::{
    production::Worker,
    world_map::{Route, Scenario, authored::*},
};
use std::num::NonZeroU32;

const fn road(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}

const ROADS: [Route; 5] = [
    road(1, 3, 4, 4),
    road(2, 4, 11, 6),
    road(3, 11, 3, 7),
    road(4, 4, 12, 8),
    road(5, 12, 3, 9),
];

const fn counter(place: u32, usage: Use) -> Premise {
    Premise {
        id: place,
        place,
        capacity: Some(2),
        usage,
    }
}

fn initial() -> Initial<'static> {
    Initial {
        people: &[
            Founder {
                account: Worker { id: 7, cash: 5 },
                home: 3,
            },
            Founder {
                account: Worker { id: 5, cash: 10 },
                home: 3,
            },
        ],
        posts: &[
            Post {
                id: 20,
                building: 11,
                role: 1,
                holder: Some(5),
            },
            Post {
                id: 21,
                building: 12,
                role: 1,
                holder: Some(5),
            },
        ],
        ..Initial::default()
    }
}

pub(super) fn village(return_path: bool) -> AuthoredVillage<'static> {
    let layout = Layout {
        centimetres_per_unit: NonZeroU32::new(100).unwrap(),
        sites: &[
            Site { id: 3, x: -2, y: 0 },
            Site { id: 4, x: 0, y: 0 },
            Site { id: 11, x: 3, y: 0 },
            Site { id: 12, x: 0, y: 4 },
        ],
        premises: &PREMISES,
        routes: if return_path { &ROADS } else { &ROADS[..2] },
        plots: &[],
    };
    let scenario = Scenario {
        population: 2,
        crisis: false,
    };
    AuthoredVillage::import(layout, initial(), scenario).unwrap()
}

const PREMISES: [Premise; 3] = [
    counter(3, Use::Home { fill: false }),
    counter(11, Use::Market),
    counter(12, Use::Workshop),
];
