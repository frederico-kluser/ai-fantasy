//! UNI-01 structural cases through the public import API.
use hermeneutic_core::{
    production::Worker,
    world_map::{Building, ImportError, Route, Scenario, authored::*},
};
use std::num::NonZeroU32;

const START: Scenario = Scenario {
    population: 100,
    crisis: true,
};
const HOUSE: Premise = Premise {
    id: 0,
    place: 42,
    capacity: Some(2),
    usage: Use::Home { fill: false },
};
const PLOT: Plot = Plot {
    id: 5,
    place: 0,
    capacity: Some(98),
};
const WALK: Route = Route {
    id: 9,
    from: 42,
    to: 0,
    seconds: 30,
};
const OWNER: Founder = Founder {
    account: Worker { id: 90, cash: 35 },
    home: 0,
};
const GUEST: Founder = Founder {
    account: Worker { id: 0, cash: 0 },
    home: 0,
};
const TOOL: Asset = Asset {
    id: 9,
    kind: 2,
    owner: 90,
    quantity: NonZeroU32::MIN,
};
const TIE: Bond = Bond {
    id: 3,
    from: 90,
    to: 0,
    kind: 1,
};
const JOB: Post = Post {
    id: 8,
    building: 8,
    role: 3,
    holder: Some(90),
};

fn layout() -> Layout<'static> {
    Layout {
        centimetres_per_unit: NonZeroU32::new(100).unwrap(),
        sites: &[
            Site {
                id: 42,
                x: -3,
                y: 40,
            },
            Site {
                id: 0,
                x: 8,
                y: -17,
            },
        ],
        premises: &[
            Premise {
                id: 8,
                place: 0,
                usage: Use::Workshop,
                ..HOUSE
            },
            HOUSE,
            Premise {
                id: 1,
                place: 0,
                usage: Use::Market,
                ..HOUSE
            },
        ],
        plots: &[PLOT],
        routes: &[
            WALK,
            Route {
                id: 1,
                from: 0,
                to: 42,
                seconds: 1 << 32,
            },
        ],
    }
}

fn initial() -> Initial<'static> {
    Initial {
        people: &[OWNER, GUEST],
        bonds: &[TIE],
        assets: &[TOOL],
        posts: &[
            JOB,
            Post {
                id: 0,
                building: 1,
                holder: None,
                ..JOB
            },
        ],
    }
}

fn failure(map: Layout<'_>, start: Initial<'_>) -> VillageError {
    AuthoredVillage::import(map, start, START).unwrap_err()
}

#[test]
fn given_a_partial_map_when_imported_then_plots_are_not_existing_buildings() {
    let plan = layout();
    let village = AuthoredVillage::import(plan, initial(), START).unwrap();
    let map = village.map();
    assert_eq!(village.layout(), plan);
    assert!(std::ptr::eq(village.layout().sites, plan.sites));
    assert_eq!(map.places(), [42, 0]);
    assert_eq!(
        map.buildings(),
        [
            Building {
                id: 8,
                place: 0,
                capacity: 2
            },
            Building {
                id: 0,
                place: 42,
                capacity: 2
            },
            Building {
                id: 1,
                place: 0,
                capacity: 2
            },
        ]
    );
    assert!(std::ptr::eq(map.routes(), plan.routes));
    assert_eq!(map.routes()[1].seconds, 1 << 32);
    assert_eq!(map.scenario(), START);
}

#[test]
fn given_fixed_inputs_when_imported_then_people_and_rights_remain_borrowed() {
    let start = initial();
    let village = AuthoredVillage::import(layout(), start, START).unwrap();
    assert_eq!(village.initial(), start);
    assert!(std::ptr::eq(village.initial().people, start.people));
    assert!(std::ptr::eq(village.initial().bonds, start.bonds));
    assert!(std::ptr::eq(village.initial().assets, start.assets));
    assert!(std::ptr::eq(village.initial().posts, start.posts));
}

#[test]
fn given_an_unknown_capacity_when_imported_then_the_premise_is_identified() {
    let plan = Layout {
        premises: &[Premise {
            capacity: None,
            ..HOUSE
        }],
        ..layout()
    };
    assert_eq!(
        failure(plan, initial()),
        VillageError::UnknownCapacity(Table::Building, 0)
    );
}

