//! Recorded wire projections only. Actual meal choices run in check_planning.
use super::*;

const TRIP: [u32; 17] = [1, 7, 100, 1, 1500, 0, 0, 500, 42, 8, 5, 1, 130, 1, 0, 0, 0];
const WALK: [u32; 15] = [1, 7, 100, 1, 1500, 0, 42, 8, 5, 1, 130, 1, 1, 0, 0];
const DOOR: [u32; 17] = [
    2, 7, 130, 1, 1502, 300, 0, 500, 42, 8, 5, 1, 130, 1, 7, 1, 0,
];
const SEEK: [u32; 15] = [2, 7, 130, 1, 1502, 300, 5, 8, 5, 1, 130, 1, 4, 0, 1];

fn decode(words: &[u32], trip: Option<Itinerary>) -> Result<MealPlan, Error> {
    let hunger = Need {
        points: words[4],
        remainder: words[5],
    };
    let at = u64::from(words[2]) | (u64::from(words[3]) << 32);
    let person = crate::resident::wire::sample(words[1], at, hunger, &[]);
    MealPlan::read(words, trip, &person)
}

fn call(fields: &[u32]) -> Call {
    Call::new(Rule::Planning, fields).unwrap()
}

#[test]
fn given_two_ranges_when_replied_then_check_owner_site_and_allocated_portion() {
    let query = call(&[0, 7, 10, 2, 1, 42, 0, 5, 5, 8, 5, 5, 5, 2]);
    assert!(valid_reply(&query, &[0, 7, 8, 5, 0]));
    assert!(!valid_reply(&query, &[0, 7, 8, 5, 1]));
    assert!(!valid_reply(&query, &[0, 7, 1, 42, 1]));
    assert!(!valid_reply(&query, &[0, 7, 8, 42, 0]));
    assert!(!valid_reply(&query, &[0, 9, 8, 5, 0]));
}

#[test]
fn given_a_walk_when_decoded_then_preserve_the_device_itinerary() {
    assert!(valid_reply(&call(&TRIP), &WALK));
    let trip = Itinerary {
        from: 42,
        to: 5,
        departure: 0x1_0000_0064,
        arrival: 0x1_0000_0082,
        routes: vec![9, 0],
    };
    let decision = decode(&WALK, Some(trip.clone())).unwrap();
    assert_eq!(decision.intent(), Intent::WalkHome);
    assert_eq!(decision.walk(), Some(&trip));
    assert_eq!(decision.at(), trip.departure);
    assert_eq!(
        (decision.actor(), decision.place(), decision.home()),
        (7, 42, 5)
    );
}

#[test]
fn given_a_door_when_replanning_then_reject_a_changed_need_or_another_walk() {
    let query = call(&DOOR);
    assert!(valid_reply(&query, &SEEK));
    let mut wrong = SEEK;
    wrong[5] = 0;
    assert!(!valid_reply(&query, &wrong));
    wrong = SEEK;
    wrong[12] = 1;
    assert!(!valid_reply(&query, &wrong));
    let decision = decode(&SEEK, None).unwrap();
    assert!(decision.locked());
    assert!(decision.has_portion());
    assert_eq!(decision.walk(), None);
    assert_eq!(
        decision.hunger(),
        Need {
            points: 1502,
            remainder: 300
        }
    );
}

#[test]
fn given_a_recalled_contact_when_checking_a_target_then_bind_recognition_and_recipient() {
    let mut words = TRIP.to_vec();
    words[16] = 1;
    words.extend([7, 1, 0, 9, 6000, 10000, 100, 1]);
    let mut ask = WALK;
    ask[12] = 3;
    assert!(valid_reply(&call(&words), &ask));
    assert_eq!(
        decode(&ask, None).unwrap().intent(),
        Intent::AskForFood { person: 0 }
    );
    words[18] = 0;
    assert!(!valid_reply(&call(&words), &ask));
    words[18] = 1;
    words[17] = 8;
    assert!(!valid_reply(&call(&words), &ask));
}

#[test]
fn given_a_truncated_table_when_validating_then_publish_nothing() {
    assert!(!valid_reply(&call(&TRIP[..16]), &WALK));
    assert!(!valid_reply(&call(&TRIP), &WALK[..14]));
    assert!(!valid_reply(&call(&[0, 7, 10, 1, 8, 5]), &[0, 7, 8, 5, 1]));
}

