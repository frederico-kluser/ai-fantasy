//! Frozen structural receipts. No domain solver runs on the host.
use super::*;
use crate::{Call, Error, Rule};

const SUPPLY: FoodSupply = FoodSupply {
    place: 99,
    portions: 60,
};
const START: Scenario = Scenario {
    population: 100,
    crisis: true,
};
const CRISIS: [u32; 19] = [
    2, 100, 1, 0, 60, 1, 0, 60, 0, 40, 2, 4, 0, 50, 50, 8, 50, 50, 10,
];
const HOUSES: [Building; 2] = [
    Building {
        id: 8,
        place: 11,
        capacity: 50,
    },
    Building {
        id: 4,
        place: 99,
        capacity: 50,
    },
];
const PATHS: [Route; 2] = [
    Route {
        id: 17,
        from: 99,
        to: 11,
        seconds: 0x1_0000_0005,
    },
    Route {
        id: 2,
        from: 11,
        to: 99,
        seconds: 5,
    },
];

fn request() -> Call {
    WorldMap::import(&[99, 11], &HOUSES, &PATHS, START)
        .unwrap()
        .occupation_request(SUPPLY)
        .unwrap()
}

#[test]
fn given_a_food_crisis_when_decoded_then_keep_the_shortage_and_both_households() {
    assert!(valid_reply(&request(), &CRISIS));
    let state = Occupation::decode(&CRISIS, SUPPLY).unwrap();
    assert_eq!(state.readiness, Readiness::Crisis);
    assert!(state.is_ready());
    assert_eq!((state.supply, state.scenario), (SUPPLY, START));
    assert_eq!(
        (state.distributed, state.remaining, state.shortage),
        (60, 0, 40)
    );
    assert_eq!(
        state.homes,
        [
            Residence {
                building: 4,
                first: 0,
                count: 50,
                portions: 50
            },
            Residence {
                building: 8,
                first: 50,
                count: 50,
                portions: 10
            },
        ]
    );
}

#[test]
fn given_sparse_ids_when_packing_then_only_place_references_change() {
    let map = WorldMap::import(&[99, 11], &HOUSES, &PATHS, START).unwrap();
    assert_eq!(
        &map.occupation_request(SUPPLY).unwrap().fields[2..],
        [
            2, 100, 1, 0, 60, 2, 2, 17, 0, 1, 5, 1, 2, 1, 0, 5, 0, 2, 8, 1, 50, 4, 0, 50
        ]
    );
    assert_eq!(map.routes(), PATHS);
    assert_eq!(map.buildings(), HOUSES);
    assert_eq!(map.scenario(), START);
    let other = FoodSupply {
        place: 12,
        ..SUPPLY
    };
    assert_eq!(
        map.occupation_request(other),
        Err(RouteError::UnknownPlace(12))
    );
}

#[test]
fn given_seventeen_buildings_when_packing_then_refuse_before_submission() {
    let houses = std::array::from_fn::<_, 17, _>(|i| Building {
        id: i as u32,
        ..HOUSES[0]
    });
    let map = WorldMap::import(&[99, 11], &houses, &[], START).unwrap();
    assert_eq!(
        map.occupation_request(SUPPLY),
        Err(RouteError::Transport(Error::Shape))
    );
}

fn changed(index: usize, value: u32) -> [u32; 19] {
    let mut words = CRISIS;
    words[index] = value;
    words
}

#[test]
fn given_a_malformed_response_when_checking_then_reject_the_entire_occupation() {
    let call = request();
    assert!(!valid_reply(&call, &CRISIS[..18]));
    assert!(!valid_reply(&call, &changed(1, 99)));
    assert!(!valid_reply(&call, &changed(2, 0)));
    assert!(!valid_reply(&call, &changed(3, 1)));
    assert!(!valid_reply(&call, &changed(4, 59)));
    assert!(!valid_reply(&call, &changed(5, 0)));
    assert!(!valid_reply(&call, &changed(6, 1)));
    assert!(!valid_reply(&call, &changed(10, u32::MAX)));
}

#[test]
fn given_altered_balances_when_checking_then_reject_wrong_totals_or_duplicated_food() {
    let call = request();
    assert!(!valid_reply(&call, &changed(7, 59)));
    assert!(!valid_reply(&call, &changed(8, 1)));
    assert!(!valid_reply(&call, &changed(9, 39)));
    assert!(!valid_reply(&call, &changed(18, 11)));
    assert!(!valid_reply(&call, &changed(14, 51)));
}

#[test]
fn given_altered_residences_when_checking_then_reject_overbooking_overlap_and_aliases() {
    let call = request();
    assert!(!valid_reply(&call, &changed(11, 3)));
    assert!(!valid_reply(&call, &changed(15, 4)));
    assert!(!valid_reply(&call, &changed(16, 49)));
    assert!(!valid_reply(&call, &changed(17, 49)));
    let over = [
        2, 100, 1, 0, 60, 1, 0, 60, 0, 40, 2, 4, 0, 51, 51, 8, 51, 49, 9,
    ];
    assert!(!valid_reply(&call, &over));
}

