//! Admission precedes process creation and all GPU access.
use hermeneutic_core::{
    Error, Gpu, Mode,
    village::{Density, Plan},
};

#[test]
fn given_a_village_when_encoded_then_the_exact_packet_is_stable() {
    let x = Plan::new(143, Density::Crisis, [8, 9], 181);
    let words = x.words();
    assert_eq!(words.len(), 24);
    assert_eq!(words[..5], [143, 3, 8, 9, 181]);
    assert_eq!(words[5..], [0; 19]);
}

#[test]
fn given_a_missing_manifest_when_opening_then_no_worker_runs() {
    assert_eq!(
        Gpu::open("/no-such-worker", "/no-such-module").unwrap_err(),
        Error::Image
    );
}

#[test]
fn given_bad_geometry_when_sending_then_reject_before_launch() {
    let g = Gpu::open(
        "/no-such-worker",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed"),
    )
    .unwrap();
    assert_eq!(
        g.run(Mode::Village, &[[0; 23]], 64).unwrap_err(),
        Error::Shape
    );
    assert_eq!(
        g.run(Mode::Village, &[[0; 24]], 96).unwrap_err(),
        Error::Shape
    );
    assert_eq!(g.villages(&[], 64).unwrap_err(), Error::Shape);
    assert_eq!(
        g.villages(&[Plan::new(100, Density::Fair, [1, 2], 2); 65], 128)
            .unwrap_err(),
        Error::Shape
    );
    assert_eq!(
        g.villages(&[Plan::new(300, Density::Routine, [1, u32::MAX], 365)], 256)
            .unwrap_err(),
        Error::Worker
    );
}
#[test]
fn given_incomplete_or_excessive_history_when_loading_then_the_engine_never_proceeds() {
    let g = Gpu::open(
        "/no-such-worker",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed"),
    )
    .unwrap();
    assert_eq!(g.reopen(&b"bad"[..], 256).unwrap_err(), Error::Archive);
    assert_eq!(
        g.reopen(vec![0; 262145].as_slice(), 256).unwrap_err(),
        Error::Archive
    );
    assert_eq!(g.advance(&[], 256).unwrap_err(), Error::Shape);
}

#[test]
fn given_a_rule_when_packaging_then_require_the_complete_payload_to_fit() {
    use hermeneutic_core::{Call, Rule};
    assert_eq!(Call::new(Rule::Draw, &[0; 255]).unwrap_err(), Error::Shape);
    assert_eq!(
        Call::new(Rule::Calendar, &[1, 2]).unwrap().rule(),
        Rule::Calendar
    );
}

#[test]
fn given_custom_households_when_packaged_then_every_quota_is_transported() {
    use hermeneutic_core::village::Quotas;
    let q = Quotas {
        households: [33, 30, 2, 6],
        ages: [24, 62, 3, 13],
        jobs: [41, 3, 15],
        names: 10,
        resources: [80, 11, 28, 50],
        business: [850, 287, 5],
    };
    let p = Plan::new(122, Density::Fair, [2, 4], 7);
    assert_eq!(
        p.with(q).unwrap().words()[5..],
        [
            33, 30, 2, 6, 24, 62, 3, 13, 41, 3, 15, 10, 80, 11, 28, 50, 850, 287, 5
        ]
    );
    assert_eq!(
        p.with(Quotas {
            households: [0; 4],
            ..q
        }),
        Err(Error::Shape)
    );
}
#[test]
fn given_different_images_when_planning_one_launch_then_only_a_single_family_is_valid() {
    use hermeneutic_core::{Call, Rule};
    let g = Gpu::open(
        "/no-such-worker",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed"),
    )
    .unwrap();
    let a = Call::new(Rule::Draw, &[]).unwrap();
    let b = Call::new(Rule::Project, &[]).unwrap();
    assert_eq!(g.evaluate(&[a.clone(), b], 128).unwrap_err(), Error::Shape);
    assert_eq!(g.evaluate(&[], 256).unwrap_err(), Error::Shape);
    assert_eq!(g.evaluate(&[a], 256).unwrap_err(), Error::Worker);
}
