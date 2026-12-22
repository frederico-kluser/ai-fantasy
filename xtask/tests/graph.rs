//! Normalized Cargo graph regressions.
use xtask::graph::verify;

const ENGINE: &str = "engine v0.0.0 (./crates/engine) | MIT";
const TOOL: &str = "xtask v0.0.0 (./xtask) | MIT";

#[test]
fn given_identical_inventories_when_compared_then_the_graph_passes() {
    assert!(verify("host", ENGINE, ENGINE).is_ok());
}

#[test]
fn given_a_forbidden_dependency_when_compared_then_the_first_extra_line_is_reported() {
    let actual = format!("{ENGINE}\n{TOOL}");

    assert_eq!(verify("host", ENGINE, &actual).unwrap_err().line, 2);
}

#[test]
fn given_an_omitted_dependency_when_compared_then_the_first_missing_line_is_reported() {
    let expected = format!("{ENGINE}\n{TOOL}");

    assert_eq!(verify("device", &expected, ENGINE).unwrap_err().line, 2);
}

#[test]
fn given_a_substitution_when_compared_then_the_target_and_first_change_are_reported() {
    let mismatch = verify("device", ENGINE, TOOL).unwrap_err();

    assert_eq!(mismatch.target, "device");
    assert_eq!(mismatch.line, 1);
}

#[test]
fn given_no_inventory_when_compared_then_the_empty_graph_is_not_accepted() {
    assert!(verify("host", "", "").is_err());
}
