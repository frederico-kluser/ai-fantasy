//! Dependencies of the local simulation proof of concept.

use super::{Check, require};
use std::collections::BTreeSet;

#[cfg(test)]
mod tests;

const MEMORY: &str = "VRM-08";
const BEGIN: &str = "<!-- poc:begin -->";
const END: &str = "<!-- poc:end -->";
const HEADER: &str = "| ID | Entrega | Requer | Estado | Evidência |";
const RULE: &str = "| --- | --- | --- | --- | --- |";

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Node {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) deps: Vec<String>,
    pub(super) state: String,
}

#[derive(Debug)]
pub(super) struct Dag {
    pub(super) nodes: Vec<Node>,
    memory_ready: bool,
}

impl Dag {
    pub(super) fn parse(text: &str, memory_ready: bool) -> Check<Self> {
        let table = section(text)?;
        let mut rows = table.trim_matches('\n').lines();
        require(
            rows.next() == Some(HEADER) && rows.next() == Some(RULE),
            "PoC cabeçalho",
        )?;
        let nodes = rows.map(Node::read).collect::<Check<Vec<_>>>()?;
        require(!nodes.is_empty(), "PoC sem tarefas")?;
        let dag = Self {
            nodes,
            memory_ready,
        };
        dag.validate()?;
        Ok(dag)
    }

    pub(super) fn ready(&self) -> Vec<&str> {
        let done = self.completed();
        self.nodes
            .iter()
            .filter(|node| node.state == "Pendente" && node.satisfied(&done))
            .map(|node| node.id.as_str())
            .collect()
    }

    fn completed(&self) -> BTreeSet<&str> {
        let mut done = BTreeSet::new();
        if self.memory_ready {
            done.insert(MEMORY);
        }
        done.extend(
            self.nodes
                .iter()
                .filter(|node| node.state == "Concluída")
                .map(|node| node.id.as_str()),
        );
        done
    }

    fn validate(&self) -> Check<()> {
        let mut known = BTreeSet::from([MEMORY]);
        for node in &self.nodes {
            require(
                known.insert(&node.id),
                format!("{} repetido ou reservado", node.id),
            )?;
        }
        let done = self.completed();
        for node in &self.nodes {
            if let Some(dep) = node.deps.iter().find(|id| !known.contains(id.as_str())) {
                return Err(format!("{} dependência ausente {dep}", node.id));
            }
            if matches!(node.state.as_str(), "Em curso" | "Concluída") {
                require(
                    node.satisfied(&done),
                    format!("{} dependência pendente", node.id),
                )?;
            }
        }
        self.check_cycles()
    }

    fn check_cycles(&self) -> Check<()> {
        // Reachability ignores today's blocks and checks even unstarted branches.
        let mut seen = BTreeSet::from([MEMORY]);
        loop {
            let before = seen.len();
            for node in &self.nodes {
                if node.satisfied(&seen) {
                    seen.insert(node.id.as_str());
                }
            }
            if seen.len() == before {
                break;
            }
        }
        for node in &self.nodes {
            require(
                node.satisfied(&seen),
                format!("{} depende de ciclo", node.id),
            )?;
        }
        Ok(())
    }
}

impl Node {
    fn read(row: &str) -> Check<Self> {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        let ["", id, title, deps, state, proof, ""] = cells[..] else {
            return Err(format!("PoC linha inválida {row}"));
        };
        require(
            valid_id(id) && !title.is_empty(),
            format!("PoC ID ou entrega inválida {id}"),
        )?;
        let expected = match state {
            "Pendente" | "Em curso" | "Bloqueada" => "—".to_owned(),
            "Concluída" => format!("[Prova](<docs/evaluation/poc/{id}.md>)"),
            _ => return Err(format!("{id} estado inválido {state}")),
        };
        require(proof == expected, format!("{id} evidência inválida"))?;
        Ok(Self {
            id: id.into(),
            title: title.into(),
            deps: dependencies(id, deps)?,
            state: state.into(),
        })
    }

    fn satisfied(&self, ids: &BTreeSet<&str>) -> bool {
        self.deps.iter().all(|dep| ids.contains(dep.as_str()))
    }
}

fn valid_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    bytes.len() == 6
        && bytes[..3].iter().all(u8::is_ascii_uppercase)
        && bytes[3] == b'-'
        && bytes[4..].iter().all(u8::is_ascii_digit)
}

fn dependencies(id: &str, raw: &str) -> Check<Vec<String>> {
    if raw == "—" {
        return Ok(Vec::new());
    }
    let mut seen = BTreeSet::new();
    let mut deps = Vec::new();
    for dep in raw.split(',').map(str::trim) {
        require(seen.insert(dep), format!("{id} dependência repetida {dep}"))?;
        deps.push(dep.into());
    }
    Ok(deps)
}

fn section(text: &str) -> Check<String> {
    let markers = text.lines().filter(|line| matches!(*line, BEGIN | END));
    require(
        markers.eq([BEGIN, END]),
        "delimitadores do DAG da PoC inválidos",
    )?;
    Ok(text
        .lines()
        .skip_while(|line| *line != BEGIN)
        .skip(1)
        .take_while(|line| *line != END)
        .collect::<Vec<_>>()
        .join("\n"))
}