#[test]
fn given_blocked_access_when_decoding_then_no_residents_or_servings_can_be_published() {
    let map = WorldMap::import(&[99, 11], &HOUSES, &PATHS[..1], START).unwrap();
    let call = map.occupation_request(SUPPLY).unwrap();
    let blocked = [2, 100, 1, 0, 60, 3, 50, 0, 60, 40, 0];
    assert!(valid_reply(&call, &blocked));
    let state = Occupation::decode(&blocked, SUPPLY).unwrap();
    assert_eq!(state.readiness, Readiness::Access { missing: 50 });
    assert!(!state.is_ready());
    assert!(state.homes.is_empty());
    assert!(!valid_reply(
        &call,
        &[2, 100, 1, 0, 60, 3, 50, 0, 60, 40, 1, 4, 0, 50, 0]
    ));
    assert!(!valid_reply(
        &call,
        &[2, 100, 1, 0, 60, 3, 50, 50, 10, 40, 0]
    ));
    assert!(!valid_reply(&call, &[2, 100, 1, 0, 60, 3, 0, 0, 60, 40, 0]));
}

#[test]
fn given_too_few_beds_when_decoding_then_the_full_population_and_missing_count_survive() {
    let map = WorldMap::import(&[99], &HOUSES[1..], &[], START).unwrap();
    let call = map.occupation_request(SUPPLY).unwrap();
    let words = [2, 100, 1, 0, 60, 2, 50, 0, 60, 40, 0];
    assert!(valid_reply(&call, &words));
    let state = Occupation::decode(&words, SUPPLY).unwrap();
    assert_eq!(state.scenario, START);
    assert_eq!(state.readiness, Readiness::Housing { missing: 50 });
    assert_eq!(state.remaining, 60);
    assert!(state.homes.is_empty());
}

#[test]
fn given_a_scenario_mismatch_when_decoding_then_keep_all_stock_at_source() {
    let stable = Scenario {
        crisis: false,
        ..START
    };
    let a = WorldMap::import(&[99, 11], &HOUSES, &PATHS, stable).unwrap();
    let b = WorldMap::import(&[99, 11], &HOUSES, &PATHS, START).unwrap();
    let plenty = FoodSupply {
        portions: 101,
        ..SUPPLY
    };
    let food = [2, 100, 0, 0, 60, 4, 0, 0, 60, 40, 0];
    let surplus = [2, 100, 1, 0, 101, 5, 0, 0, 101, 0, 0];
    assert!(valid_reply(&a.occupation_request(SUPPLY).unwrap(), &food));
    assert!(valid_reply(
        &b.occupation_request(plenty).unwrap(),
        &surplus
    ));
    assert_eq!(
        Occupation::decode(&food, SUPPLY).unwrap().readiness,
        Readiness::Food
    );
    assert_eq!(
        Occupation::decode(&surplus, plenty).unwrap().readiness,
        Readiness::NoCrisis
    );
}

#[test]
fn given_maximum_population_when_validating_then_preserve_the_last_range_without_wrap() {
    let max = u32::MAX;
    let call = Call::new(
        Rule::Geography,
        &[2, max, 0, 0, max, 1, 0, 2, 0, 0, 1, max, 0, max],
    )
    .unwrap();
    let full = [
        2,
        max,
        0,
        0,
        max,
        0,
        0,
        max,
        0,
        0,
        2,
        0,
        0,
        1,
        1,
        max,
        1,
        max - 1,
        max - 1,
    ];
    assert!(valid_reply(&call, &full));
    let mut wrap = full;
    wrap[17] = max;
    assert!(!valid_reply(&call, &wrap));
}

#[test]
fn given_an_underfilled_first_home_when_totals_match_then_reject_the_reply() {
    let input = [2, 6, 0, 0, 6, 1, 0, 2, 1, 0, 5, 2, 0, 5];
    let call = Call::new(Rule::Geography, &input).unwrap();
    let values = [2, 6, 0, 0, 6, 0, 0, 6, 0, 0, 2, 1, 0, 1, 1, 2, 1, 5, 5];
    assert!(!valid_reply(&call, &values));
}

#[test]
fn given_an_underfilled_last_home_when_the_population_fits_then_keep_the_reply() {
    let input = [2, 6, 0, 0, 6, 1, 0, 2, 1, 0, 5, 2, 0, 5];
    let call = Call::new(Rule::Geography, &input).unwrap();
    let values = [2, 6, 0, 0, 6, 0, 0, 6, 0, 0, 2, 1, 0, 5, 5, 2, 5, 1, 1];
    assert!(valid_reply(&call, &values));
}

#[test]
fn given_authored_homes_when_requesting_anonymous_occupation_then_refuse_to_drop_constraints() {
    use super::authored::{AuthoredVillage, Initial, Layout, Site};
    let layout = Layout {
        sites: &[Site { id: 99, x: 0, y: 0 }],
        centimetres_per_unit: std::num::NonZeroU32::MIN,
        premises: &[],
        routes: &[],
        plots: &[],
    };
    let village = AuthoredVillage::import(layout, Initial::default(), START).unwrap();
    assert!(matches!(
        village.map().occupation_request(SUPPLY),
        Err(RouteError::Transport(Error::Shape))
    ));
}
