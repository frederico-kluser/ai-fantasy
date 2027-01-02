//! Public framing checks. No worker or simulation is used here.
use hermeneutic_core::{
    LocalGpu,
    parameters::{Catalog, Design, Error, Food, Outcome, Pace, Settings, Trial},
    resident::Need,
    society::Program,
};

#[path = "../examples/check_parameters/map.rs"]
mod map;

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

#[test]
fn given_a_missing_worker_when_configuring_then_no_local_defaults_are_used() {
    assert_eq!(Program::Parameters as u32, 18);
    assert!(matches!(
        Catalog::load(&offline(), 64),
        Err(Error::Device(_))
    ));
    let design = Design {
        seed: 91,
        workshop: 9,
        settings: Settings::Assisted(Food::Enough, Pace::Standard),
    };
    let village = map::village(100, false, false);
    assert!(matches!(
        design.assess(&offline(), &village, 64),
        Err(Error::Device(_))
    ));
    assert!(matches!(
        design.form(&offline(), &village, 64),
        Err(Error::Device(_))
    ));
}

#[test]
fn given_an_unknown_building_when_assessing_then_keep_the_offending_id() {
    let village = map::zero_site();
    let design = Design {
        seed: 91,
        workshop: 8,
        settings: Settings::Assisted(Food::Enough, Pace::Standard),
    };
    assert_eq!(
        design.assess(&offline(), &village, 64),
        Err(Error::UnknownBuilding(8))
    );
    assert_eq!(village.initial(), map::initial());
    assert!(village.map().places().contains(&0));
}

#[test]
fn given_a_missing_worker_when_previewing_then_no_local_transition_is_published() {
    let trial = Trial {
        hunger: Need::default(),
        wear: Need::default(),
        elapsed: 3600,
        in_use: 3600,
        window: 300,
        outcome: Outcome::Search,
    };
    assert!(matches!(
        trial.preview(&offline(), 64),
        Err(Error::Device(_))
    ));
}
