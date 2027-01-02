//! Public coordinator contract. No live GPU is used.
use hermeneutic_core::repair::month::{Gathering, Month, Travel};

fn clonable<T: Clone + Eq>() {}

#[test]
fn given_a_month_when_planning_forks_then_the_three_private_cuts_can_be_kept() {
    clonable::<Month>();
    clonable::<Travel>();
    clonable::<Gathering>();
    let _ = Month::open;
    let _ = Month::advance;
    let _ = Month::reserve;
    let _ = Travel::pending;
    let _ = Travel::settle;
    let _ = Gathering::finish;
    let _ = Month::days;
    let _ = Month::guild;
    let _ = Month::accounts;
    let _ = Month::first;
    let _ = Month::witness;
    let _ = Month::confirm;
}
