//! Ordered GPU acceptance, followed by at most eight functional checks.

use super::{Check, require};

const LIMIT: usize = 8;
const STAGES: &str = "RIG VRM DET GEO POP SAV API BIO COG TRC ORG VDA LOC ESC BAS VEL LIB";
const PULL: &str = "https://github.com/frederico-kluser/ai-fantasy/pull";

#[derive(Debug, PartialEq)]
pub(super) struct Link {
    pub path: String,
    pub number: String,
}

impl Link {
    fn parse(id: &str, value: &str, simulation: bool) -> Check<Self> {
        let (label, kind) = if simulation {
            ("[Simulação](<", "sim")
        } else {
            ("[Recibo](<", "gpu")
        };
        let (path, tail) = value
            .strip_prefix(label)
            .and_then(|s| s.split_once(">) · [#"))
            .ok_or("receipt link")?;
        let (number, _) = tail.split_once(']').ok_or("pr link")?;
        require(number.parse::<u32>().is_ok_and(|n| n != 0), "pr")?;
        require(tail == format!("{number}]({PULL}/{number})"), "pr link")?;
        let suffix = format!("-{}-{kind}.md", id.to_ascii_lowercase());
        let date = path
            .strip_prefix("docs/evaluation/")
            .and_then(|s| s.strip_suffix(&suffix))
            .ok_or("receipt path")?;
        let shape: String = date
            .chars()
            .map(|c| if c.is_ascii_digit() { '0' } else { c })
            .collect();
        require(shape == "0000-00-00", "receipt date")?;
        Ok(Self {
            path: path.into(),
            number: number.into(),
        })
    }

    pub fn functional(&self) -> bool {
        self.path.ends_with("-sim.md")
    }

