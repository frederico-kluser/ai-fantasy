//! Public coordinator contract. No physical worker is required here.
use hermeneutic_core::{
    repair::{Guild, Policy},
    society::Program,
};

#[test]
fn given_a_private_service_when_integrating_then_keep_the_qualification_program_distinct() {
    assert_eq!(Program::Practice as u32, 22);
    assert_eq!(Program::Households as u32, 23);
    assert_eq!(Program::Repair as u32, 24);
    let _ = Guild::open;
}

#[test]
fn given_a_second_unknown_offer_when_configuring_then_publication_is_independent() {
    let policy = Policy {
        stalls: 2,
        published: 1,
        alternative: 0,
    };
    assert!(policy.validate().is_ok());
    let impossible = Policy {
        stalls: 1,
        ..Policy::default()
    };
    assert!(impossible.validate().is_err());
}
