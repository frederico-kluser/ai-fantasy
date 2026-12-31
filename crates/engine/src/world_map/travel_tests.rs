//! Recorded rows exercise the wire boundary without substituting a host solver.
use super::*;
use crate::{Call, Error, Rule};

const SCENARIO: Scenario = Scenario {
    population: 100,
    crisis: true,
};
const MAP: [u32; 22] = [
    0, 2, 0, 1, 2, 0, 0, 13, 1, 1, 13, 2, 0, 0, 1, 106, 0, 1, 1, 0, 502, 0,
];

fn generated() -> Call {
    Call::new(Rule::Geography, &[0, 0, 0, 2]).unwrap()
}

#[test]
fn given_a_frozen_map_when_decoding_then_the_same_tables_can_be_imported() {
    assert!(valid_reply(&generated(), &MAP));
    let map = GeneratedMap::decode(&MAP, SCENARIO).unwrap();
    let view = map.view();
    assert_eq!(view.places(), [0, 1]);
    assert_eq!(
        view.buildings()[1],
        Building {
            id: 1,
            place: 1,
            capacity: 13
        }
    );
    assert_eq!(
        view.routes()[1],
        Route {
            id: 1,
            from: 1,
            to: 0,
            seconds: 502
        }
    );
    assert_eq!(
        WorldMap::import(view.places(), view.buildings(), view.routes(), SCENARIO),
        Ok(view)
    );
}

#[test]
fn given_a_damaged_map_when_validating_then_reject_truncation_and_bad_references() {
    let mut unknown = MAP;
    unknown[14] = 2;
    let mut duplicate = MAP;
    duplicate[17] = 0;
    let mut count = MAP;
    count[4] = u32::MAX;
    assert!(!valid_reply(&generated(), &MAP[..21]));
    assert!(!valid_reply(&generated(), &unknown));
    assert!(!valid_reply(&generated(), &duplicate));
    assert!(!valid_reply(&generated(), &count));
}

fn journey() -> Call {
    Call::new(
        Rule::Geography,
        &[
            1, 0, 2, 10, 0, 3, 3, 17, 0, 2, 25, 0, 9, 0, 1, 7, 0, 0, 1, 2, 5, 0,
        ],
    )
    .unwrap()
}

#[test]
fn given_sparse_place_ids_when_encoding_then_only_endpoints_use_dense_slots() {
    let routes = [Route {
        id: 4,
        from: u32::MAX,
        to: 0,
        seconds: 0x1_0000_0002,
    }];
    let map = WorldMap::import(&[0, u32::MAX], &[], &routes, SCENARIO).unwrap();
    let call = map.request([u32::MAX, 0], 0x3_0000_0004).unwrap();
    assert_eq!(&call.fields[2..], [1, 1, 0, 4, 3, 2, 1, 4, 1, 0, 2, 1]);
    assert_eq!(
        map.request([0, 1], 0).unwrap_err(),
        RouteError::UnknownPlace(1)
    );
    assert_eq!(map.routes(), routes);
}

#[test]
fn given_too_many_sites_when_encoding_then_no_partial_request_is_sent() {
    let places = std::array::from_fn::<_, 17, _>(|i| i as u32);
    let map = WorldMap::import(&places, &[], &[], SCENARIO).unwrap();
    assert_eq!(
        map.request([0, 1], 0).unwrap_err(),
        RouteError::Transport(Error::Shape)
    );
}

#[test]
fn given_a_broken_path_when_validating_then_reject_unlinked_or_stale_edges() {
    assert!(valid_reply(&journey(), &[1, 10, 0, 22, 0, 9, 0]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 22, 0, 9]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 22, 0, 0, 9]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 22, 0, 9, 1]));
    assert!(!valid_reply(&journey(), &[1, 11, 0, 22, 0, 9, 0]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 9, 0, 9, 0]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 22]));
}

