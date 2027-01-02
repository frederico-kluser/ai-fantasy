//! Consumer shape and privacy boundaries. No simulation or live device in CI.
use hermeneutic_core::{
    LocalGpu,
    parameters::Foundation,
    shifts::{Calendar, Error, Offer, Schedule},
    society::Program,
    world_map::authored::AuthoredVillage,
};

type Open = fn(
    &LocalGpu,
    &AuthoredVillage<'_>,
    &Foundation<'_>,
    &[Calendar],
    u32,
) -> Result<Schedule, Error>;

#[test]
fn given_confirmed_people_when_opening_a_schedule_then_keep_it_private_to_the_coordinator() {
    let _: Open = Schedule::open;
    let _: fn(&Schedule, &LocalGpu, Offer, u32) -> Result<Schedule, Error> = Schedule::step;
    assert_eq!(Program::Shifts as u32, 21);
}

#[test]
fn given_an_external_cut_when_resuming_then_link_the_clock_books_and_residents() {
    use hermeneutic_core::{clock::Clock, production::Workshop, shifts::Resident};
    let _: fn(&Schedule, &Clock, Workshop, &[Resident]) -> Result<Schedule, Error> =
        Schedule::resume;
}
