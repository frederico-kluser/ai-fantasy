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
fn given_a_mill_when_planning_the_journal_then_the_deadline_limits_the_batch() {
    let mode = Mode::Milling;
    assert_eq!(mode.inputs(), 1024);
    assert_eq!(mode.stride(), 2048);
    assert_eq!(mode.limit(), 512);
    assert!(!mode.cooperative());
    assert_eq!(mode.limit() as usize * mode.stride() * 4, LIMIT / 4);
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

#[test]
fn given_eight_actors_when_forged_then_all_drafts_and_private_events_fit() {
    let mode = Mode::Cast;
    assert_eq!(mode.inputs(), 4_096);
    assert_eq!(mode.limit(), 128);
    assert!(mode.cooperative());
    assert_eq!(mode.values(), 20_460);
    assert!(mode.workspace() + 3_528 <= mode.stride() - 16);
    assert_eq!(Mode::from_tag(35), Some(mode));
}

fn assert_scene_geometry(mode: Mode) {
    assert_eq!(Mode::from_tag(mode as u32), Some(mode));
    assert!(mode.cooperative());
    assert_eq!(mode.limit(), 32);
    assert_eq!(mode.inputs(), 32_768);
    assert_eq!(mode.values(), 32_748);
    assert_eq!(mode.workspace(), 65_536);
    assert_eq!(mode.limit() as usize * mode.stride() * 4, LIMIT);
    assert_eq!(mode.status() + 2 + mode.values(), mode.workspace());
}

#[test]
fn given_a_social_decision_when_initialized_then_every_temporary_has_a_private_slot() {
    assert_scene_geometry(Mode::Floor);
    assert_scene_geometry(Mode::Voice);
    assert_scene_geometry(Mode::Response);
    assert_scene_geometry(Mode::Impact);
    assert_scene_geometry(Mode::Chronicle);
    assert_scene_geometry(Mode::Interval);
    assert_scene_geometry(Mode::Reunion);
    assert_scene_geometry(Mode::Insight);
    assert_scene_geometry(Mode::Menu);
    assert_scene_geometry(Mode::Utility);
    assert_scene_geometry(Mode::Verdict);
    assert_scene_geometry(Mode::Direction);
    assert_scene_geometry(Mode::March);
}
