//! A closed family home, three open homes and one authorized plot.
use hermeneutic_core::{
    production::Worker,
    world_map::{Route, Scenario, authored::*},
};
use std::num::NonZeroU32;

const UNIT: NonZeroU32 = NonZeroU32::new(1).unwrap();
const PLOT: Plot = Plot {
    id: 7,
    place: 42,
    capacity: Some(38),
};
const SHORT: Plot = Plot {
    capacity: Some(37),
    ..PLOT
};

const fn home(id: u32) -> Premise {
    Premise {
        id,
        place: 0,
        capacity: Some(20),
        usage: Use::Home { fill: true },
    }
}

const BUILDINGS: [Premise; 6] = [
    Premise {
        id: 7,
        place: 0,
        capacity: Some(2),
        usage: Use::Home { fill: false },
    },
    home(11),
    home(13),
    home(12),
    Premise {
        id: 2,
        place: 42,
        capacity: Some(20),
        usage: Use::Market,
    },
    Premise {
        id: 9,
        place: 42,
        capacity: Some(1),
        usage: Use::Workshop,
    },
];

pub(super) fn initial() -> Initial<'static> {
    Initial {
        people: &[
            Founder {
                account: Worker { id: 90, cash: 35 },
                home: 7,
            },
            Founder {
                account: Worker { id: 0, cash: 4 },
                home: 7,
            },
        ],
        bonds: &[Bond {
            id: 8,
            kind: 1,
            from: 0,
            to: 90,
        }],
        assets: &[Asset {
            id: 9,
            owner: 90,
            kind: 4,
            quantity: UNIT,
        }],
        posts: &[],
    }
}

pub(super) fn village(n: u32, crisis: bool, short: bool) -> AuthoredVillage<'static> {
    let layout = Layout {
        centimetres_per_unit: UNIT,
        sites: &[Site { id: 42, x: 8, y: 5 }, Site { id: 0, x: 2, y: -1 }],
        premises: &BUILDINGS,
        plots: if short { &[SHORT] } else { &[PLOT] },
        routes: &[
            Route {
                id: 1,
                from: 0,
                to: 42,
                seconds: 8,
            },
            Route {
                id: 2,
                from: 42,
                to: 0,
                seconds: 8,
            },
        ],
    };
    AuthoredVillage::import(
        layout,
        initial(),
        Scenario {
            population: n,
            crisis,
        },
    )
    .unwrap()
}

// Site zero is valid in an authored map but cannot serialize multiple shifts.
pub(super) fn zero_site() -> AuthoredVillage<'static> {
    const ZERO: [Premise; 6] = {
        let mut buildings = BUILDINGS;
        buildings[5].place = 0;
        buildings
    };
    let village = village(100, false, false);
    let layout = Layout {
        premises: &ZERO,
        ..village.layout()
    };
    AuthoredVillage::import(layout, initial(), village.map().scenario()).unwrap()
}
