//! Pure decisions. No check, network response or remote ref is forged by the CLI.

use super::{index::Plan, live};

fn plan(len: usize, done: usize) -> Plan {
    let ids: Vec<_> = "RIG VRM DET GEO POP SAV API BIO COG TRC ORG VDA LOC ESC BAS VEL LIB"
        .split_whitespace()
        .flat_map(|s| (1..=8).map(move |n| format!("{s}-{n:02}")))
        .take(len)
        .collect();
    let mut text = String::new();
    let mut prior = "—";
    for (i, id) in ids.iter().enumerate() {
        let file = format!("docs/evaluation/2026-12-22-{}-gpu.md", id.to_lowercase());
        let url = format!(
            "https://github.com/frederico-kluser/ai-fantasy/pull/{}",
            i + 1
        );
        let state = match i.cmp(&done) {
            std::cmp::Ordering::Less => {
                format!("Concluída | [Recibo](<{file}>) · [#{}]({url})", i + 1)
            }
            std::cmp::Ordering::Equal => "Disponível | —".into(),
            std::cmp::Ordering::Greater => "Aguarda | —".into(),
        };
        text +=
            &format!("| [{id}](<docs/planning/prompts/{id}.md>) | Test | {prior} | {state} |\n");
        prior = id;
    }
    Plan::parse(&text, &ids).unwrap()
}

#[test]
fn given_three_rows_when_one_is_confirmed_then_only_the_second_is_available() {
    assert_eq!(plan(3, 1).first().unwrap(), "RIG-02");
}

#[test]
fn given_an_open_pr_for_two_when_reviewed_then_the_third_is_still_blocked() {
    let main = plan(3, 1);
    let pr = plan(3, 2);

    assert_eq!(pr.candidate(&main).unwrap().unwrap().id, "RIG-02");
    assert_eq!(main.first().unwrap(), "RIG-02");
}

#[test]
fn given_two_proposals_when_only_one_is_allowed_then_the_extra_row_is_named() {
    assert!(
        plan(3, 3)
            .candidate(&plan(3, 1))
            .unwrap_err()
            .contains("RIG-03")
    );
}

#[test]
fn given_a_final_candidate_when_reviewed_then_only_the_confirmed_tree_can_close() {
    let main = plan(136, 135);
    let final_tree = plan(136, 136);

    assert_eq!(final_tree.candidate(&main).unwrap().unwrap().id, "LIB-08");
    assert_eq!(main.first().unwrap(), "LIB-08");
    assert_eq!(final_tree.first().unwrap(), "encerramento");
}

#[test]
fn given_a_pending_build_when_authorizing_then_progress_stops() {
    assert!(live::build("github-actions\tin_progress\t").is_err());
}

#[test]
fn given_a_green_build_from_another_app_when_authorizing_then_progress_stops() {
    assert!(live::build("other\tcompleted\tsuccess").is_err());
}

#[test]
fn given_a_confirmed_build_when_authorizing_then_the_build_gate_passes() {
    assert!(live::build("github-actions\tcompleted\tsuccess").is_ok());
}

#[test]
fn given_a_known_regression_when_the_index_still_says_done_then_progress_stops() {
    let main = plan(3, 2);

    assert!(
        live::regressions(&main, "RIG-02\nRIG-01")
            .unwrap_err()
            .starts_with("RIG-01")
    );
}

#[test]
fn given_an_unknown_regression_id_when_authorizing_then_the_blocker_is_not_ignored() {
    assert!(live::regressions(&plan(3, 2), "wrong").is_err());
}

#[test]
fn given_no_regressions_when_authorizing_then_the_issue_gate_passes() {
    assert!(live::regressions(&plan(3, 1), "").is_ok());
}

#[test]
fn given_a_successful_squash_when_confirming_the_pr_then_the_exact_identity_is_required() {
    let answer = "MERGED\t\tmain\tbase\tbranch\tcommit\tCOMPLETED-SUCCESS";

    assert!(live::review(answer, "base", "branch", "commit").is_ok());
}

