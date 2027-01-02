//! Three residential sites with different access costs. No work assignment.
use super::*;
use hermeneutic_core::{
    parameters::{Design, Foundation, Settings, Values},
    production::Worker,
    resident::Need,
    routines::Period,
    shifts::Calendar,
    world_map::{Route, Scenario, authored::*},
};
use std::num::NonZeroU32;

const fn edge(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}

pub(super) fn village<'a>(
    buildings: &'a [Premise],
    people: &'a [Founder],
    crisis: bool,
) -> AuthoredVillage<'a> {
    const SITES: [Site; 4] = [
        Site { id: 0, x: 0, y: 1 },
        Site { id: 1, x: 0, y: 2 },
        Site { id: 2, x: 0, y: 3 },
        Site { id: 42, x: 4, y: 1 },
    ];
    const ROADS: [Route; 6] = [
        edge(1, 0, 42, 180),
        edge(2, 42, 0, 177),
        edge(3, 1, 42, 40),
        edge(4, 42, 1, 51),
        edge(5, 2, 42, 240),
        edge(6, 42, 2, 251),
    ];
    let layout = Layout {
        centimetres_per_unit: NonZeroU32::new(100).unwrap(),
        sites: &SITES,
        premises: buildings,
        plots: &[],
        routes: &ROADS,
    };
    AuthoredVillage::import(
        layout,
        Initial {
            people,
            ..Initial::default()
        },
        Scenario {
            population: 100,
            crisis,
        },
    )
    .unwrap()
}

fn house(id: u32) -> Premise {
    let place = match id {
        1..=12 => 0,
        13..=24 => 1,
        _ => 2,
    };
    Premise {
        id,
        place,
        usage: Use::Home { fill: true },
        capacity: Some(if id == 25 { 52 } else { 2 }),
    }
}

fn founder(home: u32) -> Founder {
    let cash = if home.is_multiple_of(2) { 500 } else { 3 };
    Founder {
        home,
        account: Worker { id: home - 1, cash },
    }
}

fn calendar(person: &Settler) -> Calendar {
    let from = match person.home {
        _ if person.account.cash > 0 => 10800,
        Home::Existing(13..=24) => 3600,
        _ => 0,
    };
    Calendar {
        actor: person.account.id,
        free: Period { from, until: 86400 },
        hunger: Need::default(),
        debt: 0,
    }
}

/// The original market seed for the household reference run.
pub fn open(gpu: &LocalGpu, width: u32) -> Market {
    seeded(gpu, width, 0x4f12_7800_05ab_0293)
}

/// Reuse the same authored market with a fresh formation seed.
pub fn seeded(gpu: &LocalGpu, width: u32, seed: u64) -> Market {
    let (houses, founders) = layout();
    let map = village(&houses, &founders, false);
    let settings = Settings::Explicit(Values {
        portions: 100,
        materials: 4096,
        cash: 1_000_000,
        seconds_per_portion: 60,
        inputs_per_portion: 1,
        wage_per_second: 1,
        vacancies: 3,
        tools: 75,
    });
    let design = Design {
        seed,
        workshop: 80,
        settings,
    };
    let base = design.form(gpu, &map, width).unwrap();
    open_books(gpu, width, &map, &base)
}

pub(super) fn layout() -> (Vec<Premise>, Vec<Founder>) {
    let founders = (1..=25).map(founder).collect::<Vec<_>>();
    let mut houses = (1..=25).map(house).collect::<Vec<_>>();
    houses.push(Premise {
        id: 80,
        place: 42,
        capacity: Some(1),
        usage: Use::Workshop,
    });
    (houses, founders)
}

pub(super) fn open_books(
    gpu: &LocalGpu,
    width: u32,
    map: &AuthoredVillage<'_>,
    base: &Foundation<'_>,
) -> Market {
    let calendars = base
        .settlement
        .people
        .iter()
        .map(calendar)
        .collect::<Vec<_>>();
    Market::open(gpu, map, base, &calendars, width).unwrap()
}
