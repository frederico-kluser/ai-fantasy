use super::*;

// Immutable raw observations, never loaded by the GPU library.
const PRIOR: &str = include_str!("../../../../docs/evaluation/2026-12-30-vrm-07-sim.txt");

fn plain() -> &'static str {
    reference(PRIOR).unwrap()
}

fn checked() -> String {
    let mut result = String::new();
    for (i, line) in plain().lines().enumerate() {
        let width = [64, 128, 256][i / 110];
        let name = match i % 110 {
            0 => Some("dispatch"),
            1 | 5 | 7 | 9 | 11 => Some("memory"),
            n @ 79..=107 if n % 2 == 1 => Some("memory"),
            109 => Some("draws"),
            _ => None,
        };
        if let Some(name) = name {
            result.push_str(&format!(
                "Metal shader_validation=enabled entry=hc_{name}_v1 width={width}\n"
            ));
        }
        result.push_str(line);
        result.push('\n');
    }
    result
}

#[test]
fn given_three_widths_when_comparing_different_clocks_then_validate_the_logical_series() {
    let updated = checked().replacen("grant_us=56694", "grant_us=56693", 1);
    assert_ne!(checked(), updated);
    assert!(compare(plain(), &updated, plain()).is_ok());
}

#[test]
fn given_no_instrumentation_when_claiming_shader_validation_then_refuse() {
    assert!(compare(plain(), plain(), plain()).is_err());
}

#[test]
fn given_a_missing_pipeline_when_another_is_duplicated_then_refuse_the_record() {
    let wrong = checked().replacen("hc_memory_v1 width=128", "hc_memory_v1 width=64", 1);
    assert!(compare(plain(), &wrong, plain()).is_err());
}

#[test]
fn given_two_identically_damaged_runs_when_compared_then_the_reference_still_catches_them() {
    let bad = |s: &str| s.replacen("event=39 ", "event=38 ", 1);
    assert!(compare(&bad(plain()), &bad(&checked()), plain()).is_err());
}

#[test]
fn given_a_metal_diagnostic_when_comparing_then_never_ignore_it() {
    let bad = checked() + "Shader Validation Error\n";
    assert!(compare(plain(), &bad, plain()).is_err());
}

#[test]
fn given_a_late_completion_when_ignoring_clock_variation_then_still_enforce_the_deadline() {
    let bad = checked().replacen("max_us=1079", "max_us=100001", 1);
    assert!(compare(plain(), &bad, plain()).is_err());
}

#[test]
fn given_a_truncated_last_block_when_comparing_then_report_the_gap() {
    let data = checked();
    let partial = data.split("event=64 ").next().unwrap();
    assert!(compare(plain(), partial, plain()).is_err());
}

#[test]
fn given_correct_markers_when_detached_from_their_jobs_then_reject_the_capture() {
    let detached = checked().replacen(
        "Metal shader_validation=enabled entry=hc_dispatch_v1 width=64\nMetal device=Apple M1 job=1 rows=1025 width=64",
        "Metal device=Apple M1 job=1 rows=1025 width=64\nMetal shader_validation=enabled entry=hc_dispatch_v1 width=64", 1);
    assert_ne!(checked(), detached);
    assert!(compare(plain(), &detached, plain()).is_err());
}

#[test]
fn given_a_successful_control_when_reaped_after_ten_seconds_then_reject_the_trace() {
    let late = checked().replacen("exit_us=78745", "exit_us=10000001", 1);
    assert_ne!(late, checked());
    assert!(compare(plain(), &late, plain()).is_err());
}

#[test]
fn given_a_diagnostic_hidden_between_duplicate_reports_when_checked_then_reject_the_line() {
    let log = checked();
    let row = log
        .lines()
        .find(|s| s.starts_with("Metal pressure "))
        .unwrap();
    let extra = log.replacen(row, &format!("{row} error {row}"), 1);
    assert!(compare(plain(), &extra, plain()).is_err());
}
