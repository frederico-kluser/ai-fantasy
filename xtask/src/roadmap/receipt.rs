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

pub(super) struct Proof {
    pub base: String,
    pub revision: String,
    pub tree: String,
    pub attachment: String,
    pub blob: String,
    pub module: String,
    profile: Option<String>,
    counts: Vec<usize>,
    incomplete: Option<String>,
}

impl Proof {
    pub fn parse(id: &str, link: &Link, text: &str) -> Check<Self> {
        let functional = link.functional();
        let keys: &[&'static str] = if functional { &FUNCTIONAL } else { &KEYS };
        let fields = parse_fields(text, keys)?;
        identity(id, link, &fields)?;
        let attachment = link.path.trim_end_matches(".md").to_owned() + ".txt";
        require(fields["attachment"] == attachment, "attachment path")?;
        let module = fields["module"];
        let docs = fields["profile"] == "documentation";
        require(
            if docs {
                module == "none"
            } else {
                is_hex(module, 64)
            },
            "module",
        )?;
        let mut tests = vec![
            count("T1", &fields)?,
            count("T2", &fields)?,
            count("T3", &fields)?,
        ];
        if functional {
            tests.push(count("negative", &fields)?);
        } else {
            check_mappings(&fields)?;
        }
        Ok(Self {
            base: fields["base"].into(),
            revision: fields["revision"].into(),
            tree: fields["tree"].into(),
            attachment,
            blob: fields["blob"].into(),
            module: module.into(),
            profile: (fields["protocol"] == "2").then(|| fields["profile"].into()),
            counts: tests.iter().map(|v| v.0).collect(),
            incomplete: tests.into_iter().find_map(|v| v.1),
        })
    }

    pub fn verify(&self, id: &str, raw: &str) -> Check<()> {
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
    for key in &keys[1..] {
        let (name, value) = lines
            .next()
            .and_then(|line| line.split_once('='))
            .ok_or(*key)?;
        require(
            name == *key && !value.trim().is_empty() && !value.contains('='),
            *key,
        )?;
        fields.insert(name, value);
    }
    require(lines.next().is_none(), format!("{marker} campo inesperado"))?;
    Ok(fields)
}

fn identity(id: &str, link: &Link, fields: &Fields<'_>) -> Check<()> {
    let legacy = id.starts_with("RIG-");
    let (marker, decision, profile) = if link.functional() {
        ("functional", "checked", "PantheonSim/0.2.3")
    } else {
        ("receipt", "pass", "rtx-4070-laptop")
    };
    for (key, value) in [
        (marker, "1"),
        ("id", id),
        ("protocol", if legacy { "1" } else { "2" }),
        ("contract", "0090"),
        ("pr", link.number.as_str()),
        ("decision", decision),
    ] {
        require(fields[key] == value, key)?;
    }
    require(legacy || fields["profile"] == profile, "profile")?;
    for key in ["base", "revision", "tree", "blob"] {
        require(is_hex(fields[key], 40), key)?;
    }
    Ok(())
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
