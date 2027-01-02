//! Public boundaries of the reference author's two lists.
use hermeneutic_core::parameters::calibration::{Approved, Goal, Screening};

#[test]
fn given_both_goals_when_rehearsing_then_the_caller_cannot_supply_extra_trials() {
    assert_eq!(Goal::Production.budgets(), [43_200, 1_000_000]);
    assert_eq!(Goal::FullMeals.budgets(), [43_200, 1_000_000]);
    let _ = Screening::run;
    let _ = Approved::form;
}
