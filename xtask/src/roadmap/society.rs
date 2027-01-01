//! Preserve the original receipts across the split and validate changes per task.
use super::{Check, Proposal, dag::Dag, git, index::Plan, require};

const ACTIVE: &str = "ROADMAP.md";
const SPLIT: &str = "ROADMAP-native.md";
const ARCHIVE: &str = "docs/planning/archive/ROADMAP-native.md";

pub(super) fn native_path(at: &str) -> Check<&'static str> {
    let name = git::git(&["ls-tree", "--name-only", at, "--", SPLIT, ARCHIVE])?;
    match name.as_str() {
        "" => Ok(ACTIVE),
        SPLIT => Ok(SPLIT),
        ARCHIVE => Ok(ARCHIVE),
        _ => Err("índice nativo duplicado".into()),
    }
}

pub(super) fn native(at: &str) -> Check<Plan> {
    let path = native_path(at)?;
    let text = git::file(at, path)?;
    if path != ARCHIVE {
        return Plan::read(&text);
    }
    // Compare the same repository paths across revisions, including old squashes.
    require(
        !text.contains("](<docs/planning/prompts/") && !text.contains("](<docs/evaluation/"),
        "caminho do acervo",
    )?;
    let canonical = text
        .replace("](<../prompts/", "](<docs/planning/prompts/")
        .replace("](<../../evaluation/", "](<docs/evaluation/");
    Plan::read(&canonical)
}

pub(super) fn recovery(plan: &Plan) -> bool {
    plan.rows
        .get(plan.completed)
        .is_some_and(|row| row.id == "VRM-08" && row.link.is_none())
}

fn host(id: &str) -> bool {
    matches!(id, "MAP-01" | "FAL-01" | "JOG-01")
}

pub(super) fn available(dag: &Dag, plan: &Plan) -> String {
    let mut ready = dag.ready();
    if recovery(plan) {
        ready.push("VRM-08 (correção)");
    }
    ready.join(", ")
}

fn memory_ready(plan: &Plan) -> bool {
    plan.rows
        .iter()
        .any(|row| row.id == "VRM-08" && row.link.is_some())
}

pub(super) fn read(plan: &Plan, pr: Option<&Proposal<'_>>, legacy: bool) -> Check<Option<Dag>> {
    if native_path("HEAD")? == ACTIVE {
        if let Some(pr) = pr {
            require(native_path(pr.base)? == ACTIVE, "DAG removido")?;
        }
        return Ok(None);
    }
    let dag = Dag::parse(&git::file("HEAD", ACTIVE)?, memory_ready(plan))?;
    // In a finite acyclic graph every non-host node must reach the external gate.
    for node in &dag.nodes {
        require(
            host(&node.id) || node.deps.iter().any(|id| !host(id)),
            format!("{} perdeu dependência VRM-08", node.id),
        )?;
        if node.state == "Concluída" {
            let report = git::file("HEAD", &format!("docs/evaluation/poc/{}.md", node.id))?;
            evidence(&report, &node.id)?;
        }
    }
    if let Some(pr) = pr {
        compare(&dag, pr, legacy)?;
    }
    Ok(Some(dag))
}

fn evidence(report: &str, id: &str) -> Check<()> {
    require(
        report.lines().next() == Some(&format!("# {id}")),
        format!("{id} relatório"),
    )?;
    let profile = if host(id) { "host" } else { "gpu" };
    require(
        report.lines().any(|s| s == format!("Perfil {profile}")),
        format!("{id} perfil"),
    )?;
    for test in ["T1", "T2", "T3"] {
        let prefix = format!("- {test} · ");
        let valid = report
            .lines()
            .filter_map(|s| s.strip_prefix(&prefix))
            .any(|s| !s.trim().is_empty());
        require(valid, format!("{id} {test}"))?;
    }
    Ok(())
}

fn compare(dag: &Dag, pr: &Proposal<'_>, legacy: bool) -> Check<()> {
    if native_path(pr.base)? == ACTIVE {
        require(!legacy, "migração com recibo")?;
        return require(
            dag.nodes.iter().all(|n| n.state == "Pendente"),
            "DAG inicial",
        );
    }
    let base = Dag::parse(
        &git::file(pr.base, ACTIVE)?,
        memory_ready(&native(pr.base)?),
    )?;
    let changed = transition(&base, dag)?;
    require(!(legacy && changed.is_some()), "uma tarefa por PR")?;
    let task = dag.nodes.iter().find(|n| {
        pr.branch
            .contains(&format!("/{}-", n.id.to_ascii_lowercase()))
    });
    require(
        task.map(|n| n.id.as_str()) == changed,
        "branch da tarefa PoC",
    )?;
    for n in base.nodes.iter().filter(|n| n.state == "Concluída") {
        let file = format!("docs/evaluation/poc/{}.md", n.id);
        git::git(&["diff", "--quiet", pr.base, "HEAD", "--", &file])
            .map_err(|_| format!("{} prova alterada", n.id))?;
    }
    Ok(())
}

fn transition<'a>(base: &Dag, dag: &'a Dag) -> Check<Option<&'a str>> {
    let mut changed = None;
    for old in &base.nodes {
        let node = dag
            .nodes
            .iter()
            .find(|n| n.id == old.id)
            .ok_or("tarefa removida")?;
        if node == old {
            continue;
        }
        require(old.state != "Concluída", format!("{} concluída", node.id))?;
        if node.state == old.state {
            require(old.state == "Pendente", "escopo em curso")?;
            continue;
        }
        require(changed.is_none(), "uma tarefa por PR")?;
        require(
            old.title == node.title && old.deps == node.deps,
            "escopo alterado",
        )?;
        changed = Some(node.id.as_str());
    }
    for node in &dag.nodes {
        if !base.nodes.iter().any(|n| n.id == node.id) {
            require(node.state == "Pendente", "nova tarefa já iniciada")?;
        }
    }
    Ok(changed)
}
