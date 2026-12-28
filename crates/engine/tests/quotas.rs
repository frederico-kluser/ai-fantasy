//! Offline checks of the device reference. A malformed row would otherwise
//! surface only during a session on the card.
#[path = "../examples/support/quotas.rs"]
mod quotas;
use quotas::{REFERENCE, cases};

#[test]
fn given_the_stored_recipes_when_parsing_then_accepted_rows_fill_one_batch() {
    let rows = cases(REFERENCE);
    let digests = |count| rows.iter().filter(|row| row.want.len() == count).count();
    assert_eq!([digests(0), digests(2), rows.len()], [12, 64, 76]);
}

#[test]
fn given_the_stored_recipes_when_building_plans_then_every_word_keeps_its_place() {
    for (row, text) in cases(REFERENCE).iter().zip(REFERENCE.lines()) {
        let words = row.plan.words().map(|word| word.to_string()).join(" ");
        assert!(
            text.starts_with(&format!("{words} = ")),
            "line {}",
            row.line
        );
    }
}
