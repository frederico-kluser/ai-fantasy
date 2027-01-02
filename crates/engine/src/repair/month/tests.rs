//! Captured books and rejected transfers only. No market choices on the host.
use super::*;
use crate::households::{Issue, Service};
use crate::production::Worker;

const TERMS: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: true,
};

fn sample() -> Month {
    Month::open(Market::repair_samples().0, TERMS).unwrap()
}

fn pending() -> Travel {
    let (initial, pending, _, _) = Market::repair_samples();
    let month = Month::open(initial, TERMS).unwrap();
    Travel {
        counter: Counter {
            prior: month.guild,
            pending,
        },
        terms: TERMS,
        ledger: month.ledger,
    }
}

fn charge(food: &Market) -> Service {
    let mut workshop = food.schedule().station();
    workshop.revision += 1;
    workshop.inputs -= 1;
    workshop.closed_at = 22800;
    Service {
        started: 22500,
        customer: Worker { id: 0, cash: 599 },
        provider: Worker { id: 1, cash: 6 },
        wear: Need::default(),
        workshop,
    }
}

#[test]
fn given_a_fresh_cut_when_opening_then_keep_the_profile_private_and_empty() {
    let m = sample();
    assert_eq!(m.terms(), TERMS);
    assert!(m.days().is_empty() && m.accounts().is_empty());
    assert!(m.guild().history().is_empty());
    assert!(m.food(0).is_none() && m.closed(0).is_none());
    assert!(m.closed(usize::MAX).is_none());
    assert_eq!(m.first(&[]), None);
    assert_eq!(format!("{m:?}"), "Month { .. }");
}

#[test]
fn given_the_fixed_price_profile_or_a_late_cut_when_starting_then_reject() {
    let (initial, _, late, _) = Market::repair_samples();
    assert_eq!(Month::open(late, TERMS).err(), Some(Error::Reference));
    assert_eq!(
        Month::open(
            initial.clone(),
            Terms {
                learned: false,
                ..TERMS
            }
        )
        .err(),
        Some(Error::Reference)
    );
    assert_eq!(
        Month::open(initial, Terms { hours: 2, ..TERMS }).err(),
        Some(Error::Reference)
    );
}

#[test]
fn given_the_initial_index_when_confirming_then_refuse_other_profiles_and_edited_bytes() {
    let month = sample();
    let mut witness = month.witness(8).unwrap();
    month.confirm(8, &witness).unwrap();
    assert!(month.confirm(6, &witness).is_err());
    witness.push(0);
    assert!(month.confirm(8, &witness).is_err());
    assert!(month.witness(0).is_err());
}

#[test]
fn given_lost_transport_when_reserving_then_neither_books_nor_time_move() {
    let month = sample();
    let copy = month.clone();
    let gpu = super::super::tests::unavailable();
    assert!(month.advance(&gpu, 17).is_err());
    assert!(month.reserve(&gpu, 17).is_err());
    assert!(month.guild().capacity(&gpu, 17).is_err());
    assert_eq!(month, copy);
}

#[test]
fn given_the_pending_cut_when_another_trip_is_disputed_then_reject_before_publishing() {
    let travel = pending();
    let mut ticket = travel.pending().quotes()[1].ticket.unwrap();
    ticket.buyer = 25;
    let copy = travel.clone();
    let gpu = super::super::tests::unavailable();
    assert!(copy.settle(&gpu, Response::Blocked(ticket), 17).is_err());
    assert_eq!(travel.pending().quotes()[1].ticket.unwrap().buyer, 1);
    assert_eq!(format!("{travel:?}"), "Travel { .. }");
}

