//! Protocol v1 has one ordered prefix of completed tasks.

use super::{Check, require};

const STAGES: &str = "RIG VRM DET GEO POP SAV API BIO COG TRC ORG VDA LOC ESC BAS VEL LIB";
const PULL: &str = "https://github.com/frederico-kluser/ai-fantasy/pull";

#[derive(Debug, PartialEq)]
pub(super) struct Link {
    pub path: String,
    pub number: String,
}

impl Link {
    fn parse(id: &str, value: &str) -> Check<Self> {
        let (path, tail) = value
            .strip_prefix("[Recibo](<")
            .and_then(|s| s.split_once(">) · [#"))
            .ok_or("receipt link")?;
        let (number, _) = tail.split_once(']').ok_or("pr link")?;
        require(number.parse::<u32>().is_ok_and(|n| n != 0), "pr")?;
        require(tail == format!("{number}]({PULL}/{number})"), "pr link")?;
        let suffix = format!("-{}-gpu.md", id.to_ascii_lowercase());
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
}

impl Row {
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
        let link = parse_state(id, state, evidence)?;
        Ok(Self {
            id: id.into(),
            title: (*title).into(),
            state: (*state).into(),
            link,
        })
    }
}

fn parse_state(id: &str, state: &str, evidence: &str) -> Check<Option<Link>> {
    match state {
        "Concluída" => Link::parse(id, evidence).map(Some),
        "Disponível" | "Em andamento" | "Aguarda" if evidence == "—" => Ok(None),
        "Bloqueada" if !evidence.is_empty() && evidence != "—" => Ok(None),
        _ => Err("estado ou evidência".into()),
    }
}

pub(super) struct Plan {
    pub rows: Vec<Row>,
    pub completed: usize,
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
        let mut prior = "—";
        for (i, id) in ids.iter().enumerate() {
            let line = ordered_line(&lines, ids, i)?;
            let row = Row::read(id, line, prior, i > completed).map_err(|s| format!("{id} {s}"))?;
            completed += usize::from(row.link.is_some());
            rows.push(row);
            prior = id;
        }
        require(
            lines.len() == ids.len(),
            format!("fila contagem {}/{}", lines.len(), ids.len()),
        )?;
        Ok(Self { rows, completed })
    }

    pub fn first(&self) -> Check<&str> {
        let Some(task) = self.rows.get(self.completed) else {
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
        if self.completed == n {
            return Ok(None);
        }
        let active = &self.rows[n];
        if self.completed != n + 1 {
            return Err(format!("{} prefixo excede um aceite", self.rows[n + 1].id));
        }
        Ok(Some(active))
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
