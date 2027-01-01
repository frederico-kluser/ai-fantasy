//! Static records for the host boundary. No host reconstruction of GPU choices.
use super::*;
use crate::world_map::{Building, Readiness, Residence, Scenario};

const TERM: Period = Period {
    from: 10,
    until: 600,
};
const FOOD: FoodSupply = FoodSupply {
    place: 42,
    portions: 9,
};
const REQUEST: [u32; 30] = [
    2, 10, 0, 7, 600, 10, 600, 42, 11, 77, 91, 1, 3, 100, 110, 130, 30, 3, 2, 1200, 2000, 120, 112,
    18, 15, 2, 42, 125, 135, 9,
];
const WORK: [u32; 10] = [3, 1, 1, 700, 42, 120, 150, 168, 2, 125];
const HOME: [u32; 10] = [3, 1, 0, 701, 11, 100, 130, 130, u32::MAX, 0];
const SEARCH: [u32; 10] = [3, 0, 2, 700, 77, 112, 142, 157, u32::MAX, 0];
const COMPANY: [u32; 10] = [3, 1, 3, 700, 77, 112, 142, 157, u32::MAX, 0];

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

const START: Scenario = Scenario {
    population: 9,
    crisis: false,
};

fn homes() -> Households<'static> {
    let map = WorldMap::import(
        &[11, 42, 77],
        &[Building {
            id: 8,
            place: 11,
            capacity: 9,
        }],
        &[],
        START,
    )
    .unwrap();
    let occupation = Occupation {
        scenario: START,
        supply: FOOD,
        readiness: Readiness::Ready,
        distributed: 9,
        remaining: 0,
        shortage: 0,
        homes: vec![Residence {
            building: 8,
            first: 0,
            count: 9,
            portions: 9,
        }],
    };
    let horizon = Horizon {
        from: 0,
        until: 100,
        food: FOOD,
    };
    Households {
        map,
        occupation,
        horizon,
    }
}

fn profile() -> Profile {
    let station = Workshop {
        revision: 1,
        closed_at: 0,
        food: FoodSupply {
            place: 42,
            portions: 0,
        },
        inputs: 6,
        cash: 300,
    };
    let relative = Tie {
        role: Role::Relative(6),
        place: 11,
        period: TERM,
    };
    let signatory = Tie {
        role: Role::Signatory(6),
        place: 42,
        period: Period {
            from: 12,
            until: 50,
        },
    };
    Profile {
        worker: Worker { id: 7, cash: 0 },
        residence: TERM,
        employer: 1,
        employment: TERM,
        station,
        ties: vec![relative, signatory],
        purchase: None,
    }
}

fn state() -> Routine<'static> {
    Routine::registered(&homes(), profile(), 0x1_0000_005b, &[7, 8, 11, 42]).unwrap()
}

fn day() -> Journey {
    let shift = Offer {
        window: Period {
            from: 110,
            until: 130,
        },
        seconds: 30,
        inputs: 3,
        wage_per_second: 2,
    };
    let peer = Some(Presence {
        person: 2,
        place: 42,
        period: Period {
            from: 125,
            until: 135,
        },
    });
    Journey {
        event: 3,
        leave: 100,
        shift,
        square: 77,
        hunger: 1200,
        loneliness: 2000,
        peer,
    }
}

fn visit(row: &[u32]) -> Visit {
    let result = Decision::decode(&REQUEST, row).unwrap();
    let resolution = Resolution {
        event: result.event(&REQUEST),
        granted: true,
        draw: 17,
    };
    result.visit(day(), resolution)
}

#[test]
fn given_two_roles_when_encoded_then_keep_namespaces_and_periods_separate() {
    let homes = homes();
    assert_eq!(homes.map().scenario().population, 9);
    assert_eq!(homes.horizon().until, 100);
    assert_eq!(homes.occupation().distributed, 9);
    let words = wire::register(&homes, &profile()).unwrap();
    assert_eq!(
        words,
        [
            0, 7, 10, 600, 10, 600, 1, 42, 9, 1, 1, 2, 8, 0, 9, 8, 11, 1, 6, 11, 10, 600, 2, 6, 42,
            12, 50,
        ]
    );
}

#[test]
fn given_a_missing_site_when_encoding_then_reject_the_reference() {
    let mut sample = profile();
    sample.ties[1].place = 90;
    assert_eq!(wire::register(&homes(), &sample), Err(Error::Format));
}

#[test]
fn given_too_many_links_when_packing_then_stop_before_growing_the_page() {
    let mut sample = profile();
    sample.ties = vec![sample.ties[0]; 9];
    assert_eq!(wire::register(&homes(), &sample), Err(Error::Capacity));
}

#[test]
fn given_a_future_station_when_binding_then_reject_the_snapshot() {
    let mut sample = profile();
    sample.station.closed_at = 11;
    assert_eq!(wire::register(&homes(), &sample), Err(Error::Format));
}

#[test]
fn given_a_registration_when_read_then_reject_other_actors_or_buildings() {
    let read = |out: &[u32]| Routine::registered(&homes(), profile(), 91, out);
    assert_eq!(read(&[6, 8, 11, 42]), Err(wire::REPLY));
    assert_eq!(read(&[7, 8, 77, 42]), Err(wire::REPLY));
    assert_eq!(read(&[7, 8, 11]), Err(wire::REPLY));
}

#[test]
fn given_a_bound_resident_when_packing_a_trip_then_preserve_all_columns() {
    let state = state();
    assert_eq!(state.home(), (8, 11));
    assert_eq!(state.admit(day()), Ok(()));
    assert_eq!(state.request(day(), [120, 112, 18, 15]), REQUEST);
    assert_eq!(format!("{state:?}"), "Routine { .. }");
}