#[test]
fn given_a_recorded_payroll_when_balancing_then_include_service_and_food_separately() {
    let (_, _, food, day) = Market::repair_samples();
    let paid = food.with_service(charge(&food)).unwrap();
    let a = Account::summarize(&day, &paid, 0, 6, None).unwrap();
    assert_eq!((a.start, a.produced, a.wages, a.inputs), (0, 6, 600, 7));
    assert_eq!((a.repairs, a.service_income, a.training), (1, 6, 0));
    assert_eq!((a.payments, a.delivered, a.meals, a.cash), (5, 1, 6, 605));
    assert_eq!(
        (a.installments, a.held, a.debt, a.rights, a.food, a.lost),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(a.closed, paid.schedule().station());
    assert!(a.idle.is_none());
}

#[test]
fn given_a_duplicate_charge_when_balancing_then_reject_an_unexplained_material_or_payment() {
    let (_, _, food, day) = Market::repair_samples();
    let paid = food.with_service(charge(&food)).unwrap();
    assert!(Account::summarize(&day, &paid, 0, 5, None).is_err());
    assert!(Account::summarize(&day, &paid, 2, 6, None).is_err());
    assert!(Account::summarize(&day, &food, 0, 6, None).is_err());
}

#[test]
fn given_two_station_cuts_when_copying_the_journal_then_attribute_only_the_changed_payment() {
    let mut month = sample();
    let (_, _, food, mut day) = Market::repair_samples();
    let paid = food.with_service(charge(&food)).unwrap();
    month
        .ledger
        .trace
        .retain_workshop(food.clone(), &paid, day.clone(), &[])
        .unwrap();
    assert_eq!(month.food(0), Some(&food));
    assert_eq!(month.closed(0), Some(&paid));
    day.receipts[1].payment = 4;
    assert_eq!(
        month.first(&[day]).unwrap().issue,
        Issue::Payment {
            buyer: 1,
            seller: 0,
            cash_before: 5,
            cash_after: 0,
            expected: 5,
            observed: 4
        }
    );
    assert_eq!(month.days()[0].receipts[1].payment, 5);
    let frame = month.witness(4).unwrap();
    assert!(sample().confirm(4, &frame).is_err());
    month.confirm(4, &frame).unwrap();
}

#[test]
fn given_an_unused_slot_when_checking_access_then_keep_the_same_calendar_and_tool() {
    let (early, _, food, _) = Market::repair_samples();
    let before = food.clone();
    let offer = accounts::appointment(&food, 0, 0).unwrap();
    assert_eq!(offer.activity, practice::Activity::Repair);
    assert_eq!(
        (offer.window.from, offer.window.until, offer.window.free_at),
        (22500, 22800, 22500)
    );
    assert!(offer.window.access);
    assert!(accounts::appointment(&early, 0, 0).is_err());
    assert!(accounts::appointment(&food, 1, 0).is_err());
    assert!(accounts::appointment(&food, 444, 0).is_err());
    assert!(accounts::appointment(&food, 0, DAY).is_err());
    assert!(accounts::appointment(&food, 0, u32::MAX).is_err());
    assert_eq!(food, before);
}

#[test]
fn given_a_paid_slot_when_requesting_idle_capacity_then_refuse_the_second_use() {
    let (_, _, food, day) = Market::repair_samples();
    let paid = food.with_service(charge(&food)).unwrap();
    assert!(accounts::appointment(&paid, 0, 0).is_err());
    let ready = practice::Review {
        knowledge: practice::Knowledge::Qualified,
        status: practice::Status::Ready,
        dexterity: 2600,
        precision: 3300,
        seconds: 300,
    };
    assert!(Account::summarize(&day, &paid, 0, 6, Some([ready; 2])).is_err());
    let a = Account::summarize(&day, &food, 0, 0, Some([ready; 2])).unwrap();
    assert_eq!(a.idle, Some([ready; 2]));
    assert_eq!((a.repairs, a.training, a.service_income), (0, 0, 0));
}

#[test]
fn given_a_missing_round_when_reserving_then_refuse_even_before_submission() {
    let mut month = sample();
    let (_, _, food, day) = Market::repair_samples();
    month
        .ledger
        .trace
        .retain_workshop(food.clone(), &food, day, &[])
        .unwrap();
    let gpu = super::super::tests::unavailable();
    assert_eq!(month.reserve(&gpu, 17).err(), Some(Error::Reference));
    month.guild.market = food;
    assert_eq!(month.reserve(&gpu, 17).err(), Some(Error::Reference));
}
