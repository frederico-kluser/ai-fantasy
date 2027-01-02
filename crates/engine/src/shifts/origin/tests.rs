//! Screen a fixed wire fixture, never run the formation algorithm.
use super::*;
use crate::package::Origin;

fn row(index: usize) -> Row {
    let id = index as u32;
    let home = match id {
        0..=24 => id + 1,
        25..=48 => id - 24,
        _ => 25,
    };
    let (cash, wear) = match index {
        0..=24 if index.is_multiple_of(2) => (3, u32::MAX),
        0..=24 => (500, u32::MAX),
        _ => (0, 100),
    };
    let (place, from) = match home {
        1..=12 => (0, 0),
        13..=24 => (1, 3600),
        _ => (2, 0),
    };
    let start = if cash == 0 { from } else { 10800 };
    [id, home, cash, place, start, 400, 500, wear, 1, 2, 3, id]
}

fn snapshot() -> [Row; 100] {
    std::array::from_fn(row)
}

#[test]
fn given_a_complete_opening_when_archiving_then_restore_exact_private_tables() {
    let schedule = Schedule::restore(98711, &snapshot()).unwrap();
    let initial = crate::households::Market::restored(schedule);
    let image = Origin::seal(&initial).unwrap();
    let read = Origin::read(&image).unwrap();
    assert_eq!(read.market(), &initial);
    assert_eq!(Origin::seal(read.market()).unwrap(), image);
    assert_eq!(read.market().schedule().costs(1).unwrap(), [40, 51]);
    assert_eq!(read.market().books().len(), 100);
}

#[test]
fn given_a_resealed_profile_when_replacing_authorized_inputs_then_reject() {
    let mut origin = snapshot();
    origin[1][2] = 501;
    assert!(Schedule::restore(98711, &origin).is_err());
}

#[test]
fn given_a_tool_in_a_fixed_household_when_loading_then_refuse_it() {
    let mut origin = snapshot();
    origin[2][7] = 50;
    assert!(Schedule::restore(98711, &origin).is_err());
}

#[test]
fn given_a_recruit_when_an_existing_id_is_reused_then_refuse_the_pair() {
    let mut origin = snapshot();
    origin[58][0] = 0;
    assert!(Schedule::restore(98711, &origin).is_err());
}

#[test]
fn given_an_extra_resident_when_relocating_to_a_full_house_then_refuse_it() {
    let mut origin = snapshot();
    origin[26][1] = 1;
    assert!(Schedule::restore(98711, &origin).is_err());
}

#[test]
fn given_a_mismatched_path_when_sealing_then_never_export_that_world() {
    let mut s = Schedule::restore(98711, &snapshot()).unwrap();
    s.roads.get_mut(&0).unwrap().out += 1;
    assert!(Origin::seal(&crate::households::Market::restored(s)).is_err());
}

#[test]
fn given_an_advanced_clock_when_publishing_then_never_reset_the_time() {
    let mut s = Schedule::restore(98711, &snapshot()).unwrap();
    s.clock.cursor = 1;
    assert!(Origin::seal(&crate::households::Market::restored(s)).is_err());
}

#[test]
fn given_a_plot_when_packing_a_reference_home_then_reject_it() {
    let mut s = Schedule::restore(98711, &snapshot()).unwrap();
    s.people[0].home = Home::Plot(1);
    assert!(s.opening().is_err());
}

#[test]
fn given_an_invalid_calendar_or_skill_when_decoding_then_preserve_the_contract() {
    let mut bad = snapshot();
    bad[25][3] = 2;
    assert!(Schedule::restore(98711, &bad).is_err());
    bad[25] = row(25);
    bad[25][4] = 99;
    assert!(Schedule::restore(98711, &bad).is_err());
    bad[25] = row(25);
    bad[25][5] = 10001;
    assert!(Schedule::restore(98711, &bad).is_err());
    bad[25] = row(25);
    bad[25][7] = u32::MAX;
    assert!(Schedule::restore(98711, &bad).is_err());
    bad[25][1] = 0;
    assert!(Schedule::restore(98711, &bad).is_err());
}
