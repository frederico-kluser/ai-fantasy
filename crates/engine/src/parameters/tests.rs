//! Transport fixtures. These tests never implement the authoring rules.
use super::*;
use crate::{
    production::Worker,
    world_map::{
        Readiness,
        authored::{Home, Initial, Settler},
    },
};

const CANONICAL: [u32; 13] = [120, 48, 28800, 600, 2, 1, 4, 20, 24, 24, 48, 24, 14400];
const DESIGN: Design = Design {
    seed: 0x1234_5678_1122_3344,
    workshop: 9,
    settings: Settings::Assisted(Food::Enough, Pace::Standard),
};
const TRIAL: Trial = Trial {
    hunger: Need {
        points: 3,
        remainder: 81,
    },
    wear: Need {
        points: 7,
        remainder: 2,
    },
    elapsed: 100,
    in_use: 80,
    window: 300,
    outcome: Outcome::Paid,
};

fn settlement() -> Settlement<'static> {
    let people = (0..100)
        .map(|id| Settler {
            account: Worker { id, cash: 0 },
            home: Home::Existing(42),
            allocated: true,
        })
        .collect();
    Settlement {
        initial: Initial::default(),
        readiness: Readiness::Ready,
        distributed: 100,
        remaining: 20,
        shortage: 0,
        people,
        holders: vec![],
    }
}

fn profiles() -> Vec<u32> {
    let mut words = Vec::new();
    for id in 0..20 {
        words.extend([id, 20, 5, 99, 3, 2, 1, 0]);
    }
    for id in 20..100 {
        words.extend([id, 27, 3, u32::MAX, 7, 6, 5, 4]);
    }
    words.extend([
        9, 0, 0, 3600, 9, 1, 3600, 7200, 9, 2, 7200, 10800, 9, 3, 10800, 14400,
    ]);
    words
}

fn publish(words: &[u32]) -> Result<Foundation<'static>> {
    DESIGN.publish(settlement(), DESIGN.decode(&CANONICAL)?, 42, words)
}

#[test]
fn given_the_catalog_when_reading_then_keep_units_and_inclusive_ranges() {
    let mut reply = [
        0, 300, 0, 4096, 0, 1000000, 60, 3600, 1, 16, 1, 8, 1, 8, 0, 100, 100, 3600, 250, 2000,
        1000, 60, 300, 1200,
    ];
    let table = Catalog::decode(&reply).unwrap();
    assert_eq!(table.limits.portions, 0..=300);
    assert_eq!(table.limits.seconds_per_portion, 60..=3600);
    assert_eq!(table.repair_seconds, 300);
    assert!(Catalog::decode(&reply[..23]).is_err());
    reply[6] = 4000;
    assert!(Catalog::decode(&reply).is_err());
}

#[test]
fn given_explicit_values_when_substituted_then_reject_the_entire_forecast() {
    let values = DESIGN.decode(&CANONICAL).unwrap().values;
    let design = Design {
        settings: Settings::Explicit(values),
        ..DESIGN
    };
    assert_eq!(values.words(), CANONICAL[..8]);
    assert_eq!(design.decode(&CANONICAL), DESIGN.decode(&CANONICAL));
    let mut damaged = CANONICAL;
    damaged[1] = 0;
    assert_eq!(design.decode(&damaged), Err(BAD));
    assert_eq!(design.decode(&CANONICAL[..12]), Err(BAD));
}

#[test]
fn given_an_inconsistent_ceiling_when_decoding_then_refuse_the_reply() {
    let mut bad = CANONICAL;
    bad[11] = 25;
    assert_eq!(DESIGN.decode(&bad), Err(BAD));
    bad = CANONICAL;
    bad[12] = 50000;
    assert_eq!(DESIGN.decode(&bad), Err(BAD));
    bad = CANONICAL;
    bad[6] = u32::MAX;
    assert_eq!(DESIGN.decode(&bad), Err(BAD));
}

#[test]
fn given_a_paid_preview_when_framing_then_preserve_both_remainders() {
    assert_eq!(TRIAL.words(), [3, 3, 81, 7, 2, 100, 80, 300, 2]);
    let preview = TRIAL.decode(&[2, 300, 10, 17, 42, 101]).unwrap();
    assert_eq!(preview.choice, Choice::Repair);
    assert_eq!(
        preview.hunger,
        Need {
            points: 10,
            remainder: 17
        }
    );
    assert_eq!(
        preview.wear,
        Need {
            points: 42,
            remainder: 101
        }
    );
    assert_eq!(
        TRIAL.decode(&[1, 60, 3, 0, 0, 0]).unwrap().choice,
        Choice::Meal
    );
    assert_eq!(
        TRIAL.decode(&[0, 0, 3, 0, 0, 0]).unwrap().choice,
        Choice::Wait
    );
}

