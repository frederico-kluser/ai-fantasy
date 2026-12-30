//! Development moves separately from the ordered GPU receipts.

use super::super::index::Plan;

const GPU: &str = "[Recibo](<docs/evaluation/2026-12-28-vrm-01-gpu.md>) · [#20](https://github.com/frederico-kluser/ai-fantasy/pull/20)";
const SIM: &str = "[Simulação](<docs/evaluation/2026-12-28-vrm-01-sim.md>) · [#10](https://github.com/frederico-kluser/ai-fantasy/pull/10)";

fn row(id: &str, prior: &str, state: &str) -> String {
    format!("| [{id}](<docs/planning/prompts/{id}.md>) | Test | {prior} | {state} |\n")
}

fn queue(checked: usize, paid: usize) -> Result<Plan, String> {
    let ids: Vec<_> = (1..=8)
        .map(|i| format!("VRM-{i:02}"))
        .chain(["DET-01".into(), "DET-02".into()])
        .collect();
    let mut text = String::new();
    let mut prior = "—";
    for (i, id) in ids.iter().enumerate() {
        let sim = SIM.replace("vrm-01", &id.to_lowercase());
        let state = if i < paid {
            format!(
                "Concluída | {}<br>{sim}",
                GPU.replace("vrm-01", &id.to_lowercase())
            )
        } else if i < checked {
            format!("Conferida | {sim}")
        } else if i == checked && checked - paid < 8 {
            "Disponível | —".into()
        } else {
            "Aguarda | —".into()
        };
        text += &row(id, prior, &state);
        prior = id;
    }
    Plan::parse(&text, &ids)
}

#[test]
fn given_a_simulation_when_proposed_then_progress_is_separate_from_acceptance() {
    let main = queue(0, 0).unwrap();
    let pr = queue(1, 0).unwrap();
    assert_eq!(pr.candidate(&main).unwrap().unwrap().id, "VRM-01");
    assert_eq!(pr.completed, 0);
    assert_eq!(main.first().unwrap(), "VRM-01");
    assert_eq!(pr.first().unwrap(), "VRM-02");
}

#[test]
fn given_seven_pending_when_an_eighth_arrives_then_a_ninth_is_blocked() {
    let main = queue(7, 0).unwrap();
    let full = queue(8, 0).unwrap();
    assert_eq!(full.candidate(&main).unwrap().unwrap().id, "VRM-08");
    assert!(full.first().unwrap_err().contains("VRM-01"));
    assert!(queue(9, 0).is_err());
}

#[test]
fn given_a_full_queue_when_the_oldest_is_paid_then_one_slot_reopens() {
    let full = queue(8, 0).unwrap();
    let paid = queue(8, 1).unwrap();
    assert_eq!(paid.candidate(&full).unwrap().unwrap().id, "VRM-01");
    assert_eq!(paid.completed, 1);
    assert_eq!(paid.first().unwrap(), "DET-01");
}

#[test]
fn given_pending_checks_when_two_are_proposed_then_the_batch_fails() {
    assert!(
        queue(3, 0)
            .unwrap()
            .candidate(&queue(1, 0).unwrap())
            .is_err()
    );
}

#[test]
fn given_pending_checks_when_the_last_is_removed_then_the_rollback_fails() {
    assert!(
        queue(1, 0)
            .unwrap()
            .candidate(&queue(2, 0).unwrap())
            .is_err()
    );
}

#[test]
fn given_paid_debt_when_the_evidence_disappears_then_the_receipt_is_rejected() {
    let main = Plan::parse(
        &row("VRM-01", "—", &format!("Conferida | {SIM}")),
        &["VRM-01".into()],
    )
    .unwrap();
    let line = row("VRM-01", "—", &format!("Concluída | {GPU}"));
    let pr = Plan::parse(&line, &["VRM-01".into()]).unwrap();
    assert!(pr.candidate(&main).is_err());
}

#[test]
fn given_pending_checks_when_the_second_is_paid_first_then_the_gap_is_named() {
    let first = row("VRM-01", "—", &format!("Conferida | {SIM}"));
    let second = row(
        "VRM-02",
        "VRM-01",
        &format!("Concluída | {GPU}").replace("vrm-01", "vrm-02"),
    );
    let result = Plan::parse(&(first + &second), &["VRM-01".into(), "VRM-02".into()]);
    assert!(result.is_err_and(|error| error.contains("VRM-02")));
}

#[test]
fn given_an_irreducible_measurement_when_only_simulated_then_the_queue_cannot_advance() {
    let row = row(
        "VEL-07",
        "—",
        &format!("Conferida | {SIM}").replace("vrm-01", "vel-07"),
    );
    assert!(Plan::parse(&row, &["VEL-07".into()]).is_err());
}

#[test]
fn given_the_final_row_when_only_simulated_then_release_is_impossible() {
    let row = row(
        "LIB-08",
        "—",
        &format!("Conferida | {SIM}").replace("vrm-01", "lib-08"),
    );
    assert!(Plan::parse(&row, &["LIB-08".into()]).is_err());
}

#[test]
fn given_pending_checks_when_qualifying_then_only_the_oldest_is_named() {
    let plan = queue(7, 1).unwrap();
    assert_eq!(plan.qualification().unwrap(), "VRM-02");
    assert_eq!(plan.first().unwrap(), "VRM-08");
}

#[test]
fn given_eight_checks_when_qualifying_then_the_oldest_can_still_be_measured() {
    let plan = queue(8, 0).unwrap();
    assert_eq!(plan.qualification().unwrap(), "VRM-01");
    assert_eq!(
        plan.first().unwrap_err(),
        "limite de 8 conferidas, falta aceite físico para VRM-01"
    );
}

#[test]
fn given_no_debt_when_qualifying_then_no_new_card_is_authorized() {
    assert!(queue(3, 3).unwrap().qualification().is_err());
}
