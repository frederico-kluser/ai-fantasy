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

fn functional(change: (&str, &str), raw_change: (&str, &str)) -> Result<(), String> {
    let path = "docs/evaluation/2026-12-28-vrm-01-sim.md";
    let link = Link {
        path: path.into(),
        number: "173".into(),
    };
    let revision = "a".repeat(40);
    let sha = "b".repeat(64);
    let report = format!(
        "```text\nfunctional=1\nid=VRM-01\nprotocol=2\ncontract=0090\npr=173\nbase={revision}\n\
        revision={revision}\ntree={revision}\nprofile=PantheonSim/0.2.3\nmodule={sha}\n\
        attachment=docs/evaluation/2026-12-28-vrm-01-sim.txt\nblob={revision}\n\
        T1=1/1\nT2=1/1\nT3=1/1\nnegative=1/1\nrtx=T3 peaks\ndecision=checked\n```"
    );
    let raw = format!(
        "id=VRM-01\nrevision={revision}\nmodule={sha}\nprofile=PantheonSim/0.2.3\n\
        T1.1=pass a\nT2.1=pass b\nT3.1=pass c\nnegative.1=pass detected\n"
    );
    let proof = Proof::parse("VRM-01", &link, &report.replace(change.0, change.1))?;
    proof.verify("VRM-01", &raw.replace(raw_change.0, raw_change.1))
}

const SAME: (&str, &str) = ("unchanged", "unchanged");

#[test]
fn given_complete_functional_cases_when_checked_then_the_simulator_is_identified() {
    assert!(functional(SAME, SAME).is_ok());
}

#[test]
fn given_incomplete_simulation_when_checked_then_the_missing_case_is_named() {
    assert!(
        functional(("T3=1/1", "T3=1/2"), SAME)
            .unwrap_err()
            .contains("T3.2")
    );
}

#[test]
fn given_a_missing_negative_control_when_checked_then_simulation_cannot_advance() {
    assert!(functional(SAME, ("negative.1=pass detected", "")).is_err());
}

#[test]
fn given_a_simulator_without_a_version_when_checked_then_the_profile_fails() {
    let change = ("PantheonSim/0.2.3", "PantheonSim");
    assert!(functional(change, change).is_err());
}

#[test]
fn given_missing_hardware_obligations_when_checked_then_the_record_fails() {
    assert!(functional(("rtx=T3 peaks", "rtx="), SAME).is_err());
}

#[test]
fn given_a_gpu_pass_in_a_functional_file_when_checked_then_the_status_fails() {
    assert!(functional(("decision=checked", "decision=pass"), SAME).is_err());
}

#[test]
fn given_mixed_reports_when_checked_then_neither_is_accepted() {
    assert!(functional(("```text", "receipt=1\n```text"), SAME).is_err());
}