#[test]
fn given_a_corrupt_preview_when_decoding_then_reject_invalid_duration_choice_or_deficit() {
    assert_eq!(TRIAL.decode(&[0, 1, 0, 0, 0, 0]), Err(BAD));
    assert_eq!(TRIAL.decode(&[3, 2, 0, 0, 0, 0]), Err(BAD));
    assert_eq!(TRIAL.decode(&[2, 301, 0, 0, 0, 0]), Err(BAD));
    assert_eq!(TRIAL.decode(&[1, 60, 10000, 1, 0, 0]), Err(BAD));
    assert_eq!(TRIAL.decode(&[1, 60, 0, 0, 1, 3600]), Err(BAD));
    assert_eq!(TRIAL.decode(&[1, 60, 0, 0, 1]), Err(BAD));
}

#[test]
fn given_a_confirmed_settlement_when_framing_then_keep_the_original_order_and_full_seed() {
    let mut confirmed = settlement();
    confirmed.people.swap(0, 26);
    let values = DESIGN.decode(&CANONICAL).unwrap().values;
    let request = DESIGN.members(&confirmed, values);
    assert_eq!(
        &request[..8],
        &[2, 0x1122_3344, 0x1234_5678, 100, 0, 9, 4, 20]
    );
    assert_eq!(request[8], 26);
    assert_eq!(request[34], 0);
    assert_eq!(request.len(), 108);
}

#[test]
fn given_a_complete_receipt_when_publishing_then_keep_unallocated_stock_and_private_draws() {
    let state = publish(&profiles()).unwrap();
    assert_eq!(
        state.station.food,
        FoodSupply {
            place: 42,
            portions: 20
        }
    );
    assert_eq!(state.profiles[0].draw, [3, 2, 1, 0]);
    assert_eq!(state.profiles[19].tool.unwrap().points, 99);
    assert!(state.profiles[20].tool.is_none());
    assert_eq!(state.openings[3].until, 14400);
    assert_eq!(format!("{state:?}"), "Foundation { .. }");
}

#[test]
fn given_a_swapped_profile_or_duplicate_tool_when_publishing_then_discard_the_batch() {
    let mut bad = profiles();
    bad[8] = 0;
    assert_eq!(publish(&bad), Err(BAD));
    bad[8] = 1;
    bad[8 * 20 + 3] = 1;
    assert_eq!(publish(&bad), Err(BAD));
    bad[8 * 20 + 3] = 10001;
    assert_eq!(publish(&bad), Err(BAD));
    assert_eq!(publish(&bad[..799]), Err(BAD));
}

#[test]
fn given_an_out_of_order_or_truncated_opening_when_publishing_then_discard_the_batch() {
    let mut bad = profiles();
    bad[805] = 2;
    assert_eq!(publish(&bad), Err(BAD));
    assert_eq!(publish(&bad[..812]), Err(BAD));
}

#[test]
fn given_a_contiguous_one_second_offer_when_publishing_then_reject_the_forged_duration() {
    let mut bad = profiles();
    bad[815] = 10801;
    assert_eq!(publish(&bad), Err(BAD));
}

#[test]
fn given_cal01_an_unchanged_tool_count_when_the_owner_is_replaced_then_reject_the_receipt() {
    let mut swapped = profiles();
    swapped.swap(19 * 8 + 3, 20 * 8 + 3);
    assert_eq!(publish(&swapped), Err(BAD));
}

#[test]
fn given_cal01_positive_ceilings_when_potential_is_erased_then_refuse_a_forged_forecast() {
    let mut erased = CANONICAL;
    erased[11] = 0;
    assert_eq!(DESIGN.decode(&erased), Err(BAD));
}

#[test]
fn given_cal01_an_unattained_ceiling_when_both_totals_are_erased_then_refuse() {
    let mut erased = CANONICAL;
    erased[11..].fill(0);
    assert_eq!(DESIGN.decode(&erased), Err(BAD));
}

#[test]
fn given_cal01_a_displaced_unit_of_pay_when_reading_the_forecast_then_reject() {
    let mut displaced = CANONICAL;
    displaced[12] -= 1;
    assert_eq!(DESIGN.decode(&displaced), Err(BAD));
}

#[test]
fn given_no_material_when_the_cost_and_potential_are_zero_then_accept_the_receipt() {
    let mut idle = CANONICAL;
    idle[1] = 0;
    idle[9] = 0;
    idle[11..].fill(0);
    let design = Design {
        settings: Settings::Explicit(Values::from(*idle.first_chunk::<8>().unwrap())),
        ..DESIGN
    };
    assert_eq!(design.decode(&idle).unwrap().potential, 0);
}

#[test]
fn given_cal01_a_forged_meal_time_when_previewing_then_refuse_the_reply() {
    assert_eq!(TRIAL.decode(&[1, 1, 0, 0, 0, 0]), Err(BAD));
}

#[test]
fn given_cal01_a_forged_repair_time_when_previewing_then_refuse_the_reply() {
    assert_eq!(TRIAL.decode(&[2, 60, 0, 0, 0, 0]), Err(BAD));
}
