//! The PoC queue admits every independent pending task, in document order.

use super::Dag;

const MAP: &str = "| MAP-01 | Mapa | — | Pendente | — |";
const DONE: &str = "| NPC-01 | Fome | — | Concluída | [Prova](<docs/evaluation/poc/NPC-01.md>) |";
const SIM: &str = "| SIM-01 | Simular | MAP-01, NPC-01, VRM-08 | Pendente | — |";

fn table(rows: &str) -> String {
    format!(
        "Introdução\n<!-- poc:begin -->\n\n| ID | Entrega | Requer | Estado | Evidência |\n\
         | --- | --- | --- | --- | --- |\n{rows}\n\n<!-- poc:end -->\nReferências"
    )
}

fn parse(rows: &str) -> Result<Dag, String> {
    Dag::parse(&table(rows), false)
}

#[test]
fn given_parallel_tasks_when_ready_then_only_pending_roots_follow_document_order() {
    let rows = format!("{SIM}\n{MAP}\n{DONE}\n| API-01 | Exportar | NPC-01 | Pendente | — |");
    let dag = parse(&rows).unwrap();
    assert_eq!(dag.ready(), ["MAP-01", "API-01"]);
    assert_eq!(dag.nodes[0].deps, ["MAP-01", "NPC-01", "VRM-08"]);
    assert_eq!(dag.nodes[0].title, "Simular");
}

#[test]
fn given_a_block_when_scanning_then_only_descendants_wait() {
    let rows = format!(
        "{MAP}\n| NPC-01 | Fome | — | Bloqueada | — |\n\
         | SIM-01 | Simular | NPC-01 | Pendente | — |\n\
         | API-01 | Exportar | SIM-01 | Pendente | — |\n\
         | MAP-02 | Região | — | Em curso | — |"
    );
    assert_eq!(parse(&rows).unwrap().ready(), ["MAP-01"]);
}

#[test]
fn given_a_memory_dependency_when_physically_accepted_then_the_gate_opens() {
    let map = DONE.replace("NPC-01", "MAP-01");
    let text = table(&format!("{SIM}\n{map}\n{DONE}"));
    assert!(Dag::parse(&text, false).unwrap().ready().is_empty());
    assert_eq!(Dag::parse(&text, true).unwrap().ready(), ["SIM-01"]);
}

#[test]
fn given_a_missing_prerequisite_when_started_then_reject() {
    let rows = format!("{MAP}\n| NPC-01 | Fome | MAP-01 | Em curso | — |");
    assert!(parse(&rows).is_err());
}

#[test]
fn given_a_memory_dependency_when_completed_prematurely_then_reject() {
    assert!(parse(&DONE.replace('—', "VRM-08")).is_err());
}

#[test]
fn given_a_receipt_when_missing_misassigned_or_premature_then_reject() {
    assert!(parse(&MAP.replace("Pendente", "Concluída")).is_err());
    assert!(parse(&DONE.replace("NPC-01.md", "MAP-01.md")).is_err());
    assert!(parse(&DONE.replace("Concluída", "Em curso")).is_err());
}

#[test]
fn given_ambiguous_or_missing_delimiters_when_read_then_reject() {
    assert!(Dag::parse(MAP, false).unwrap_err().contains("DAG"));
    assert!(Dag::parse(&table(MAP).replace("<!-- poc:end -->", ""), false).is_err());
    assert!(Dag::parse(&table(MAP).repeat(2), false).is_err());
}

#[test]
fn given_an_empty_or_malformed_table_when_read_then_reject() {
    assert!(parse("").is_err());
    assert!(Dag::parse(&table(MAP).replace("Requer", "Ordem"), false).is_err());
    assert!(parse(&MAP.replace("Mapa", " ")).is_err());
    assert!(parse(&MAP.replace("Pendente", "Disponível")).is_err());
    assert!(parse(&MAP.replace("Mapa", "Mapa | Extra")).is_err());
}

#[test]
fn given_invalid_duplicate_or_reserved_ids_when_read_then_reject() {
    assert!(parse(&MAP.replace("MAP-01", "Map-01")).is_err());
    assert!(parse(&MAP.replace("MAP-01", "MAP-1")).is_err());
    assert!(parse(&MAP.replace("MAP-01", "VRM-08")).is_err());
    assert!(parse(&format!("{MAP}\n{MAP}")).is_err());
}

#[test]
fn given_an_unknown_or_duplicate_dependency_when_read_then_reject() {
    assert!(parse(&MAP.replace("— | Pendente", "VRM-07 | Pendente")).is_err());
    assert!(parse(&MAP.replace("— | Pendente", "VRM-08, VRM-08 | Pendente")).is_err());
}

#[test]
fn given_a_cycle_when_no_task_has_started_then_still_reject() {
    assert!(parse(&MAP.replace("— | Pendente", "MAP-01 | Pendente")).is_err());
    let rows = "| MAP-01 | Mapa | NPC-01 | Pendente | — |\n\
                | NPC-01 | Fome | MAP-01 | Pendente | — |";
    assert!(parse(rows).is_err());
}