#[test]
fn given_a_work_receipt_when_read_then_link_only_presence_to_the_arrival() {
    let work = visit(&WORK);
    assert_eq!(work.offer, Some(day().shift));
    assert_eq!(work.meeting, Some(Meeting { person: 2, at: 125 }));
    assert_eq!(work.resolution.event.phase, WORK_PHASE);
    let shift = state().shift(day().shift, work.resolution);
    assert_eq!(
        (shift.revision, shift.worker.id, shift.inputs_per_portion),
        (1, 7, 3)
    );
    let annotation = work.arrival(4);
    assert_eq!(
        (annotation.event, annotation.kind, annotation.place),
        (4, Kind::Stay, 42)
    );
    assert_eq!(
        (
            annotation.target,
            annotation.amount,
            annotation.organization
        ),
        (None, None, None)
    );
}

#[test]
fn given_alternative_replies_when_decoding_then_preserve_each_tag_and_offer() {
    let search = visit(&SEARCH);
    assert_eq!((search.purpose, search.offer), (Purpose::Search, None));
    assert_eq!(search.resolution.event.resource, 0);
    assert_eq!(visit(&COMPANY).purpose, Purpose::Company);
    assert_eq!(visit(&HOME).purpose, Purpose::Home);
}

fn bad(index: usize, value: u32) -> bool {
    let mut row = WORK;
    row[index] = value;
    matches!(Decision::decode(&REQUEST, &row), Err(wire::REPLY))
}

#[test]
fn given_an_inconsistent_shift_when_decoding_then_reject_forged_identities() {
    assert!(bad(0, 4));
    assert!(bad(1, 0));
    assert!(bad(2, 9));
    assert!(bad(4, 11));
    assert!(bad(5, 121));
    assert!(bad(6, 149));
    assert!(bad(7, 167));
    assert!(Decision::decode(&REQUEST, &WORK[..9]).is_err());
}

#[test]
fn given_a_contact_when_decoding_then_require_the_named_person_inside_both_stays() {
    assert!(bad(8, 4));
    assert!(bad(8, u32::MAX));
    assert!(bad(9, 124));
    assert!(bad(9, 135));
}

#[test]
fn given_a_receipt_when_committing_then_keep_the_prior_root_and_inventory() {
    let state = state();
    let mut clock = state.clock().clone();
    clock.now = 157;
    let committed = state.commit(visit(&SEARCH), clock);
    assert_eq!(committed.visits()[0].purpose, Purpose::Search);
    assert_eq!(committed.profile().station, state.profile().station);
    assert_eq!(committed.request(day(), [120, 112, 18, 15])[2], 3);
    assert!(state.visits().is_empty());
}

#[test]
fn given_a_settlement_when_publishing_then_copy_both_sides_together() {
    let state = state();
    let mut clock = state.clock().clone();
    clock.now = 168;
    let mut work = visit(&WORK);
    let paid = Production {
        workshop: Workshop {
            revision: 2,
            closed_at: 150,
            food: FoodSupply {
                place: 42,
                portions: 1,
            },
            inputs: 3,
            cash: 240,
        },
        worker: Worker { id: 7, cash: 60 },
        event: 3,
        seconds: 30,
        produced: 1,
        consumed: 3,
        paid: 60,
    };
    work.production = Some(paid);
    let committed = state.commit(work, clock);
    assert_eq!(committed.profile().station, paid.workshop);
    assert_eq!(committed.profile().worker, paid.worker);
    assert_eq!(state.profile().worker.cash, 0);
}

#[test]
fn given_a_termination_when_published_then_change_only_the_job_and_clock() {
    let state = state();
    let mut clock = state.clock().clone();
    clock.now = 200;
    assert_eq!(state.termination(200), [1, 10, 10, 600, 200]);
    assert_eq!(state.terminated(clock.clone(), &[201]), Err(wire::REPLY));
    let ended = state.terminated(clock, &[200]).unwrap();
    assert_eq!(ended.profile().employment.until, 200);
    assert_eq!(ended.profile().ties, state.profile().ties);
    assert_eq!(state.profile().employment.until, 600);
}

#[test]
fn given_a_full_history_when_appending_then_fail_before_dispatch() {
    let mut state = state();
    state.visits = vec![visit(&SEARCH); 64];
    assert_eq!(state.step(&offline(), day(), 64), Err(Error::Capacity));
}

#[test]
fn given_an_empty_horizon_when_forming_then_refuse_before_occupation() {
    let horizon = Horizon {
        from: 20,
        until: 20,
        food: FOOD,
    };
    assert!(matches!(
        Households::form(&offline(), homes().map(), horizon, 64),
        Err(Error::Format)
    ));
}

#[test]
fn given_invalid_geometry_when_submitting_then_propagate_transport_errors() {
    let gpu = offline();
    let error = Error::Device(SocietyError::Transport(crate::Error::Shape));
    assert_eq!(Routine::start(&gpu, &homes(), profile(), 91, 1), Err(error));
    assert_eq!(state().dismiss(&gpu, 20, 1), Err(error));
    assert!(matches!(state().step(&gpu, day(), 1), Err(Error::Map(_))));
}

#[test]
fn given_already_distributed_food_when_registering_then_reject_the_duplicate_stock() {
    let mut attempt = profile();
    attempt.station.food.portions = 9;
    assert_eq!(wire::register(&homes(), &attempt), Err(Error::Format));
}

#[test]
fn given_unassigned_stock_when_changing_its_place_then_reject_the_substitution() {
    let mut attempt = profile();
    attempt.station.food.place = 11;
    assert_eq!(wire::register(&homes(), &attempt), Err(Error::Format));
}