#[test]
fn given_a_foreign_attempt_when_replied_then_reject_the_observation() {
    let mut words = DOOR;
    words[14] = 8;
    assert!(!valid_reply(&call(&words), &SEEK));
}

#[test]
fn given_an_opening_when_requested_then_reject_the_absent_emotion() {
    let person = Resident::new(7, 0, Default::default());
    assert!(matches!(Snapshot::capture(&person), Err(Error::Shape)));
}

fn allocation() -> Occupation {
    use crate::world_map::{FoodSupply, Readiness, Residence, Scenario};
    Occupation {
        scenario: Scenario {
            population: 6,
            crisis: false,
        },
        supply: FoodSupply {
            place: 5,
            portions: 6,
        },
        readiness: Readiness::Ready,
        distributed: 6,
        shortage: 0,
        remaining: 0,
        homes: vec![
            Residence {
                building: 1,
                first: 0,
                count: 5,
                portions: 5,
            },
            Residence {
                building: 8,
                first: 5,
                count: 1,
                portions: 1,
            },
        ],
    }
}

fn residence(occupation: &Occupation) -> MealContext<'_> {
    use crate::world_map::Building;
    const HOUSES: [Building; 2] = [
        Building {
            id: 8,
            place: 5,
            capacity: 5,
        },
        Building {
            id: 1,
            place: 5,
            capacity: 5,
        },
    ];
    let map = WorldMap::import(&[5], &HOUSES, &[], occupation.scenario).unwrap();
    MealContext {
        map,
        occupation,
        place: 5,
    }
}

#[test]
fn given_a_ready_allocation_when_packing_then_pass_both_ranges_intact() {
    let occupation = allocation();
    let request = residence(&occupation).homes(5).unwrap();
    assert_eq!(request, call(&[0, 5, 6, 2, 1, 5, 0, 5, 5, 8, 5, 5, 1, 1]));
}

#[test]
fn given_an_underfilled_nonfinal_home_when_packing_then_reject_the_receipt() {
    let mut occupation = allocation();
    occupation.homes[0].count = 1;
    occupation.homes[0].portions = 1;
    occupation.homes[1].first = 1;
    occupation.homes[1].count = 5;
    occupation.homes[1].portions = 5;
    assert_eq!(
        residence(&occupation).homes(5),
        Err(RouteError::Transport(Error::Shape))
    );
}

fn snapshot() -> Snapshot<'static> {
    Snapshot {
        actor: 7,
        at: 0x1_0000_0064,
        hunger: Need {
            points: 1500,
            remainder: 0,
        },
        sociability: 0,
        fear: 500,
        memories: &[],
    }
}

#[test]
fn given_a_known_zero_and_unknown_source_when_serialized_then_keep_the_difference() {
    let contact = Perception {
        id: 8,
        recipient: 7,
        source: Some(0),
        subject: 5,
        signal: crate::resident::Signal::Gain,
        importance: 6000,
        fidelity: 10000,
        at: 0x1_0000_0064,
    };
    let private = [
        contact,
        Perception {
            id: 9,
            source: None,
            ..contact
        },
    ];
    let person = Snapshot {
        sociability: -5,
        memories: &private,
        ..snapshot()
    };
    let home = Home::read(&[0, 7, 8, 5, 1]).unwrap();
    let query = home
        .request(person, 42, 0x1_0000_0082, Observation::Initial)
        .unwrap();
    let mut expected = TRIP.to_vec();
    expected[6] = (-5i32) as u32;
    expected[16] = 2;
    expected.extend([7, 1, 0, 9, 6000, 10000, 100, 1]);
    expected.extend([7, 0, 0, 9, 6000, 10000, 100, 1]);
    assert_eq!(query, call(&expected));
}

#[test]
fn given_a_walk_when_reporting_the_lock_then_send_the_latest_hunger_and_prior_actor() {
    let trip = Itinerary {
        from: 42,
        to: 5,
        departure: 0x1_0000_0064,
        arrival: 0x1_0000_0082,
        routes: vec![9, 0],
    };
    let plan = decode(&WALK, Some(trip)).unwrap();
    let latest = Snapshot {
        at: 0x1_0000_0082,
        hunger: Need {
            points: 1502,
            remainder: 300,
        },
        ..snapshot()
    };
    let query = plan
        .home
        .request(
            latest,
            plan.place(),
            0x1_0000_0082,
            Observation::Door(&plan),
        )
        .unwrap();
    assert_eq!(query, call(&DOOR));
}

