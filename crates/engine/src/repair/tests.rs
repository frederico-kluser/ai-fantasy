//! Recorded station snapshots. An invalid width never dispatches.
use super::*;

pub(super) fn unavailable() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

#[test]
fn given_a_new_market_when_opening_then_retain_the_original_station_and_seal_state() {
    let (initial, _, late, _) = Market::repair_samples();
    let guild = Guild::open(initial.clone()).unwrap();
    assert_eq!(guild.market(), &initial);
    assert_eq!(format!("{guild:?}"), "Guild { .. }");
    assert!(guild.history().is_empty());
    assert!(guild.training().is_none());
    assert_eq!(Guild::open(late).err(), Some(Error::Reference));
    assert!(guild.classify(&unavailable(), 0..1, 1, 17).is_err());
    assert!(guild.classify(&unavailable(), 0..0, 1, 17).is_err());
}

#[test]
fn given_a_broken_transport_when_starting_or_closing_then_preserve_the_original() {
    let (initial, pending, _, day) = Market::repair_samples();
    let guild = Guild::open(initial.clone()).unwrap();
    let prior = guild.clone();
    let gpu = unavailable();
    assert!(guild.reserve(&gpu, day.terms, 17).is_err());
    let counter = Counter {
        prior,
        pending: pending.clone(),
    };
    assert!(counter.pending() == &pending);
    assert!(
        counter
            .close(&gpu, Response::Arrived, Policy::default(), 17)
            .is_err()
    );
    assert_eq!(guild.market(), &initial);
}

#[test]
fn given_a_false_policy_when_closing_then_reject_it_before_posting_food_or_training() {
    let (initial, pending, _, _) = Market::repair_samples();
    let counter = Counter {
        prior: Guild::open(initial).unwrap(),
        pending,
    };
    let policy = Policy {
        stalls: 1,
        ..Policy::default()
    };
    assert_eq!(
        counter
            .close(&unavailable(), Response::Arrived, policy, 17)
            .err(),
        Some(Error::Reference)
    );
    assert!(
        Policy {
            stalls: 3,
            ..policy
        }
        .validate()
        .is_err()
    );
    assert!(
        Policy {
            alternative: 10001,
            ..Policy::default()
        }
        .validate()
        .is_err()
    );
}

#[test]
fn given_a_frozen_training_bill_when_posted_then_consume_one_input_once() {
    let (_, _, mut market, _) = Market::repair_samples();
    let mut workshop = market.schedule().station();
    workshop.revision += 1;
    workshop.inputs -= 1;
    workshop.closed_at = 22521;
    market.exercise(0, 22501, workshop).unwrap();
    let before = market.clone();
    assert!(market.exercise(0, 22501, workshop).is_err());
    assert_eq!(market, before);
    assert_eq!(market.schedule().station(), workshop);
}

#[test]
fn given_an_unfunded_or_foreign_drill_when_posting_then_protect_the_workshop() {
    let (mut initial, _, mut market, _) = Market::repair_samples();
    let before = market.clone();
    let mut workshop = market.schedule().station();
    assert!(initial.exercise(0, 22501, workshop).is_err());
    assert!(market.exercise(0, 22400, workshop).is_err());
    assert!(market.exercise(0, 22501, workshop).is_err());
    workshop.revision += 1;
    assert!(market.exercise(0, 22501, workshop).is_err());
    workshop.inputs -= 1;
    assert!(market.exercise(0, 22501, workshop).is_err());
    workshop.closed_at = 22521;
    assert!(market.exercise(1, 22501, workshop).is_err());
    assert!(market.exercise(1000, 22501, workshop).is_err());
    workshop.cash += 1;
    assert!(market.exercise(0, 22501, workshop).is_err());
    workshop.cash -= 1;
    workshop.food.portions += 1;
    assert!(market.exercise(0, 22501, workshop).is_err());
    assert_eq!(market, before);
}

#[test]
fn given_a_lost_lesson_transport_when_training_then_neither_student_can_consume_material() {
    let (_, _, mut market, _) = Market::repair_samples();
    let prior = market.clone();
    let class = school::Enrollment {
        teacher: 25,
        students: [26, 27],
        place: 42,
        at: 22500,
    };
    assert!(class.train(&unavailable(), &mut market, 8000, 17).is_err());
    assert_eq!(market, prior);
}
