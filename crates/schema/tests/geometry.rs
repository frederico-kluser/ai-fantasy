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

#[test]
fn given_a_full_map_when_allocating_then_one_team_owns_all_three_cost_buckets() {
    let mode = Mode::Space;
    assert_eq!(mode.inputs(), 1_024);
    assert!(mode.cooperative());
    assert_eq!(mode.stride(), 16_384);
    assert_eq!(mode.limit(), 256);
    assert_eq!(mode.workspace(), 4_096);
    assert!(mode.values() > 48 * 48);
    assert!(mode.status() + 2 + mode.values() <= mode.workspace());
    assert_eq!(Mode::from_tag(33), Some(mode));
}

#[test]
fn given_a_dense_scene_when_delivered_then_temporary_signals_remain_private() {
    let mode = Mode::Pulse;
    assert_eq!(mode.inputs(), 4_096);
    assert!(mode.cooperative());
    assert_eq!(mode.limit(), 64);
    assert!(mode.values() > 32_000);
    assert_eq!(mode.status() + 2 + mode.values(), mode.workspace());
    assert!(mode.workspace() + 2_048 + 24 + 4_500 < mode.stride() - 16);
}
