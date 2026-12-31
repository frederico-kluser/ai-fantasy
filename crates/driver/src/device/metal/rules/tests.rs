//! A physical History command must use exactly one reviewed library.
use super::*;

fn pair(first: Rule, last: Rule) -> Vec<u8> {
    let stride = Mode::History.inputs() * 4;
    let mut rows = vec![0; stride * 2];
    rows[..4].copy_from_slice(&(first as u32).to_le_bytes());
    rows[stride..stride + 4].copy_from_slice(&(last as u32).to_le_bytes());
    rows
}

#[test]
fn given_different_libraries_when_validating_then_reject_either_order() {
    let history_first = pair(Rule::Timeline, Rule::Resident);
    let resident_first = pair(Rule::Resident, Rule::Counter);
    assert_eq!(check(2, 64, &history_first), Err(Error::Input));
    assert_eq!(check(2, 128, &resident_first), Err(Error::Input));
}

#[cfg(target_os = "macos")]
#[test]
fn given_a_mixed_frame_when_submitting_then_never_launch_the_worker() {
    let bytes = pair(Rule::Resident, Rule::Timeline);
    let absent = std::path::Path::new("absent");
    assert_eq!(
        super::super::history(absent, 2, 64, &bytes),
        Err(Error::Input)
    );
}

#[test]
fn given_a_single_class_when_admitting_then_select_the_reviewed_image() {
    let old = pair(Rule::Timeline, Rule::Counter);
    let people = pair(Rule::Resident, Rule::Resident);
    assert_eq!(admit(2, 64, &old).unwrap().1, Library::History);
    assert_eq!(admit(2, 256, &people).unwrap().1, Library::Resident);
}
