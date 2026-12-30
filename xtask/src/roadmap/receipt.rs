//! A receipt binds a specific proposal, source tree and case matrix.

use std::collections::BTreeMap;

use super::index::Link;
use super::{Check, is_hex, require};

const KEYS: [&str; 19] = [
    "receipt",
    "id",
    "protocol",
    "contract",
    "pr",
    "base",
    "revision",
    "tree",
    "profile",
    "module",
    "attachment",
    "blob",
    "T1",
    "T2",
    "T3",
    "A1",
    "A2",
    "A3",
    "decision",
];

const FUNCTIONAL: [&str; 18] = [
    "functional",
    "id",
    "protocol",
    "contract",
    "pr",
    "base",
    "revision",
    "tree",
    "profile",
    "module",
    "attachment",
    "blob",
    "T1",
    "T2",
    "T3",
    "negative",
    "rtx",
    "decision",
];

type Fields<'a> = BTreeMap<&'a str, &'a str>;

/// Hardware family of an ADR 0096 receipt. Earlier records keep their
/// original profile and artifact rules.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum Native {
    Metal,
    Cuda,
}

pub(super) struct Proof {
    pub native: Option<Native>,
    pub base: String,
    pub revision: String,
    pub tree: String,
    pub attachment: String,
    pub blob: String,
    pub module: String,
    id: String,
    profile: Option<String>,
    counts: Vec<usize>,
    incomplete: Option<String>,
}

