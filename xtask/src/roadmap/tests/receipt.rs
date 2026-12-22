//! First two reviewed receipts have historical, immutable attachment formats.

use super::super::{index::Link, receipt::Proof};

const ONE: &str = include_str!("../../../../docs/evaluation/2026-12-22-rig-01-gpu.md");
const TWO: &str = include_str!("../../../../docs/evaluation/2026-12-22-rig-02-gpu.md");
const RAW_ONE: &str = include_str!("../../../../docs/evaluation/2026-12-22-rig-01-gpu.txt");
const RAW_TWO: &str = include_str!("../../../../docs/evaluation/2026-12-22-rig-02-gpu.txt");

fn read(id: &str, pr: &str, text: &str) -> Result<Proof, String> {
    let path = format!("docs/evaluation/2026-12-22-{}-gpu.md", id.to_lowercase());
    Proof::parse(
        id,
        &Link {
            path,
            number: pr.into(),
        },
        text,
    )
}

#[test]
fn given_the_documentary_baseline_when_reviewed_then_the_final_run_is_confirmed() {
    let evidence = read("RIG-01", "160", ONE).unwrap();

    assert!(evidence.verify("RIG-01", RAW_ONE).is_ok());
}

#[test]
fn given_the_cross_build_when_reviewed_then_the_archived_module_is_confirmed() {
    let evidence = read("RIG-02", "162", TWO).unwrap();

    assert!(evidence.verify("RIG-02", RAW_TWO).is_ok());
}

#[test]
fn given_a_reused_documentary_attachment_when_checked_then_another_id_is_blocked() {
    let evidence = read("RIG-01", "160", ONE).unwrap();

    assert!(evidence.verify("RIG-02", RAW_ONE).is_err());
}

#[test]
fn given_a_reused_cross_build_attachment_when_checked_then_another_id_is_blocked() {
    let evidence = read("RIG-02", "162", TWO).unwrap();

    assert!(evidence.verify("RIG-03", RAW_TWO).is_err());
}

#[test]
fn given_a_substituted_device_artifact_when_checked_then_the_module_is_named() {
    let report = TWO.replace("module=929", "module=abc");
    let evidence = read("RIG-02", "162", &report).unwrap();

    assert_eq!(evidence.verify("RIG-02", RAW_TWO).unwrap_err(), "module");
}

#[test]
fn given_a_duplicate_field_when_parsing_then_the_record_is_invalid() {
    let report = ONE.replace(
        "profile=documentation",
        "profile=documentation\nprofile=host",
    );

    assert!(read("RIG-01", "160", &report).is_err());
}

#[test]
fn given_a_missing_profile_when_parsing_then_the_record_is_invalid() {
    let report = ONE.replace("profile=documentation", "profile=");

    assert!(read("RIG-01", "160", &report).is_err());
}

#[test]
fn given_an_empty_population_when_parsing_then_zero_of_zero_is_invalid() {
    let report = ONE.replace("T1=203/203", "T1=0/0");

    assert!(read("RIG-01", "160", &report).is_err());
}

fn verify_cases(tail: &str) -> Result<(), String> {
    let summary = ONE
        .replace("bc66862607", "ab66862607")
        .replace("203/203", "1/1")
        .replace("8/8", "1/1")
        .replace("7/7", "1/1");
    let evidence = read("RIG-01", "160", &summary).unwrap();
    let raw = format!(
        "id=RIG-01\nrevision={}\nmodule=none\nT1.1=pass a\nT2.1=pass b\nT3.1=pass c\n{tail}",
        evidence.revision
    );
    evidence.verify("RIG-01", &raw)
}

#[test]
fn given_verbose_output_after_the_matrix_when_verifying_then_unambiguous_records_pass() {
    assert!(verify_cases("Trial 1\nCoverage=100").is_ok());
}

#[test]
fn given_a_second_revision_in_raw_output_when_verifying_then_ambiguity_fails() {
    assert!(verify_cases("revision=other").is_err());
}

#[test]
fn given_an_extra_outcome_when_verifying_then_the_unplanned_case_fails() {
    assert!(verify_cases("T2.2=pass extra").is_err());
}
