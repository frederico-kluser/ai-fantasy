//! Fixed transfer sizes before opening a device.
use hermeneutic_schema::batch::{LIMIT, Mode};

#[test]
fn given_a_budget_when_planning_the_grid_then_private_workspaces_never_overlap() {
    let mode = Mode::Budget;
    assert!(mode.cooperative());
    assert_eq!(mode.inputs(), 256);
    assert_eq!(mode.stride(), 32768);
    assert_eq!(mode.limit() as usize * mode.stride() * 4, LIMIT);
    assert_eq!(Mode::from_tag(mode as u32), Some(mode));
}

#[test]
fn given_a_mill_when_planning_the_journal_then_all_sections_fit_in_one_launch() {
    let mode = Mode::Milling;
    assert_eq!(mode.inputs(), 1024);
    assert_eq!(mode.stride(), 2048);
    assert_eq!(mode.limit(), 2048);
    assert!(!mode.cooperative());
    assert_eq!(mode.limit() as usize * mode.stride() * 4, LIMIT);
    assert_eq!(Mode::from_tag(mode as u32), Some(mode));
}