impl Proof {
    pub fn parse(id: &str, link: &Link, text: &str) -> Check<Self> {
        let functional = link.functional();
        let keys: &[&'static str] = if functional { &FUNCTIONAL } else { &KEYS };
        let fields = parse_fields(text, keys)?;
        let native = identity(id, link, &fields)?;
        let attachment = link.path.trim_end_matches(".md").to_owned() + ".txt";
        require(fields["attachment"] == attachment, "attachment path")?;
        check_module(&fields)?;
        let mut tests = vec![
            count("T1", &fields)?,
            count("T2", &fields)?,
            count("T3", &fields)?,
        ];
        if functional || native.is_some() {
            tests.push(count("negative", &fields)?);
        }
        if !functional {
            check_mappings(&fields)?;
        }
        let incomplete = tests.iter_mut().find_map(|(_, error)| error.take());
        if native.is_some()
            && let Some(summary) = incomplete
        {
            return Err(summary);
        }
        Ok(Self {
            native,
            id: id.into(),
            base: fields["base"].into(),
            revision: fields["revision"].into(),
            tree: fields["tree"].into(),
            attachment,
            blob: fields["blob"].into(),
            module: fields["module"].into(),
            profile: (fields["protocol"] != "1").then(|| fields["profile"].into()),
            counts: tests.into_iter().map(|v| v.0).collect(),
            incomplete,
        })
    }

    pub fn verify(&self, id: &str, raw: &str) -> Check<()> {
        require(id == self.id, "id")?;
        let result = self.inspect(id, raw);
        if let Some(summary) = &self.incomplete {
            return Err(format!(
                "{summary} {}",
                result.err().unwrap_or_else(|| "totais incoerentes".into())
            ));
        }
        result
    }

    fn inspect(&self, id: &str, raw: &str) -> Check<()> {
        // These two immutable blobs predate the numbered, machine-readable case list.
        match self.blob.as_str() {
            "bc66862607bb011b9d1ee1dd231d2f826b3696d2" => {
                require(
                    id == "RIG-01" && self.counts == [203, 8, 7],
                    "attachment T1–T3",
                )?;
                require(self.module == "none", "module")?;
                require(
                    raw.contains(&format!("T1 T2 T3 {} exit=0", self.revision)),
                    "revision",
                )
            }
            "061e4f39328c338ab9779dbac296e72744723009" => {
                require(
                    id == "RIG-02" && self.counts == [5, 7, 6],
                    "attachment T1–T3",
                )?;
                require(
                    raw.starts_with(&format!("{id} {}\n", self.revision)),
                    "revision",
                )?;
                require(
                    raw.contains(&format!("\n{}  device/nvptx64-", self.module)),
                    "module",
                )
            }
            _ => self.verify_cases(id, raw),
        }
    }

    fn verify_cases(&self, id: &str, raw: &str) -> Check<()> {
        let mut lines = raw.lines();
        for (key, value) in [
            ("id", id),
            ("revision", &self.revision),
            ("module", &self.module),
        ] {
            let entry = format!("{key}={value}");
            require(lines.next() == Some(entry.as_str()), key)?;
        }
        if let Some(profile) = &self.profile {
            require(
                lines.next() == Some(format!("profile={profile}").as_str()),
                "profile",
            )?;
        }
        for (name, count) in ["T1", "T2", "T3", "negative"].iter().zip(&self.counts) {
            for number in 1..=*count {
                let key = format!("{name}.{number}");
                let evidence = lines
                    .next()
                    .and_then(|s| s.strip_prefix(&format!("{key}=pass ")));
                require(
                    evidence.is_some_and(|s| !s.trim().is_empty()),
                    format!("{key} ausente ou reprovado"),
                )?;
            }
        }
        require(
            !lines.any(is_binding),
            "attachment campo duplicado ou extra",
        )
    }
}

fn is_binding(line: &str) -> bool {
    let Some((key, _)) = line.split_once('=') else {
        return false;
    };
    KEYS.contains(&key)
        || FUNCTIONAL.contains(&key)
        || key.starts_with("negative.")
        || key.starts_with(['T', 'A']) && key.contains('.')
}

fn parse_fields<'a>(text: &'a str, keys: &[&'static str]) -> Check<Fields<'a>> {
    let marker = keys[0];
    let headers = text
        .lines()
        .filter(|s| s.starts_with("receipt=") || s.starts_with("functional="));
    require(
        headers.count() == 1,
        format!("{marker} ausente ou duplicado"),
    )?;
    let start = format!("```text\n{marker}=");
    let (_, rest) = text.split_once(&start).ok_or(marker)?;
    let (data, _) = rest.split_once("\n```").ok_or(marker)?;
    let mut lines = data.lines();
    let mut fields = BTreeMap::new();
    fields.insert(marker, lines.next().ok_or(marker)?);
    for &key in &keys[1..] {
        // Only physical v3 adds controls between the trials and criteria.
        if key == "A1" && fields["protocol"] == "3" {
            take(&mut lines, &mut fields, "negative")?;
        }
        take(&mut lines, &mut fields, key)?;
    }
    require(lines.next().is_none(), format!("{marker} campo inesperado"))?;
    Ok(fields)
}

fn take<'a>(lines: &mut std::str::Lines<'a>, fields: &mut Fields<'a>, key: &str) -> Check<()> {
    let (name, value) = lines
        .next()
        .and_then(|line| line.split_once('='))
        .ok_or(key)?;
    require(
        name == key && !value.trim().is_empty() && !value.contains('='),
        key,
    )?;
    fields.insert(name, value);
    Ok(())
}

fn identity(id: &str, link: &Link, fields: &Fields<'_>) -> Check<Option<Native>> {
    let (marker, decision) = if link.functional() {
        ("functional", "checked")
    } else {
        ("receipt", "pass")
    };
    for (key, value) in [
        (marker, "1"),
        ("id", id),
        ("pr", link.number.as_str()),
        ("decision", decision),
    ] {
        require(fields[key] == value, key)?;
    }
    for key in ["base", "revision", "tree", "blob"] {
        require(is_hex(fields[key], 40), key)?;
    }
    protocol(id, link.functional(), fields)
}

fn protocol(id: &str, functional: bool, fields: &Fields<'_>) -> Check<Option<Native>> {
    let profile = fields["profile"];
    match (id.starts_with("RIG-"), functional, fields["protocol"]) {
        (true, false, "1") => (),
        (false, true, "2") => require(profile == "PantheonSim/0.2.3", "profile")?,
        (false, false, "2") => require(profile == "rtx-4070-laptop", "profile")?,
        (false, false, "3") => {
            require(fields["contract"] == "0096", "contract")?;
            return match profile {
                "metal-apple-m1" => Ok(Some(Native::Metal)),
                "cuda-rtx-4070-laptop" => Ok(Some(Native::Cuda)),
                _ => Err("profile".into()),
            };
        }
        _ => return Err("protocol".into()),
    }
    require(fields["contract"] == "0090", "contract")?;
    Ok(None)
}

fn check_module(fields: &Fields<'_>) -> Check<()> {
    let module = fields["module"];
    let valid = if fields["profile"] == "documentation" {
        module == "none"
    } else {
        is_hex(module, 64)
    };
    require(valid, "module")
}

fn count(key: &str, fields: &Fields<'_>) -> Check<(usize, Option<String>)> {
    let value = fields[key];
    let (actual, planned) = value.split_once('/').ok_or(key)?;
    let n = planned.parse::<usize>().map_err(|_| key)?;
    let passed = actual.parse::<usize>().map_err(|_| key)?;
    require(
        n > 0 && passed <= n && value == format!("{passed}/{n}"),
        format!("{key} {value}"),
    )?;
    Ok((n, (passed != n).then(|| format!("{key} {value}"))))
}

fn check_mappings(fields: &Fields<'_>) -> Check<()> {
    let mut covered = [false; 3];
    for key in ["A1", "A2", "A3"] {
        let mut used = [false; 3];
        for item in fields[key].split(',') {
            let i = ["T1", "T2", "T3"]
                .iter()
                .position(|s| *s == item)
                .ok_or(key)?;
            require(!used[i], key)?;
            used[i] = true;
            covered[i] = true;
        }
    }
    require(covered.iter().all(|v| *v), "A1–A3 cobertura de T1–T3")
}

#[cfg(test)]
mod tests;