#[test]
fn given_a_portion_here_when_eating_then_only_a_matching_home_can_be_echoed() {
    let query = call(&[1, 7, 100, 1, 1500, 0, 0, 500, 5, 8, 5, 1, 100, 1, 0, 0, 0]);
    let result = [1, 7, 100, 1, 1500, 0, 5, 8, 5, 1, 100, 1, 2, 0, 0];
    assert!(valid_reply(&query, &result));
    assert_eq!(decode(&result, None).unwrap().intent(), Intent::EatAtHome);
    assert!(!valid_reply(&call(&TRIP), &result));
}

#[test]
fn given_wait_when_reading_then_reject_a_target_or_unknown_intent() {
    let mut result = WALK;
    result[12] = 0;
    assert_eq!(decode(&result, None).unwrap().intent(), Intent::Wait);
    result[13] = 1;
    assert!(!valid_reply(&call(&TRIP), &result));
    result[12] = 99;
    assert_eq!(decode(&result, None), Err(Error::Reply));
}

#[test]
fn given_a_short_response_when_reading_then_refuse_without_a_prefix() {
    assert_eq!(decode(&WALK[..14], None), Err(Error::Reply));
    assert_eq!(Home::read(&[0, 7, 8, 5]), Err(Error::Reply));
}

#[test]
fn given_unbalanced_stock_when_packed_then_no_request_is_built() {
    let mut occupation = allocation();
    occupation.remaining = 2;
    assert_eq!(
        residence(&occupation).homes(5),
        Err(RouteError::Transport(Error::Shape))
    );
}

pub(crate) fn ask_fixture() -> (Resident, MealPlan) {
    let gain = Perception {
        id: 44,
        recipient: 7,
        source: Some(0),
        subject: 3,
        signal: crate::resident::Signal::Gain,
        importance: 6000,
        fidelity: 10000,
        at: 0x1_0000_0064,
    };
    let person = crate::resident::wire::sample(7, gain.at, snapshot().hunger, &[gain]);
    let mut ask = WALK;
    ask[12] = 3;
    let plan = MealPlan::read(&ask, None, &person).unwrap();
    (person, plan)
}

pub(crate) fn walk_fixture() -> MealPlan {
    let trip = Itinerary {
        from: 42,
        to: 5,
        departure: 10,
        arrival: 40,
        routes: vec![9, 0],
    };
    let reply = [1, 7, 10, 0, 1500, 0, 42, 8, 5, 1, 40, 0, 1, 0, 0];
    let person = crate::resident::tests::walk_fixture();
    MealPlan::read(&reply, Some(trip), &person).unwrap()
}

#[test]
fn given_a_road_obstacle_when_validating_then_reject_teleportation_or_an_invented_lock() {
    let query = call(&[
        5, 7, 110, 1, 1500, 2500, 0, 500, 42, 8, 5, 1, 110, 1, 7, 1, 0,
    ]);
    let mut result = [5, 7, 110, 1, 1500, 2500, 42, 8, 5, 1, 110, 1, 4, 0, 0];
    assert!(valid_reply(&query, &result));
    result[6] = 5;
    assert!(!valid_reply(&query, &result));
    result[6] = 42;
    result[14] = 1;
    assert!(!valid_reply(&query, &result));
}

#[test]
fn given_a_walk_when_checking_origin_then_include_the_entire_private_state() {
    let plan = walk_fixture();
    let person = crate::resident::tests::walk_fixture();
    assert!(plan.belongs_to(&person));
    let other = crate::resident::wire::sample(person.id(), person.at(), plan.hunger(), &[]);
    assert!(!plan.belongs_to(&other));
}

pub(crate) fn reader_fixture() -> MealPlan {
    decode(
        &[1, 8, 22001, 0, 1500, 0, 42, 8, 42, 0, 22001, 0, 4, 0, 0],
        None,
    )
    .unwrap()
}
