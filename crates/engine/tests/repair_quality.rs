//! The paid repair profile is separate from the earlier two-stall market.
use hermeneutic_core::{
    repair::{Counter, Guild, Policy, quality::Conditions},
    society::Program,
};

#[test]
fn given_both_profiles_when_opening_then_keep_independent_entry_points() {
    assert_eq!(Program::Quality as u32, 26);
    assert_eq!(Program::Repair as u32, 24);
    assert_eq!(Policy::default().stalls, 2);
    assert_eq!(Conditions::default().training, 8000);
    assert_eq!(Conditions::default().material, 5000);
    let _ = Counter::close_quality;
    let _ = Guild::inspection;
    let _ = Guild::opinion;
}

#[test]
fn given_unbounded_controls_when_opening_then_refuse_before_debit() {
    let normal = Conditions::default();
    assert!(normal.validate().is_ok());
    assert!(
        Conditions {
            training: 10001,
            ..normal
        }
        .validate()
        .is_err()
    );
    assert!(
        Conditions {
            material: 10001,
            ..normal
        }
        .validate()
        .is_err()
    );
    assert!(
        Conditions {
            budget: 100001,
            ..normal
        }
        .validate()
        .is_err()
    );
    assert!(
        Conditions {
            wait: 601,
            ..normal
        }
        .validate()
        .is_err()
    );
}
