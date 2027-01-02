//! Static observations, including a resident with no access to the event.
use super::super::tests::{guild, recorded_round, work};
use super::*;
use crate::bulletins::{Memory, Proposal};

fn fact() -> Origin {
    Origin {
        day: DAY,
        repair: true,
        index: 1,
        at: 109200,
        place: 42,
        witness: 3,
        subject: 0,
        price: 6,
        interest: 6100,
    }
}

fn heard() -> Reading {
    Reading {
        memory: Some(Memory {
            local: 2,
            version: Version::Heard,
            at: 115802,
            speaker: Some(3),
            source: 3,
            subject: 0,
            detail: 7000,
            context: None,
            weight: 6400,
            replaces: None,
        }),
        proposal: Proposal {
            effect: 1280,
            limit: 391,
        },
    }
}

#[test]
fn given_an_incomplete_version_when_amended_then_retain_the_single_supported_source() {
    let reading = heard();
    let original = opinion(2, reading, Some(fact())).unwrap().unwrap();
    assert_eq!(
        (original.actor, original.provider, original.witness),
        (2, 0, 3)
    );
    assert_eq!(
        (original.receipt, original.version, original.effect),
        (2, 2, 1280)
    );
    let correction = Reading {
        memory: Some(Memory {
            version: Version::Amended,
            local: 3,
            at: 115812,
            context: Some(4800),
            replaces: Some(2),
            ..reading.memory.unwrap()
        }),
        proposal: Proposal {
            effect: 1408,
            limit: 395,
        },
    };
    let latest = opinion(2, correction, Some(fact())).unwrap().unwrap();
    assert_eq!((latest.day, latest.index, latest.witness), (DAY, 1, 3));
    assert_eq!(
        (latest.receipt, latest.version, latest.effect),
        (3, 3, 1408)
    );
    assert_eq!((latest.weight, latest.at), (6400, 115812));
}

#[test]
fn given_no_local_copy_when_importing_then_retain_no_provider_or_payment_information() {
    let unknown = Reading {
        memory: None,
        proposal: Proposal {
            effect: 0,
            limit: 100,
        },
    };
    assert!(opinion(5, unknown, None).unwrap().is_none());
    assert!(opinion(5, unknown, Some(fact())).unwrap().is_none());
    let direct = Reading {
        memory: Some(Memory {
            local: 1,
            version: Version::Direct,
            at: 109200,
            speaker: None,
            context: Some(4800),
            weight: 10000,
            ..heard().memory.unwrap()
        }),
        proposal: Proposal {
            effect: 2200,
            limit: 241,
        },
    };
    let own = opinion(3, direct, Some(fact())).unwrap().unwrap();
    assert_eq!((own.actor, own.witness, own.version), (3, 3, 1));
}

#[test]
fn given_an_unrelated_origin_when_importing_then_reject_crossed_claims() {
    assert!(opinion(2, heard(), None).is_err());
    assert!(
        opinion(
            2,
            heard(),
            Some(Origin {
                subject: 2,
                ..fact()
            })
        )
        .is_err()
    );
    assert!(
        opinion(
            2,
            heard(),
            Some(Origin {
                witness: 2,
                ..fact()
            })
        )
        .is_err()
    );
    assert!(
        opinion(
            2,
            heard(),
            Some(Origin {
                repair: false,
                ..fact()
            })
        )
        .is_err()
    );
}

#[test]
fn given_an_empty_round_when_importing_then_no_notice_is_created() {
    let mut row = recorded_round();
    let i = Inspection::new(row.day, Conditions::default());
    assert!(notices(&i, &row).unwrap().is_empty());
    row.deliveries.push(work().delivery);
    assert!(notices(&i, &row).is_err());
}

#[test]
fn given_a_known_repair_when_detaching_its_payment_then_bind_only_the_recorded_work() {
    let g = guild();
    let i = g.inspection().unwrap();
    let mut row = g.history().last().unwrap().clone();
    let n = notices(i, &row).unwrap();
    assert_eq!(n.len(), 1);
    assert_eq!((n[0].customer, n[0].provider, n[0].price), (3, 0, 6));
    assert_eq!((n[0].observed, n[0].expected), (7000, 4800));
    row.day += DAY;
    assert!(notices(i, &row).is_err());
    row.day -= DAY;
    row.deliveries[0].price += 1;
    assert!(notices(i, &row).is_err());
    row.deliveries.clear();
    assert!(notices(i, &row).is_err());
}

#[test]
fn given_a_foreign_day_when_opening_then_never_publish_or_forget_an_earlier_opinion() {
    let mut g = guild();
    let before = g.opinion(2, 0);
    let gpu = crate::repair::tests::unavailable();
    let (_, _, _, mut d) = Market::repair_samples();
    assert_eq!(g.conversation(&gpu, &d, 17).err(), Some(Error::Reference));
    d.start = DAY;
    assert!(g.conversation(&gpu, &d, 17).is_err());
    g.history.clear();
    assert!(g.conversation(&gpu, &d, 17).is_err());
    g.inspections.clear();
    assert!(g.conversation(&gpu, &d, 17).is_err());
    assert!(g.opinion(2, 0) == before && g.conversations().is_empty());
    assert_eq!(error(bulletins::Error::Device(SocietyError::Reply)), BAD);
}