#[test]
fn given_zero_capacity_when_imported_then_the_population_request_is_preserved() {
    let plan = Layout {
        premises: &[Premise {
            capacity: Some(0),
            ..HOUSE
        }],
        ..layout()
    };
    let village = AuthoredVillage::import(plan, Initial::default(), START).unwrap();
    assert_eq!(village.map().buildings()[0].capacity, 0);
    assert_eq!(village.map().scenario(), START);
}

#[test]
fn given_two_owners_when_imported_then_the_conflicting_asset_is_identified() {
    let start = Initial {
        assets: &[TOOL, Asset { owner: 0, ..TOOL }],
        ..initial()
    };
    assert_eq!(failure(layout(), start), VillageError::OwnershipConflict(9));
}

#[test]
fn given_a_repeated_person_when_imported_then_the_id_is_reported() {
    let start = Initial {
        people: &[OWNER, OWNER],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Duplicate(Table::Person, 90)
    );
}

#[test]
fn given_a_market_as_a_home_when_imported_then_the_wrong_use_is_reported() {
    let start = Initial {
        people: &[Founder { home: 1, ..OWNER }, GUEST],
        ..initial()
    };
    assert_eq!(failure(layout(), start), VillageError::NotHome(1));
}

#[test]
fn given_an_invalid_road_when_imported_then_the_map_diagnostic_is_preserved() {
    let plan = Layout {
        routes: &[Route { seconds: 0, ..WALK }],
        ..layout()
    };
    assert_eq!(
        failure(plan, initial()),
        VillageError::Map(ImportError::InvalidDuration(9))
    );
}

#[test]
fn given_a_plot_without_capacity_when_imported_then_the_plot_is_named() {
    let plan = Layout {
        plots: &[Plot {
            capacity: None,
            ..PLOT
        }],
        ..layout()
    };
    assert_eq!(
        failure(plan, initial()),
        VillageError::UnknownCapacity(Table::Plot, 5)
    );
}

#[test]
fn given_a_plot_without_a_site_when_imported_then_the_missing_place_is_named() {
    let plan = Layout {
        plots: &[Plot {
            place: u32::MAX,
            ..PLOT
        }],
        ..layout()
    };
    assert_eq!(
        failure(plan, initial()),
        VillageError::Missing(Table::Place, u32::MAX)
    );
}

#[test]
fn given_an_unknown_home_when_imported_then_the_missing_building_is_named() {
    let start = Initial {
        people: &[Founder { home: 34, ..OWNER }, GUEST],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Missing(Table::Building, 34)
    );
}

#[test]
fn given_an_unknown_holder_when_imported_then_the_missing_resident_is_named() {
    let start = Initial {
        posts: &[Post {
            holder: Some(17),
            ..JOB
        }],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Missing(Table::Person, 17)
    );
}

#[test]
fn given_an_unknown_owner_when_imported_then_the_missing_resident_is_named() {
    let start = Initial {
        assets: &[Asset { owner: 21, ..TOOL }],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Missing(Table::Person, 21)
    );
}

#[test]
fn given_a_repeated_lot_when_imported_then_the_same_owner_cannot_duplicate_it() {
    let start = Initial {
        assets: &[TOOL, TOOL],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Duplicate(Table::Asset, 9)
    );
}

#[test]
fn given_an_unknown_relative_when_imported_then_the_missing_resident_is_named() {
    let start = Initial {
        bonds: &[Bond { to: 78, ..TIE }],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Missing(Table::Person, 78)
    );
}

#[test]
fn given_a_repeated_bond_when_imported_then_the_relationship_id_is_reported() {
    let start = Initial {
        bonds: &[TIE, TIE],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Duplicate(Table::Bond, 3)
    );
}

#[test]
fn given_a_repeated_post_when_imported_then_the_position_id_is_reported() {
    let start = Initial {
        posts: &[JOB, JOB],
        ..initial()
    };
    assert_eq!(
        failure(layout(), start),
        VillageError::Duplicate(Table::Post, 8)
    );
}

#[test]
fn given_a_repeated_plot_when_imported_then_the_lot_id_is_reported() {
    let plan = Layout {
        plots: &[PLOT, PLOT],
        ..layout()
    };
    assert_eq!(
        failure(plan, initial()),
        VillageError::Duplicate(Table::Plot, 5)
    );
}

#[test]
fn given_private_village_data_when_debugging_then_omit_the_source_tables() {
    let start = initial();
    let village = AuthoredVillage::import(layout(), start, START).unwrap();
    assert_eq!(format!("{start:?}"), "Initial { .. }");
    assert_eq!(format!("{village:?}"), "AuthoredVillage { .. }");
}
