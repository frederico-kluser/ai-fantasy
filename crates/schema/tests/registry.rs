//! A frozen wire fingerprint, independent of the kernel and its release builder.
use hermeneutic_schema::{batch::Mode, rule::Rule};
use std::fmt::Write;

fn snapshot() -> String {
    let mut output = String::new();
    for m in (0..=255).filter_map(Mode::from_tag) {
        let label = m.entry().to_str().unwrap();
        writeln!(output, "{} {m:?} {label} /{}", m as u32, m.image()).unwrap();
    }
    for rule in (0..=255).filter_map(Rule::decode) {
        writeln!(output, "{} {rule:?} {:?}", rule as u32, rule.mode()).unwrap();
    }
    output
}

#[test]
fn given_the_old_protocol_when_attaching_then_ids_entries_and_routes_are_unchanged() {
    assert_eq!(snapshot(), include_str!("registry.txt"));
    assert_eq!(Mode::from_tag(u32::MAX), None);
    assert_eq!(Rule::decode(u32::MAX), None);
}

#[test]
fn given_a_consumer_when_listing_modes_then_the_list_matches_all_wire_tags_in_order() {
    assert_eq!(
        Mode::ALL,
        (0..=255).filter_map(Mode::from_tag).collect::<Vec<_>>()
    );
}

#[test]
fn given_a_consumer_when_listing_rules_then_reserved_tags_are_omitted() {
    assert_eq!(
        Rule::ALL,
        (0..=255).filter_map(Rule::decode).collect::<Vec<_>>()
    );
}
