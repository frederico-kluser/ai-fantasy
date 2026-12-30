//! Shared historical vectors run through the selected local device.
use super::{Case, cases, pairs};
use hermeneutic_core::LocalGpu;
use hermeneutic_driver::device::metal::supports;
use std::ffi::OsStr;

fn references() -> Vec<Case> {
    cases(include_str!("../../../../eval/native/history.txt"))
        .into_iter()
        .filter(|row| supports(row.call.rule()))
        .collect()
}

fn missing_pairs(rows: &[Case]) -> Vec<Case> {
    pairs(rows, supports)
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
        assert_eq!(decision.rule, case.call.rule(), "line {}", case.line);
        let status = decision.refusal.map_or(0, |error| error as u32);
        assert_eq!(status, case.expected[0], "status at line {}", case.line);
        assert_eq!(decision.values, &case.expected[1..], "line {}", case.line);
    }
}

pub(super) fn check(binary: &OsStr) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(binary, root).expect("local supervisor");
    let rows = references();
    let controls = missing_pairs(&rows);
    for width in [64, 128, 256] {
        compare(&gpu, &rows, width, rows.len());
        compare(&gpu, &controls, width, controls.len());
        compare(&gpu, &rows, width, 1025);
        println!(
            "{:?} history width={width} references={} controls={} mixed=1025 verified",
            gpu.backend(),
            rows.len(),
            controls.len()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermeneutic_core::Rule;

    #[test]
    fn given_the_local_history_subset_when_loading_then_every_frozen_case_is_present() {
        let rows = references();
        assert_eq!(rows.len(), 19);
        assert_eq!(rows.iter().filter(|case| case.expected[0] != 0).count(), 6);
        let pairs = missing_pairs(&rows);
        let (pairs, extra) = pairs.as_chunks();
        assert!(extra.is_empty());
        let selected: Vec<_> = pairs
            .iter()
            .map(super::super::tests::controlled_rule)
            .collect();
        assert_eq!(
            selected,
            [
                Rule::Draw,
                Rule::Counter,
                Rule::Reconstruct,
                Rule::Join,
                Rule::Reflection
            ]
        );
    }
}
