//! Shared historical vectors run through the selected local device.
use super::{Case, cases, pairs};
use hermeneutic_core::{Call, Decision, LocalGpu, Rule};
use hermeneutic_driver::device::metal::supports;
use std::ffi::OsStr;

fn references() -> Vec<Case> {
    cases(include_str!("../../../../eval/native/history.txt"))
        .into_iter()
        .filter(|row| supports(row.call.rule()))
        .collect()
}

// Only the last field differs. A comparison of keys alone would report
// two equal records. The second line requests an invalid zero cut.
fn branch_boundaries() -> Vec<Case> {
    cases(
        "8 1 1 2 1 10 11 1 12 13 2 1 2 3 4 2 1 2 3 9 => 0 1 2 3 4 10 11
         8 1 1 0 1 10 11 1 12 13 2 1 2 3 4 2 1 2 3 9 => 3",
    )
}

fn missing_pairs(rows: &[Case]) -> Vec<Case> {
    let mut controls = pairs(rows, supports);
    // Keep the declared row count, but remove the final word of the right
    // table. The GPU must reject it without borrowing from its valid neighbor.
    for [short, valid] in controls.as_chunks_mut::<2>().0 {
        if valid.call.rule() == Rule::Branch {
            short.input.clone_from(&valid.input);
            short.input.pop().expect("branch table");
            short.call = Call::new(Rule::Branch, &short.input).unwrap();
        }
    }
    controls
}

fn matches_reference(decision: &Decision, case: &Case) -> bool {
    let status = decision.refusal.map_or(0, |error| error as u32);
    decision.rule == case.call.rule()
        && status == case.expected[0]
        && decision.values == case.expected[1..]
}

fn compare(gpu: &LocalGpu, cases: &[Case], width: u32, count: usize) {
    let rows = cases.iter().rev().cycle().take(count);
    let calls = rows
        .clone()
        .map(|case| case.call.clone())
        .collect::<Vec<_>>();
    let output = gpu.evaluate(&calls, width).expect("local GPU");
    assert_eq!(output.len(), count);
    for (decision, case) in output.iter().zip(rows) {
        assert!(
            matches_reference(decision, case),
            "line {} expected {:?} {:?}, received {decision:?}",
            case.line,
            case.call.rule(),
            case.expected
        );
    }
}

pub(super) fn check(binary: &OsStr) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(binary, root).expect("local supervisor");
    let rows = references();
    let controls = missing_pairs(&rows);
    let boundaries = branch_boundaries();
    for width in [64, 128, 256] {
        compare(&gpu, &rows, width, rows.len());
        compare(&gpu, &controls, width, controls.len());
        compare(&gpu, &boundaries, width, boundaries.len());
        compare(&gpu, &rows, width, 1025);
        println!(
            "{:?} history width={width} references={} controls={} branch_edges={} mixed=1025 verified",
            gpu.backend(),
            rows.len(),
            controls.len(),
            boundaries.len()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermeneutic_core::Refusal;

    #[test]
    fn given_the_local_history_subset_when_loading_then_every_frozen_case_is_present() {
        let rows = references();
        assert_eq!(rows.len(), 50);
        assert_eq!(rows.iter().filter(|case| case.expected[0] != 0).count(), 20);
        let pairs = missing_pairs(&rows);
        assert_eq!(pairs.len(), 26);
        let (pairs, extra) = pairs.as_chunks::<2>();
        assert!(extra.is_empty());
        let selected: Vec<_> = pairs.iter().map(|pair| pair[1].call.rule()).collect();
        assert_eq!(
            selected,
            [
                Rule::Draw,
                Rule::Counter,
                Rule::Branch,
                Rule::Reconstruct,
                Rule::Join,
                Rule::Reflection,
                Rule::Timeline,
                Rule::Geography,
                Rule::Resident,
                Rule::Planning,
                Rule::Production,
                Rule::Encounter,
                Rule::Trade,
            ]
        );
    }

    #[test]
    fn given_the_control_pairs_when_preparing_then_only_branch_uses_a_short_table() {
        let controls = missing_pairs(&references());
        let pairs = controls.as_chunks::<2>().0;
        let original = [0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
            .map(|i| super::super::tests::controlled_rule(&pairs[i]));
        assert_eq!(
            original,
            [
                Rule::Draw,
                Rule::Counter,
                Rule::Reconstruct,
                Rule::Join,
                Rule::Reflection,
                Rule::Timeline,
                Rule::Geography,
                Rule::Resident,
                Rule::Planning,
                Rule::Production,
                Rule::Encounter,
                Rule::Trade,
            ]
        );
        let [short, full] = &pairs[2];
        assert_eq!(full.call.rule(), Rule::Branch);
        assert_eq!(full.expected, [0, 1, 2, 1, 2, 12, 13]);
        assert_eq!(&full.input[14..], [2, 1, 2, 5, 6]);
        assert_eq!(short.input, full.input[..18]);
        assert_eq!(
            short.call,
            Call::new(Rule::Branch, &full.input[..18]).unwrap()
        );
        assert_eq!(short.expected, [Refusal::Invalid as u32]);
    }

    #[test]
    fn given_branches_when_loading_then_keep_both_cuts_and_the_conflict() {
        let rows = references();
        let outputs: Vec<_> = rows
            .iter()
            .filter(|row| row.call.rule() == Rule::Branch)
            .map(|row| row.expected.as_slice())
            .collect();
        assert_eq!(
            outputs,
            [
                &[0, 1, 2, 1, 2, 12, 13][..],
                &[0, 2, u32::MAX, 3, 4, 10, 11],
                &[Refusal::Conflict as u32],
            ]
        );
    }

    #[test]
    fn given_modified_branch_controls_when_comparing_then_reject_changed_values_or_status() {
        let controls = missing_pairs(&references());
        let [short, full] = &controls.as_chunks::<2>().0[2];
        let mut accepted = Decision {
            rule: Rule::Branch,
            refusal: None,
            values: vec![1, 2, 1, 2, 12, 13],
        };
        let rejected = Decision {
            rule: Rule::Branch,
            refusal: Some(Refusal::Conflict),
            values: vec![],
        };
        assert!(matches_reference(&accepted, full));
        accepted.values[5] ^= 1;
        assert!(!matches_reference(&accepted, full));
        assert!(!matches_reference(&rejected, short));
    }

    #[test]
    fn given_equal_first_fields_when_checking_branch_then_the_second_field_can_disagree() {
        let controls = branch_boundaries();
        assert_eq!(controls.len(), 2);
        assert_eq!(controls[0].call.rule(), Rule::Branch);
        assert_eq!(&controls[0].input[9..], [2, 1, 2, 3, 4, 2, 1, 2, 3, 9]);
        assert_eq!(controls[0].expected, [0, 1, 2, 3, 4, 10, 11]);
        assert_eq!(controls[1].input[2], 0);
        assert_eq!(controls[1].expected, [Refusal::Missing as u32]);
    }
}
