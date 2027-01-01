use super::History;

const DAG: &str = "<!-- poc:begin -->
| ID | Entrega | Requer | Estado | Evidência |
| --- | --- | --- | --- | --- |
| MAP-01 | Mapa | — | Pendente | — |
| FAL-01 | Diálogo | — | Pendente | — |
| RIT-01 | Simular | MAP-01, VRM-08 | Pendente | — |
<!-- poc:end -->";

fn migrate() -> History {
    let mut history = History::new();
    history.squash();
    history.base = history.git(&["rev-parse", "HEAD"]);
    history.git(&["mv", "ROADMAP.md", "ROADMAP-native.md"]);
    history.commit("ROADMAP.md", DAG);
    history
}

fn proposal<'a>(history: &'a History, branch: &'a str) -> [&'a str; 6] {
    let mut args = history.pr();
    args[5] = branch;
    args
}

#[test]
fn given_a_migration_when_reviewed_then_the_archive_and_both_roots_are_checked() {
    let history = migrate();
    history.accept(&proposal(&history, "docs/society"), "MAP-01, FAL-01");
    history.accept(&["roadmap", "audit"], "1/136");
}

// Archive matrix: preserve receipts at the move, reject stale paths and duplicate indexes.
const ARCHIVE: &str = "docs/planning/archive/ROADMAP-native.md";

fn archive() -> History {
    let mut history = migrate();
    history.base = history.git(&["rev-parse", "HEAD"]);
    let index = history.git(&["show", "HEAD:ROADMAP-native.md"]);
    std::fs::create_dir_all(history.dir.join("docs/planning/archive")).unwrap();
    history.git(&["mv", "ROADMAP-native.md", ARCHIVE]);
    let moved = index
        .replace("docs/planning/prompts/", "../prompts/")
        .replace("docs/evaluation/", "../../evaluation/");
    history.commit(ARCHIVE, &moved);
    history
}

#[test]
fn given_an_archive_move_when_reviewed_then_prior_squashes_and_the_dag_survive() {
    let history = archive();
    history.accept(&proposal(&history, "docs/archive"), "acervo 1/136");
    history.accept(&["roadmap", "audit"], "disponíveis · MAP-01, FAL-01");
}

#[test]
fn given_an_archive_move_when_a_receipt_still_uses_the_root_then_reject_the_link() {
    let history = archive();
    history.edit(ARCHIVE, "../../evaluation/", "docs/evaluation/");
    history.reject(&["roadmap", "audit"], "caminho do acervo");
}

#[test]
fn given_an_archive_move_when_a_card_still_uses_the_root_then_reject_the_link() {
    let history = archive();
    history.edit(ARCHIVE, "../prompts/", "docs/planning/prompts/");
    history.reject(&["roadmap", "audit"], "caminho do acervo");
}

#[test]
fn given_an_archive_move_when_the_root_copy_remains_then_reject_the_ambiguity() {
    let history = archive();
    let copy = history.git(&["show", "HEAD~1:ROADMAP-native.md"]);
    history.commit("ROADMAP-native.md", &copy);
    history.reject(&["roadmap", "audit"], "índice nativo duplicado");
}

#[test]
fn given_a_missing_proof_when_checked_then_completion_fails() {
    let history = migrate();
    let task = "Concluída | [Prova](<docs/evaluation/poc/MAP-01.md>)";
    history.edit("ROADMAP.md", "Pendente | —", task);
    history.reject(&["roadmap", "audit"], "MAP-01.md");
}

#[test]
fn given_a_migrated_plan_when_removed_then_audit_fails() {
    let history = migrate();
    history.commit("ROADMAP.md", "# Sem grafo");
    history.reject(&["roadmap", "audit"], "DAG");
}

#[test]
fn given_two_independent_tasks_when_advanced_in_one_pr_then_review_fails() {
    let mut history = migrate();
    history.base = history.git(&["rev-parse", "HEAD"]);
    history.commit("ROADMAP.md", &DAG.replace("— | Pendente", "— | Em curso"));
    history.reject(&proposal(&history, "feat/map-01-input"), "uma tarefa");
}

#[test]
fn given_one_task_when_started_then_its_sibling_remains_available() {
    let mut history = migrate();
    history.base = history.git(&["rev-parse", "HEAD"]);
    history.edit("ROADMAP.md", "Pendente", "Em curso");
    history.accept(
        &proposal(&history, "feat/map-01-input"),
        "disponíveis · FAL-01",
    );
}

const DONE: &str = "Concluída | [Prova](<docs/evaluation/poc/MAP-01.md>)";
const PROOF: &str = "# MAP-01\n\nPerfil host\n\n- T1 · mapa\n- T2 · rotas\n- T3 · cenário";

fn complete(report: &str) -> History {
    let mut history = migrate();
    history.base = history.git(&["rev-parse", "HEAD"]);
    history.write("docs/evaluation/poc/MAP-01.md", report);
    history.edit("ROADMAP.md", "Pendente | —", DONE);
    history
}

#[test]
fn given_a_complete_report_when_reviewed_then_only_the_host_task_can_close() {
    let history = complete(PROOF);
    history.accept(
        &proposal(&history, "feat/map-01-input"),
        "disponíveis · FAL-01",
    );
    history.reject(&proposal(&history, "feat/fal-01-input"), "branch da tarefa");
}

#[test]
fn given_a_missing_scenario_when_completing_then_the_report_is_rejected() {
    let history = complete(&PROOF.replace("T3", "T2"));
    history.reject(&["roadmap", "audit"], "MAP-01 T3");
}

#[test]
fn given_a_device_task_when_unlinked_from_memory_then_the_transition_is_rejected() {
    let mut history = migrate();
    history.base = history.git(&["rev-parse", "HEAD"]);
    history.edit("ROADMAP.md", "MAP-01, VRM-08", "MAP-01");
    history.reject(&proposal(&history, "docs/dependencies"), "VRM-08");
}

#[test]
fn given_a_completed_task_when_changing_its_evidence_then_reject_the_edit() {
    let mut history = complete(PROOF);
    history.base = history.git(&["rev-parse", "HEAD"]);
    history.edit("docs/evaluation/poc/MAP-01.md", "mapa", "edição");
    history.reject(&proposal(&history, "docs/edit-report"), "prova alterada");
}