#[test]
fn given_a_late_trip_when_recording_then_the_clock_gets_the_full_deadline() {
    let trip = Itinerary {
        from: 9,
        to: 0,
        departure: 10,
        arrival: u64::MAX,
        routes: vec![7],
    };
    let event = trip.event(91, 42);
    assert_eq!((event.id, event.actor, event.resource), (91, 42, 0));
    assert_eq!((event.start, event.due), (10, u64::MAX));
}

fn changed(index: usize, word: u32) -> [u32; 22] {
    let mut map = MAP;
    map[index] = word;
    map
}

#[test]
fn given_generated_buildings_when_checked_then_capacity_is_eight_to_fifteen() {
    assert!(valid_reply(&generated(), &changed(7, 8)));
    assert!(valid_reply(&generated(), &changed(10, 15)));
    assert!(!valid_reply(&generated(), &changed(7, 7)));
    assert!(!valid_reply(&generated(), &changed(10, 16)));
}

#[test]
fn given_generated_edges_when_checked_then_both_durations_fit_the_generator() {
    assert!(valid_reply(&generated(), &changed(15, 30)));
    assert!(valid_reply(&generated(), &changed(20, 541)));
    assert!(!valid_reply(&generated(), &changed(15, 29)));
    assert!(!valid_reply(&generated(), &changed(20, 542)));
    assert!(!valid_reply(&generated(), &changed(16, 1)));
    assert!(!valid_reply(&generated(), &changed(21, 1)));
}

#[test]
fn given_a_repeated_outward_edge_when_checked_then_require_the_return_edge() {
    let mut map = MAP;
    map[18..20].copy_from_slice(&[0, 1]);
    assert!(!valid_reply(&generated(), &map));
}

#[test]
fn given_a_generated_pair_when_checked_then_require_an_earlier_parent() {
    let call = Call::new(Rule::Geography, &[0, 0, 0, 3]).unwrap();
    let mut map = [
        0, 3, 0, 1, 2, 3, 0, 0, 13, 1, 1, 13, 2, 2, 8, 4, 0, 0, 1, 106, 0, 1, 1, 0, 502, 0, 2, 1,
        2, 30, 0, 3, 2, 1, 541, 0,
    ];
    assert!(valid_reply(&call, &map));
    map[17] = 2;
    map[23] = 2;
    assert!(!valid_reply(&call, &map));
}

#[test]
fn given_a_linked_path_when_the_deadline_differs_then_reject_the_reply() {
    assert!(!valid_reply(&journey(), &[1, 10, 0, 11, 0, 9, 0]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 23, 0, 9, 0]));
    assert!(!valid_reply(&journey(), &[1, 10, 0, 22, 1, 9, 0]));
    // The host verifies only the selected edges. It cannot choose the cheaper trip.
    assert!(valid_reply(&journey(), &[1, 10, 0, 35, 0, 17]));
}

fn imported(start: u64, endpoints: [u32; 2]) -> Call {
    let edges = [
        Route {
            id: 8,
            from: 9,
            to: 15,
            seconds: u64::MAX,
        },
        Route {
            id: 7,
            from: 15,
            to: 1,
            seconds: 2,
        },
        Route {
            id: 6,
            from: 1,
            to: 9,
            seconds: 1,
        },
    ];
    WorldMap::import(&[1, 9, 15], &[], &edges, SCENARIO)
        .unwrap()
        .request(endpoints, start)
        .unwrap()
}

#[test]
fn given_imported_costs_when_checked_then_accept_the_full_positive_u64_range() {
    let max = u32::MAX;
    assert!(valid_reply(&imported(0, [9, 15]), &[1, 0, 0, max, max, 8]));
    assert!(valid_reply(
        &imported(max.into(), [1, 9]),
        &[1, max, 0, 0, 1, 6]
    ));
    assert!(valid_reply(
        &imported(u64::MAX, [9, 9]),
        &[1, max, max, max, max]
    ));
}

#[test]
fn given_a_cost_that_wraps_to_one_when_checked_then_reject_the_false_deadline() {
    assert!(!valid_reply(&imported(0, [9, 1]), &[1, 0, 0, 1, 0, 8, 7]));
    assert!(!valid_reply(&imported(1, [9, 15]), &[1, 1, 0, 2, 0, 8]));
}