#[test]
fn given_a_review_request_when_confirming_the_pr_then_progress_stops() {
    let answer = "MERGED\tCHANGES_REQUESTED\tmain\tbase\tbranch\tcommit\tCOMPLETED-SUCCESS";

    assert!(live::review(answer, "base", "branch", "commit").is_err());
}

#[test]
fn given_an_open_pr_when_checking_live_status_then_review_is_not_integration() {
    let answer = "OPEN\tAPPROVED\tmain\tbase\tbranch\t\tCOMPLETED-SUCCESS";

    assert!(live::review(answer, "base", "branch", "commit").is_err());
}

#[test]
fn given_a_red_pr_build_when_confirming_the_pr_then_progress_stops() {
    let answer = "MERGED\tAPPROVED\tmain\tbase\tbranch\tcommit\tCOMPLETED-FAILURE";

    assert!(live::review(answer, "base", "branch", "commit").is_err());
}

#[test]
fn given_an_identical_revision_with_another_tree_when_checked_then_progress_stops() {
    assert!(live::revision("source\tdifferent\nhead\ttree", "source", "tree").is_err());
}

#[test]
fn given_a_real_revision_and_tree_when_checked_then_the_source_gate_passes() {
    assert!(live::revision("source\ttree\nhead\tfinal", "source", "tree").is_ok());
}

#[test]
fn given_a_cross_reference_in_a_legacy_row_when_counting_then_only_the_first_column_matters() {
    let text = "| [RIG-01](<docs/planning/prompts/RIG-01.md>) | Test | — | Disponível | — |\n\
        | [CUL-01 · PR #158](https://example.invalid) | See [ORG-01](<docs/planning/prompts/ORG-01.md>). |";

    assert_eq!(Plan::parse(text, &["RIG-01".into()]).unwrap().completed, 0);
}

#[test]
fn given_an_absent_review_result_when_authorizing_then_unknown_is_not_success() {
    assert!(live::review("MERGED", "base", "branch", "commit").is_err());
}

#[test]
fn given_an_injection_instead_of_a_base_oid_when_parsing_then_git_is_not_called() {
    assert!(super::check(&["pr", "--help", &"f".repeat(40), "1", "docs/task"]).is_none());
}

#[test]
fn given_a_symbolic_head_when_parsing_then_the_cli_requires_an_exact_object() {
    assert!(super::check(&["pr", &"f".repeat(40), &"G".repeat(40), "1", "docs/task"]).is_none());
}

fn blocked(evidence: &str) -> Result<Plan, String> {
    let index = format!(
        "| [RIG-01](<docs/planning/prompts/RIG-01.md>) | Test | — | Bloqueada | {evidence} |"
    );
    Plan::parse(&index, &["RIG-01".into()])
}

#[test]
fn given_a_blocker_when_the_plan_is_valid_then_no_next_id_is_available() {
    assert!(blocked("Falha documentada").unwrap().first().is_err());
}

#[test]
fn given_an_empty_blocker_when_checked_then_the_reason_is_required() {
    assert!(blocked("").is_err());
}

#[test]
fn given_a_placeholder_blocker_when_checked_then_the_reason_is_required() {
    assert!(blocked("—").is_err());
}

#[test]
fn given_an_unchanged_prefix_when_reviewed_then_no_task_is_proposed() {
    assert!(plan(3, 1).candidate(&plan(3, 1)).unwrap().is_none());
}

mod functional;
mod receipt;

#[test]
fn given_pending_transfers_when_listing_tasks_then_memory_recovery_has_to_wait() {
    let mut initial = plan(16, 14);
    initial.rows[15].state = "Bloqueada".into();
    assert!(!super::society::recovery(&initial));
}

#[test]
fn given_seven_arena_receipts_when_listing_tasks_then_offer_memory_recovery() {
    let mut paid = plan(16, 15);
    paid.rows[15].state = "Bloqueada".into();
    assert!(super::society::recovery(&paid));
}
