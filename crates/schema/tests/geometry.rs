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

use hermeneutic_schema::program;

// A program may lend each block its own inner row. The physical
// allocation stays within the single batch budget, including both fences.
#[test]
fn given_a_resident_scene_when_sizing_then_both_frames_fit() {
    let mode = Mode::Play;
    assert_eq!(mode.inputs(), 65536);
    assert_eq!(mode.limit(), 8);
    assert_eq!(mode.stride(), 524288);
    assert_eq!(mode.values(), 131052);
    assert_eq!(mode.limit() as usize * 4 * mode.stride(), LIMIT);
    assert_eq!(mode.workspace() + 196592, program::SLOT);
    assert_eq!(program::SLOT + Mode::Floor.stride() + 16, mode.stride());
}
#[test]
fn given_a_phase_when_dispatched_then_only_approved_inner_rows_are_visible() {
    assert_eq!(program::decode(Mode::Floor, 0x8000_0503, 0), Some(3));
    assert_eq!(program::decode(Mode::Floor, 0x8000_0503, 1), None);
    assert_eq!(program::decode(Mode::Floor, 0x8000_0503, 2), Some(3));
    assert_eq!(program::decode(Mode::Floor, 0x8000_0503, 3), None);
    assert_eq!(program::decode(Mode::March, 0x8000_ff08, 7), Some(8));
    assert_eq!(program::decode(Mode::Play, 0x8000_0101, 0), None);
    assert_eq!(program::decode(Mode::Village, 0x8000_0101, 0), None);
}
#[test]
fn given_a_forged_grid_when_decoded_then_the_inner_launch_is_refused() {
    assert_eq!(program::decode(Mode::Floor, 1, 0), None);
    assert_eq!(program::decode(Mode::Floor, 0x8000_0109, 0), None);
    assert_eq!(program::decode(Mode::Floor, 0x8000_0100, 0), None);
    assert_eq!(program::decode(Mode::Floor, 0x8000_0301, 0), None);
    assert_eq!(program::decode(Mode::Floor, 0x8001_0101, 0), None);
    assert_eq!(program::decode(Mode::Floor, 0x8000_0101, u32::MAX), None);
}

#[test]
fn given_a_seed_when_opening_a_script_then_only_the_selected_cast_is_generated() {
    assert_eq!(program::decode(Mode::Cast, 0x8000_0503, 0), Some(3));
    assert_eq!(program::decode(Mode::Cast, 0x8000_0503, 1), None);
    assert_eq!(program::decode(Mode::Credit, 0x8000_0503, 2), None);
    assert!(program::SLOT + Mode::Cast.stride() <= Mode::Play.stride() - 16);
}

#[test]
fn given_a_campaign_when_reopened_then_only_the_active_groups_use_reunion() {
    assert_eq!(program::decode(Mode::Reunion, 0x8000_0503, 0), Some(3));
    assert_eq!(program::decode(Mode::Reunion, 0x8000_0503, 1), None);
    assert_eq!(program::decode(Mode::Reunion, 0x8000_0503, 2), Some(3));
    assert_eq!(program::decode(Mode::Reunion, 0x8000_0503, 3), None);
    assert!(program::SLOT + Mode::Reunion.stride() <= Mode::Play.stride() - 16);
}

#[test]
fn given_a_scalar_helper_when_dispatched_inside_a_scene_then_only_lane_zero_owns_each_row() {
    use hermeneutic_schema::program;
    assert_eq!(program::owner(Mode::Daily, 0x8000_0503, 0, 0), Some(3));
    assert_eq!(program::owner(Mode::Daily, 0x8000_0503, 0, 1), None);
    assert_eq!(program::owner(Mode::Settlement, 0x8000_0503, 1, 0), None);
    assert_eq!(program::owner(Mode::Home, 0x8000_0503, 2, 0), Some(3));
    assert_eq!(program::owner(Mode::Credit, 0x8000_0503, 2, 0), None);
    assert_eq!(program::owner(Mode::Floor, 0x8000_0503, 2, 63), Some(3));
    assert_eq!(program::owner(Mode::Interval, 0x8000_0503, 2, 63), Some(3));
}

#[test]
fn given_a_month_when_opening_then_it_uses_a_separate_fixed_set_of_helpers() {
    use hermeneutic_schema::{program, rule::Rule};
    assert_eq!(Rule::Month.mode(), Mode::Month);
    assert_eq!(Mode::from_tag(50), Some(Mode::Month));
    assert_eq!(Mode::Month.limit(), 8);
    assert_eq!(Mode::Month.stride(), Mode::Play.stride());
    assert_eq!(
        program::modules(Mode::Month),
        [
            Mode::Cast,
            Mode::Reunion,
            Mode::Daily,
            Mode::Home,
            Mode::Settlement,
            Mode::Interval
        ]
    );
    assert!(!program::modules(Mode::Play).contains(&Mode::Daily));
    assert!(program::modules(Mode::Home).is_empty());
}
