//! Frozen transport receipts. Reachability and allocation run only on the device.
use super::*;
use crate::society::SocietyError;
use crate::world_map::{FoodSupply, Readiness};

const HOUSE: Premise = Premise {
    id: 7,
    place: 42,
    capacity: Some(1),
    usage: Use::Home { fill: false },
};
const START: Scenario = Scenario {
    population: 2,
    crisis: true,
};
const MEALS: FoodSupply = FoodSupply {
    place: 0,
    portions: 1,
};
const STOCK: FoodSupply = FoodSupply {
    place: 0,
    portions: 3,
};
const BAD: SettlementError = SettlementError::Device(SocietyError::Reply);
const REPLY: [u32; 17] = [1, 0, 1, 0, 1, 90, 0, 35, 1, 0, 1, 0, 0, 1, 90, 1, 0];

fn layout() -> Layout<'static> {
    Layout {
        centimetres_per_unit: NonZeroU32::MIN,
        sites: &[
            Site { id: 0, x: 0, y: 0 },
            Site {
                id: 42,
                x: -1,
                y: 1,
            },
        ],
        premises: &[HOUSE],
        plots: &[Plot {
            id: 7,
            place: 0,
            capacity: Some(1),
        }],
        routes: &[
            Route {
                id: 1,
                from: 0,
                to: 42,
                seconds: 50,
            },
            Route {
                id: 2,
                from: 42,
                to: 0,
                seconds: 98,
            },
        ],
    }
}

fn initial() -> Initial<'static> {
    Initial {
        people: &[Founder {
            account: Worker { id: 90, cash: 35 },
            home: 7,
        }],
        posts: &[
            Post {
                id: 5,
                building: 7,
                role: 1,
                holder: Some(90),
            },
            Post {
                id: 8,
                building: 7,
                role: 1,
                holder: None,
            },
        ],
        ..Initial::default()
    }
}

fn plan() -> AuthoredVillage<'static> {
    AuthoredVillage::import(layout(), initial(), START).unwrap()
}

fn reject(mut reply: [u32; 17], slot: usize, value: u32) -> SettlementError {
    reply[slot] = value;
    plan().settlement(MEALS, &reply).unwrap_err()
}

#[test]
fn given_sparse_sites_when_packing_then_only_table_references_are_dense() {
    assert_eq!(
        plan().request(MEALS).unwrap(),
        [
            2, 1, 1, 0, 2, 2, 2, 1, 2, 0, 1, 1, 0, 0, 7, 1, 1, 2, 7, 0, 1, 90, 0, 35, 1, 90, 0, 0
        ]
    );
}

#[test]
fn given_a_ready_crisis_when_decoded_then_keep_authority_and_plot_identity() {
    let result = plan().settlement(MEALS, &REPLY).unwrap();
    assert_eq!(result.readiness, Readiness::Crisis);
    assert_eq!(
        (result.distributed, result.remaining, result.shortage),
        (1, 0, 1)
    );
    assert_eq!(result.people[0].account, initial().people[0].account);
    assert_eq!(result.people[0].home, Home::Existing(7));
    assert!(result.people[0].allocated);
    assert_eq!(result.people[1].home, Home::Plot(7));
    assert!(!result.people[1].allocated);
    assert_eq!(result.holders, [Some(90), Some(0)]);
    assert_eq!(result.initial, initial());
    assert_eq!(format!("{result:?}"), "Settlement { .. }");
}

#[test]
fn given_sufficient_supply_when_decoded_then_retain_unallocated_stock() {
    let village = AuthoredVillage::import(
        layout(),
        initial(),
        Scenario {
            crisis: false,
            ..START
        },
    )
    .unwrap();
    let mut reply = REPLY;
    reply[..5].copy_from_slice(&[0, 0, 2, 1, 0]);
    reply[12] = 1;
    let result = village.settlement(STOCK, &reply).unwrap();
    assert_eq!(result.readiness, Readiness::Ready);
    assert_eq!(result.remaining, 1);
}

#[test]
fn given_a_missing_source_when_packing_then_identify_the_original_site() {
    let supply = FoodSupply {
        place: 101,
        ..MEALS
    };
    assert_eq!(
        plan().request(supply),
        Err(SettlementError::UnknownSupply(101))
    );
}

