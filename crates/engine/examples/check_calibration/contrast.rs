//! Same seed and authoring inputs, apart from the declared food shortage.
use super::*;
use hermeneutic_core::{households::Book, world_map::authored::Home};

pub(super) fn formation(crisis: &Market, normal: &Market) -> u32 {
    let (a, b) = (crisis.schedule(), normal.schedule());
    assert!(a.people() == b.people());
    assert_eq!(a.clock(), b.clock());
    assert_eq!(a.station(), b.station());
    assert_eq!((crisis.books().len(), normal.books().len()), (100, 100));
    let mut missing = 0;
    for (&left, &right) in crisis.books().iter().zip(normal.books()) {
        assert!(
            Book {
                food: right.food,
                ..left
            } == right
        );
        assert_eq!(right.food, 1);
        if left.food != right.food {
            let actor = a
                .people()
                .iter()
                .find(|p| p.account.id == left.actor)
                .unwrap();
            assert_eq!(actor.home, Home::Existing(25));
            assert_eq!(left.food, 0);
            missing += 1;
        }
    }
    assert_eq!(missing, 40);
    missing
}

fn lodging(day: &Day) -> [u32; 3] {
    let rows = day
        .receipts
        .iter()
        .filter(|r| r.quote.resident.home == Home::Existing(25));
    assert_eq!(rows.clone().count(), 52);
    let meals = rows.clone().map(|r| r.meals.count_ones()).sum();
    let fasting = rows.clone().filter(|r| r.meals == 0).count() as u32;
    let hunger = rows.map(|r| r.hunger.points).sum();
    [meals, fasting, hunger]
}

pub(super) fn compare(crisis: &Month, control: &Month, missing: u32) -> [u32; 7] {
    let a = &crisis.days()[0];
    let b = &control.days()[0];
    let divergence = crisis.first(control.days()).unwrap();
    assert_eq!((divergence.index, divergence.start), (0, Some(0)));
    assert!(a.work == b.work);
    let [meals, fasting, hunger] = lodging(a);
    let [fed, empty, points] = lodging(b);
    assert!(meals < fed && fasting > empty && hunger > points);
    [missing, meals, fed, fasting, empty, hunger, points]
}
