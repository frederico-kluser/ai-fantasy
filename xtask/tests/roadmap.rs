//! End-to-end checks with an isolated, entirely local history.

mod history;

use history::History;

#[test]
fn given_a_squash_when_audited_then_the_proof_is_valid_without_authorization() {
    let history = History::new();
    history.squash();

    history.accept(&["roadmap", "audit"], "1/136");
}

#[test]
fn given_an_open_pr_when_checked_then_only_review_is_allowed() {
    let history = History::new();

    history.accept(&history.pr(), "candidata RIG-01");
}

#[test]
fn given_a_different_pr_when_checked_then_the_number_must_match() {
    let history = History::new();
    let mut pr = history.pr();
    pr[4] = "17";

    history.reject(&pr, "RIG-01 pr");
}

#[test]
fn given_a_different_branch_when_checked_then_the_card_must_match() {
    let history = History::new();
    let mut pr = history.pr();
    pr[5] = "fix/mismatch";

    history.reject(&pr, "RIG-01 branch");
}

#[test]
fn given_a_report_from_another_revision_when_checked_then_the_tree_is_rejected() {
    let history = History::new();
    history.edit_proof(&history.revision, &history.base);

    history.reject(&history.pr(), "RIG-01 revision");
}

#[test]
fn given_an_extra_change_after_testing_when_checked_then_the_receipt_is_stale() {
    let history = History::new();
    history.commit("untested", "change");

    history.reject(&history.pr(), "RIG-01 tree");
}

#[test]
fn given_a_missing_attachment_when_checked_then_the_id_and_field_are_reported() {
    let history = History::new();
    history.remove_attachment();

    history.reject(&history.pr(), "RIG-01 attachment");
}

#[test]
fn given_a_replaced_attachment_when_checked_then_the_blob_is_rejected() {
    let history = History::new();
    history.commit(history::ATTACHMENT, "altered");

    history.reject(&history.pr(), "RIG-01 blob");
}

#[test]
fn given_a_rewritten_report_after_squash_when_audited_then_the_change_is_detected() {
    let history = History::new();
    history.squash();
    history.edit_proof("pass", "fail");

    history.reject(&["roadmap", "audit"], "RIG-01 decision");
}

#[test]
fn given_a_modified_checkout_when_authorizing_then_github_is_never_contacted() {
    let history = History::new();
    history.write("untracked", "change");

    history.reject(&["roadmap", "next"], "checkout");
}

#[test]
fn given_an_unrecognized_flag_when_requesting_authorization_then_usage_fails() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["roadmap", "next", "--green"])
        .output()
        .unwrap();

    assert_eq!(result.status.code(), Some(2));
}

#[test]
fn given_a_missing_row_when_checked_then_the_first_gap_and_count_are_reported() {
    History::new().reject_index(
        "| [BIO-06](<docs/planning/prompts/BIO-06.md>) | Test | BIO-05 | Aguarda | — |\n",
        "",
        "BIO-06 contagem 135/136",
    );
}

#[test]
fn given_a_skipped_requirement_when_checked_then_the_immediate_predecessor_is_named() {
    History::new().reject_card(
        "VRM-08",
        "[VRM-07](<VRM-07.md>)",
        "[VRM-06](<VRM-06.md>)",
        "requer VRM-07",
    );
}

#[test]
fn given_an_early_release_when_checked_then_the_prefix_is_rejected() {
    History::new().reject_index("Concluída | [Recibo](<docs/evaluation/2026-12-22-rig-01-gpu.md>) · [#1](https://github.com/frederico-kluser/ai-fantasy/pull/1)", "Em andamento | —", "RIG-02 prefixo");
}

#[test]
fn given_two_criteria_when_checked_then_three_are_required() {
    History::new().reject_card("DET-05", "- [ ] two", "", "critérios 2/3");
}

#[test]
fn given_a_missing_second_scenario_when_checked_then_the_test_is_named() {
    History::new().reject_card("SAV-04", "2. B", "", "T2");
}

#[test]
fn given_an_incorrect_successor_when_checked_then_the_next_id_is_named() {
    History::new().reject_card(
        "GEO-08",
        "[POP-01](<POP-01.md>)",
        "[POP-02](<POP-02.md>)",
        "sucessor POP-01",
    );
}

#[test]
fn given_a_future_dependency_when_checked_then_the_cycle_is_named() {
    History::new().reject_card(
        "DET-04",
        "[DET-03](<DET-03.md>)",
        "[DET-05](<DET-05.md>)",
        "ciclo DET-05",
    );
}