#[test]
fn given_too_many_people_when_packing_then_refuse_an_unbounded_run() {
    let village = AuthoredVillage::import(
        layout(),
        initial(),
        Scenario {
            population: 129,
            ..START
        },
    )
    .unwrap();
    assert_eq!(village.request(MEALS), Err(SettlementError::Capacity));
}

#[test]
fn given_a_housing_failure_when_decoding_then_no_partial_settlement_escapes() {
    assert_eq!(
        plan().settlement(MEALS, &[2, 1, 0, 1, 1]).unwrap_err(),
        SettlementError::Incompatible(Readiness::Housing { missing: 1 })
    );
    assert_eq!(
        plan().settlement(MEALS, &[2, 1, 0, 1, 1, 7]).unwrap_err(),
        BAD
    );
}

#[test]
fn given_a_forged_address_when_decoding_then_reject_the_entire_receipt() {
    assert_eq!(reject(REPLY, 6, 1), BAD);
    assert_eq!(reject(REPLY, 10, 0), BAD);
    assert_eq!(reject(REPLY, 10, u32::MAX), BAD);
}

#[test]
fn given_forged_balances_when_decoding_then_reject_even_if_total_is_unchanged() {
    let mut reply = REPLY;
    reply[7] = 34;
    assert_eq!(reject(reply, 11, 1), BAD);
    assert_eq!(reject(REPLY, 11, 1), BAD);
}

#[test]
fn given_an_occupied_position_when_decoding_then_a_new_holder_is_rejected() {
    assert_eq!(reject(REPLY, 14, 0), BAD);
    assert_eq!(reject(REPLY, 16, 99), BAD);
    assert_eq!(reject(REPLY, 16, 90), BAD);
    assert_eq!(reject(REPLY, 15, 2), BAD);
}

#[test]
fn given_a_broken_stock_balance_when_decoding_then_discard_the_receipt() {
    assert_eq!(reject(REPLY, 3, u32::MAX), BAD);
    assert_eq!(reject(REPLY, 4, 2), BAD);
    assert_eq!(reject(REPLY, 12, 1), BAD);
    assert_eq!(reject(REPLY, 8, 3), BAD);
}

#[test]
fn given_a_missing_or_reused_person_when_decoding_then_discard_the_receipt() {
    assert_eq!(reject(REPLY, 9, 90), BAD);
    assert_eq!(reject(REPLY, 5, 91), BAD);
    assert_eq!(plan().settlement(MEALS, &REPLY[..4]).unwrap_err(), BAD);
    assert_eq!(plan().settlement(MEALS, &REPLY[..16]).unwrap_err(), BAD);
}

#[test]
fn given_a_requested_shortage_when_reading_then_a_forged_ready_tag_fails() {
    assert_eq!(reject(REPLY, 0, 0), BAD);
    assert_eq!(plan().settlement(MEALS, &[5, 0, 0, 1, 1]).unwrap_err(), BAD);
    assert_eq!(plan().settlement(MEALS, &[6, 1, 0, 1, 1]).unwrap_err(), BAD);
}

#[test]
fn given_two_generated_people_when_overfilling_one_plot_then_reject_it() {
    let village = AuthoredVillage::import(layout(), Initial::default(), START).unwrap();
    let reply = [1, 0, 1, 0, 1, 4, 1, 0, 1, 5, 1, 0, 0];
    assert_eq!(village.settlement(MEALS, &reply).unwrap_err(), BAD);
}

#[test]
fn given_a_closed_home_when_the_generator_moves_in_then_reject_it() {
    let village = AuthoredVillage::import(layout(), Initial::default(), START).unwrap();
    let reply = [1, 0, 1, 0, 1, 4, 0, 0, 1, 5, 1, 0, 0];
    assert_eq!(village.settlement(MEALS, &reply).unwrap_err(), BAD);
}

#[test]
fn given_a_vacancy_and_an_available_recruit_when_the_receipt_omits_it_then_fail() {
    assert_eq!(reject(REPLY, 15, 0), BAD);
}
