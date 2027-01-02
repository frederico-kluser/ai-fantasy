//! Two home sites reach one workshop by independent directed links.
use super::*;
use hermeneutic_core::{
    parameters::{Design, Settings, Values},
    resident::Need,
    routines::Period,
    world_map::{Route, Scenario, authored::*},
};
use std::num::NonZeroU32;

const fn house(id: u32, capacity: u32) -> Premise {
    Premise {
        id,
        place: 0,
        usage: Use::Home { fill: true },
        capacity: Some(capacity),
    }
}

const fn edge(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}

const SITES: [Site; 3] = [
    Site { id: 0, x: 1, y: 2 },
    Site { id: 1, x: 5, y: 6 },
    Site { id: 42, x: 8, y: 9 },
];
const ROUTES: [Route; 4] = [
    edge(17, 0, 42, 40),
    edge(18, 42, 0, 51),
    edge(33, 1, 42, 180),
    edge(34, 42, 1, 177),
];

fn village(reversed: bool) -> AuthoredVillage<'static> {
    const REVERSE: [Site; 3] = [SITES[2], SITES[1], SITES[0]];
    const BACK: [Route; 4] = [ROUTES[3], ROUTES[2], ROUTES[1], ROUTES[0]];
    const PREMISES: [Premise; 3] = [
        house(7, 46),
        house(8, 8),
        Premise {
            id: 9,
            place: 42,
            capacity: Some(1),
            usage: Use::Workshop,
        },
    ];
    let layout = Layout {
        centimetres_per_unit: NonZeroU32::new(100).unwrap(),
        sites: if reversed { &REVERSE } else { &SITES },
        premises: &PREMISES,
        plots: &[Plot {
            id: 7,
            place: 1,
            capacity: Some(46),
        }],
        routes: if reversed { &BACK } else { &ROUTES },
    };
    AuthoredVillage::import(
        layout,
        Initial::default(),
        Scenario {
            population: 100,
            crisis: false,
        },
    )
    .unwrap()
}

fn calendar(person: &Settler) -> Calendar {
    let free = match person.home {
        Home::Existing(_) => Period {
            from: 0,
            until: 8000,
        },
        Home::Plot(_) => Period {
            from: 7420,
            until: 18000,
        },
    };
    let points = if person.home == Home::Existing(8) {
        1000
    } else {
        0
    };
    Calendar {
        actor: person.account.id,
        free,
        hunger: Need {
            points,
            remainder: 0,
        },
        debt: 3,
    }
}

pub(super) fn open(gpu: &LocalGpu, width: u32, reversed: bool, cash: u32) -> Schedule {
    let map = village(reversed);
    let values = Values {
        portions: 120,
        materials: 6,
        cash,
        seconds_per_portion: 600,
        inputs_per_portion: 2,
        wage_per_second: 1,
        vacancies: 4,
        tools: 20,
    };
    let design = Design {
        seed: 0x4f12_7800_05ab_0293,
        workshop: 9,
        settings: Settings::Explicit(values),
    };
    let mut base = design.form(gpu, &map, width).unwrap();
    let mut hours = base
        .settlement
        .people
        .iter()
        .map(calendar)
        .collect::<Vec<_>>();
    if reversed {
        hours.reverse();
        base.settlement.people.rotate_left(17);
        base.profiles.rotate_right(5);
        base.openings.reverse();
    }
    let mut repeated = hours.clone();
    repeated[3] = repeated[1];
    assert_eq!(
        Schedule::open(gpu, &map, &base, &repeated, width),
        Err(Error::Reference)
    );
    Schedule::open(gpu, &map, &base, &hours, width).unwrap()
}