#[test]
fn given_a_repeated_id_when_checked_then_the_offending_row_is_named() {
    History::new().reject_index(
        "[GEO-03](<docs/planning/prompts/GEO-03.md>)",
        "[GEO-02](<docs/planning/prompts/GEO-02.md>)",
        "GEO-03 duplicado GEO-02",
    );
}

#[test]
fn given_two_available_tasks_when_checked_then_the_first_out_of_order_row_is_named() {
    History::new().reject_index("RIG-02 | Aguarda", "RIG-02 | Disponível", "RIG-03 prefixo");
}

#[test]
fn given_acceptance_after_failure_when_checked_then_the_gap_blocks_the_queue() {
    History::new().reject_index("RIG-02 | Aguarda", "RIG-02 | Concluída", "RIG-03 prefixo");
}

#[test]
fn given_an_incomplete_matrix_when_checked_then_the_missing_combination_is_named() {
    let history = History::new();
    history.edit_proof("T2=1/1", "T2=17/18");

    history.reject(&history.pr(), "RIG-01 T2 17/18");
}

#[test]
fn given_a_different_module_when_checked_then_the_first_consumer_is_rejected() {
    let history = History::new();
    history.edit_proof("module=none", &format!("module={}", "d".repeat(64)));

    history.reject(&history.pr(), "RIG-01 module");
}

#[test]
fn given_a_duplicate_receipt_when_checked_then_the_ambiguity_is_rejected() {
    let history = History::new();
    history.edit_proof("receipt=1", "receipt=1\nreceipt=1");

    history.reject(&history.pr(), "RIG-01 receipt");
}

#[test]
fn given_an_empty_receipt_when_checked_then_the_evidence_is_rejected() {
    let history = History::new();
    history.commit("docs/evaluation/2026-12-22-rig-01-gpu.md", "");

    history.reject(&history.pr(), "RIG-01 receipt");
}

#[test]
fn given_a_different_contract_when_checked_then_the_acceptance_is_invalid() {
    let history = History::new();
    history.edit_proof("contract=0090", "contract=0091");

    history.reject(&history.pr(), "RIG-01 contract");
}

#[test]
fn given_an_unknown_protocol_when_checked_then_the_acceptance_is_invalid() {
    let history = History::new();
    history.edit_proof("protocol=1", "protocol=2");

    history.reject(&history.pr(), "RIG-01 protocol");
}

#[test]
fn given_an_outdated_base_when_checked_then_the_receipt_is_rejected() {
    let history = History::new();
    history.edit_proof(&history.base, &history.revision);

    history.reject(&history.pr(), "RIG-01 base");
}

#[test]
fn given_seventeen_combinations_and_an_omission_when_checked_then_the_exact_missing_case_is_named()
{
    let history = History::new();
    history.omit_seven();

    history.reject(&history.pr(), "RIG-01 T2 17/18 T2.7");
}

#[test]
fn given_an_extra_report_when_checked_then_the_unlinked_proof_is_rejected() {
    let history = History::new();
    history.commit("docs/evaluation/2026-12-23-rig-01-gpu.md", "unlinked");

    history.reject(&history.pr(), "receipt duplicado");
}

#[test]
fn given_a_later_documentation_edit_when_auditing_then_a_report_stays_immutable() {
    let history = History::new();
    history.squash();
    history.edit_proof("```text", "edit\n```text");

    history.reject(&["roadmap", "audit"], "RIG-01 receipt alterado");
}

#[test]
fn given_an_empty_criterion_mapping_when_checked_then_the_field_is_named() {
    let history = History::new();
    history.edit_proof("A2=T2", "A2=");

    history.reject(&history.pr(), "RIG-01 A2");
}

#[test]
fn given_a_rewritten_acceptance_test_when_reviewed_then_the_original_card_is_required() {
    let history = History::new();
    history.edit("docs/planning/prompts/RIG-01.md", "2. B", "2. weakened");

    history.reject(&history.pr(), "RIG-01 ficha da base");
}

#[test]
fn given_an_unversioned_root_when_audited_then_the_repository_exit_code_is_returned() {
    let path = std::env::temp_dir().join(format!("empty-root-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["roadmap", "audit"])
        .current_dir(&path)
        .env("GIT_CEILING_DIRECTORIES", path.parent().unwrap())
        .output()
        .unwrap();
    std::fs::remove_dir(path).unwrap();

    assert_eq!(output.status.code(), Some(4), "{output:?}");
}