    pub fn label(&self) -> String {
        let file = self.path.trim_start_matches("docs/");
        let n = &self.number;
        format!("[Recibo de aceite](<../../{file}>) · [PR {n}]({PULL}/{n})")
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Row {
    pub id: String,
    pub title: String,
    pub state: String,
    pub link: Option<Link>,
    pub simulation: Option<Link>,
}

impl Row {
    pub fn evidence(&self) -> impl Iterator<Item = &Link> {
        self.simulation.iter().chain(self.link.iter())
    }

    pub fn latest(&self) -> Option<&Link> {
        self.link.as_ref().or(self.simulation.as_ref())
    }

    pub fn card_path(&self) -> String {
        format!("docs/planning/prompts/{}.md", self.id)
    }

    fn read(id: &str, line: &str, prior: &str, waiting: bool) -> Check<Self> {
        let values: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [reference, title, dependency, state, evidence] = values.as_slice() else {
            return Err("colunas".into());
        };
        let path = format!("[{id}](<docs/planning/prompts/{id}.md>)");
        require(*reference == path && !title.is_empty(), "ficha")?;
        require(*dependency == prior, format!("requer {prior}"))?;
        require((*state == "Aguarda") == waiting, "prefixo sem aceite")?;
        let (link, simulation) = parse_state(id, state, evidence)?;
        Ok(Self {
            id: id.into(),
            title: (*title).into(),
            state: (*state).into(),
            link,
            simulation,
        })
    }
}

fn parse_state(id: &str, state: &str, evidence: &str) -> Check<(Option<Link>, Option<Link>)> {
    match state {
        "Concluída" => {
            let (gpu, sim) = match evidence.split_once("<br>") {
                Some((gpu, sim)) => (gpu, Some(Link::parse(id, sim, true)?)),
                None => (evidence, None),
            };
            Ok((Some(Link::parse(id, gpu, false)?), sim))
        }
        "Conferida" => {
            require(!physical_only(id), "exige recibo físico")?;
            Ok((None, Some(Link::parse(id, evidence, true)?)))
        }
        "Disponível" | "Em andamento" | "Aguarda" if evidence == "—" => Ok((None, None)),
        "Bloqueada" if !evidence.is_empty() && evidence != "—" => Ok((None, None)),
        _ => Err("estado ou evidência".into()),
    }
}

fn physical_only(id: &str) -> bool {
    id.starts_with("RIG-") || matches!(id, "VDA-04" | "VEL-01" | "VEL-07" | "VEL-08" | "LIB-08")
}

pub(super) struct Plan {
    pub rows: Vec<Row>,
    pub completed: usize,
    pub pending: usize,
}

impl Plan {
    pub fn read(text: &str) -> Check<Self> {
        let ids: Vec<_> = STAGES
            .split_whitespace()
            .flat_map(|stage| (1..=8).map(move |i| format!("{stage}-{i:02}")))
            .collect();
        Self::parse(text, &ids)
    }

    pub fn parse(text: &str, ids: &[String]) -> Check<Self> {
        let lines: Vec<_> = text
            .lines()
            .filter(|s| {
                s.strip_prefix("| [")
                    .and_then(|s| s.split_once('|'))
                    .is_some_and(|(first, _)| first.contains("](<docs/planning/prompts/"))
            })
            .collect();
        let mut rows = Vec::with_capacity(ids.len());
        let mut completed = 0;
        let mut pending = 0;
        let mut prior = "—";
        for (i, id) in ids.iter().enumerate() {
            let line = ordered_line(&lines, ids, i)?;
            let waiting = i > completed + pending || pending == LIMIT;
            let row = Row::read(id, line, prior, waiting).map_err(|s| format!("{id} {s}"))?;
            require(
                pending == 0 || row.link.is_none(),
                format!("{id} recibo fora de ordem"),
            )?;
            pending += usize::from(row.state == "Conferida");
            completed += usize::from(row.link.is_some());
            rows.push(row);
            prior = id;
        }
        require(
            lines.len() == ids.len(),
            format!("fila contagem {}/{}", lines.len(), ids.len()),
        )?;
        Ok(Self {
            rows,
            completed,
            pending,
        })
    }

    pub fn frontier(&self) -> usize {
        self.completed + self.pending
    }

    pub fn progress(&self) -> String {
        let completed = self.completed;
        let pending = self.pending;
        let total = self.rows.len();
        format!("{completed}/{total} concluídas · {pending}/{LIMIT} conferidas")
    }

    pub fn qualification(&self) -> Check<&str> {
        require(self.pending > 0, "nenhuma conferência pendente")?;
        Ok(&self.rows[self.completed].id)
    }

    pub fn first(&self) -> Check<&str> {
        if self.pending == LIMIT {
            return Err(format!(
                "limite de {LIMIT} conferidas, falta aceite físico para {}",
                self.rows[self.completed].id
            ));
        }
        let Some(task) = self.rows.get(self.frontier()) else {
            require(self.pending == 0, "pendência de aceite físico")?;
            return Ok("encerramento");
        };
        require(
            task.state == "Disponível",
            format!("{} estado {}", task.id, task.state),
        )?;
        Ok(&task.id)
    }

    pub fn candidate(&self, base: &Self) -> Check<Option<&Row>> {
        let n = base.completed;
        require(
            self.rows.starts_with(&base.rows[..n]),
            "prefixo integrado alterado",
        )?;
        if self.completed > n + 1 {
            return Err(format!("{} prefixo excede um aceite", self.rows[n + 1].id));
        }
        if self.completed > n && base.pending > 0 {
            return self.settle(base);
        }
        let end = base.frontier();
        require(
            self.rows.starts_with(&base.rows[..end]),
            "conferência integrada alterada",
        )?;
        require(
            self.frontier() >= end && self.frontier() <= end + 1,
            "uma ficha por PR",
        )?;
        if self.frontier() == end {
            return Ok(None);
        }
        let row = &self.rows[end];
        require(
            row.simulation.is_none() || row.link.is_none(),
            "duas provas novas",
        )?;
        require(
            base.rows[end].state != "Bloqueada" || row.link.is_some(),
            "bloqueio aberto",
        )?;
        Ok(Some(row))
    }

    fn settle(&self, base: &Self) -> Check<Option<&Row>> {
        let n = base.completed;
        let end = base.frontier();
        let row = &self.rows[n];
        require(self.frontier() == end, "quitação e avanço simultâneos")?;
        require(
            row.simulation == base.rows[n].simulation,
            "conferência perdida",
        )?;
        require(
            self.rows[n + 1..end] == base.rows[n + 1..end],
            "conferência posterior alterada",
        )?;
        Ok(Some(row))
    }
}

fn ordered_line<'a>(lines: &[&'a str], ids: &[String], i: usize) -> Check<&'a str> {
    let id = &ids[i];
    let line = lines.get(i).copied().unwrap_or_default();
    let actual = line
        .strip_prefix("| [")
        .and_then(|s| s.split_once(']'))
        .map_or("", |s| s.0);
    if actual == id {
        return Ok(line);
    }
    if ids[..i].iter().any(|s| s == actual) {
        return Err(format!("{id} duplicado {actual} na linha {}", i + 1));
    }
    Err(format!(
        "{id} contagem {}/{} na linha {}",
        lines.len(),
        ids.len(),
        i + 1
    ))
}
