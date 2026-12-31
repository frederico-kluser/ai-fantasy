//! MAP-01 tests using the same API as a game importing its own geography.
use hermeneutic_core::world_map::{Building, ImportError, Route, Scenario, WorldMap};

const PLACES: [u32; 3] = [41, 0, 17];
const HOME: Building = Building {
    id: 41,
    place: 17,
    capacity: 2,
};
const WALK: Route = Route {
    id: 8,
    from: 17,
    to: 41,
    seconds: 90,
};
const START: Scenario = Scenario {
    population: 100,
    crisis: false,
};

#[test]
fn given_sparse_ids_when_imported_then_source_order_and_travel_times_are_borrowed() {
    let places = PLACES;
    let buildings = [HOME];
    let back = Route {
        id: 3,
        from: 41,
        to: 17,
        seconds: 4_294_967_296,
    };
    let routes = [WALK, back];
    let map = WorldMap::import(&places, &buildings, &routes, START).unwrap();

    assert!(std::ptr::eq(map.places(), places.as_slice()));
    assert!(std::ptr::eq(map.buildings(), buildings.as_slice()));
    assert!(std::ptr::eq(map.routes(), routes.as_slice()));
    assert_eq!(map.places(), PLACES);
    assert_eq!(map.buildings(), [HOME]);
    assert_eq!(map.routes(), [WALK, back]);
    assert_eq!(map.scenario(), START);
}

#[test]
fn given_a_duplicate_place_when_imported_then_the_repeated_id_is_reported() {
    let result = WorldMap::import(&[17, 0, 17], &[], &[], START);
    assert_eq!(result.unwrap_err(), ImportError::DuplicatePlace(17));
}

#[test]
fn given_two_buildings_with_one_id_when_imported_then_the_id_is_reported() {
    let buildings = [HOME, Building { place: 0, ..HOME }];
    let result = WorldMap::import(&PLACES, &buildings, &[], START);
    assert_eq!(result.unwrap_err(), ImportError::DuplicateBuilding(41));
}

#[test]
fn given_two_routes_with_one_id_when_imported_then_the_id_is_reported() {
    let routes = [WALK, Route { to: 0, ..WALK }];
    let result = WorldMap::import(&PLACES, &[], &routes, START);
    assert_eq!(result.unwrap_err(), ImportError::DuplicateRoute(8));
}

#[test]
fn given_an_unknown_building_site_when_imported_then_both_ids_are_reported() {
    let result = WorldMap::import(&[41, 0], &[HOME], &[], START);
    assert_eq!(
        result.unwrap_err(),
        ImportError::UnknownSite {
            building: 41,
            place: 17
        },
    );
}

#[test]
fn given_an_unknown_origin_when_imported_then_both_ids_are_reported() {
    let result = WorldMap::import(&[41, 0], &[], &[WALK], START);
    assert_eq!(
        result.unwrap_err(),
        ImportError::UnknownOrigin {
            route: 8,
            place: 17
        },
    );
}

#[test]
fn given_an_unknown_destination_when_imported_then_both_ids_are_reported() {
    let result = WorldMap::import(&[17, 0], &[], &[WALK], START);
    assert_eq!(
        result.unwrap_err(),
        ImportError::UnknownDestination {
            route: 8,
            place: 41
        },
    );
}

#[test]
fn given_a_zero_duration_when_imported_then_the_route_is_reported() {
    let routes = [Route { seconds: 0, ..WALK }];
    let result = WorldMap::import(&PLACES, &[], &routes, START);
    assert_eq!(result.unwrap_err(), ImportError::InvalidDuration(8));
}

#[test]
fn given_a_housing_shortage_when_importing_a_crisis_then_the_request_survives_intact() {
    let crisis = Scenario {
        population: 100,
        crisis: true,
    };
    let map = WorldMap::import(&[17], &[HOME], &[], crisis).unwrap();
    assert_eq!(map.scenario(), crisis);
    assert_eq!(map.buildings()[0].capacity, 2);
}
