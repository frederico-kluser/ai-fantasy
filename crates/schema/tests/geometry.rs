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
