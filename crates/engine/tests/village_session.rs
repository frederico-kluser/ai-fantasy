//! Offline type contract for a closed local game package.
use hermeneutic_core::{
    LocalGpu,
    game::{
        PendingWalk,
        session::village::{Error, Village},
    },
    repair::month::Month,
};

type Apply = fn(&mut Village, &LocalGpu, &str, u32) -> Result<(String, bool), Error>;

fn portable<T: Clone + Eq + std::fmt::Debug + 'static>() {}

#[test]
fn given_an_installed_session_when_reopening_then_the_coordinator_owns_all_its_cuts() {
    portable::<Village>();
    let _: fn(&LocalGpu, Month, u32) -> Result<Village, Error> = Village::open;
    let _: Apply = Village::apply;
    let _: fn(&mut Village, u64) -> Result<(), Error> = Village::fork;
    let _: fn(&Village) -> &Month = Village::month;
    let _: fn(&Village) -> Option<PendingWalk> = Village::pending;
    let _: fn(&Village) -> u64 = Village::branch;
}
