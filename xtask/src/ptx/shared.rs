//! One clean package build. Cargo may reuse only the dependency products
//! made and sealed by the first invocation of this same process.
use super::recipe::{self, TARGET};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const KERNEL: &str = "hermeneutic_kernels";
const LIBRARIES: [&str; 3] = ["compiler_builtins", "core", "hermeneutic-device-schema"];

fn kernel(text: &str) -> Result<&str, String> {
    let mut rows = text.lines().filter(|s| {
        s.trim_start().starts_with("Running `") && s.contains(" --crate-name hermeneutic_kernels ")
    });
    let first = rows.next().ok_or("invocação do kernel ausente")?;
    if rows.next().is_some() {
        return Err("compilação duplicada".into());
    }
    Ok(first)
}

pub(super) fn follow(text: &str, executable: &str) -> Result<(), String> {
    let fresh: Vec<_> = text
        .lines()
        .filter_map(|s| s.trim_start().strip_prefix("Fresh "))
        .filter_map(|s| s.split_whitespace().next())
        .collect();
    let names: BTreeSet<_> = fresh.iter().copied().collect();
    if fresh.len() != LIBRARIES.len() || names != BTreeSet::from(LIBRARIES) {
        return Err("reutilização incompleta de dependências".into());
    }
    let line = kernel(text)?;
    if text
        .lines()
        .filter(|s| s.trim_start().starts_with("Running `"))
        .count()
        != 1
    {
        return Err("compilação inesperada após congelar dependências".into());
    }
    let (head, flags) = line
        .split_once(" --crate-name ")
        .ok_or("invocação inválida")?;
    let driver = head.trim_start().trim_start_matches("Running `");
    if driver.split_whitespace().next_back() != Some(executable) {
        return Err("compilador fora da distribuição".into());
    }
    recipe::verify_flags(KERNEL, flags.trim_end_matches('`'))
}

fn dependency<'a>(name: &'a str, root: &Path, path: &Path) -> Result<(&'a str, String), String> {
    let dir = match name {
        "noprelude,nounused:compiler_builtins" => LIBRARIES[0],
        "noprelude,nounused:core" => LIBRARIES[1],
        "hermeneutic_schema" => LIBRARIES[2],
        _ => return Err("dependência externa inesperada".into()),
    };
    let base = root.join(TARGET).join("release/build").join(dir);
    let mut components = path
        .strip_prefix(base)
        .map_err(|_| "dependência fora da construção")?
        .iter();
    let id = components
        .next()
        .and_then(|v| v.to_str())
        .ok_or("identificador ausente")?;
    if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("identificador de dependência inválido".into());
    }
    let unit = name.strip_prefix("noprelude,nounused:").unwrap_or(name);
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .ok_or("extensão ausente")?;
    let file = format!("lib{unit}-{id}.{ext}");
    if !matches!(ext, "rlib" | "rmeta") || !components.eq(Path::new("out").join(file).iter()) {
        return Err("produto de compilação inválido".into());
    }
    Ok((name, id.to_owned()))
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Dependencies(BTreeMap<PathBuf, String>);
impl Dependencies {
    pub(super) fn capture(
        text: &str,
        root: &Path,
        hash: impl Fn(&Path) -> Result<String, String>,
    ) -> Result<Self, String> {
        let mut files = BTreeMap::new();
        let mut ids = BTreeMap::new();
        let line = kernel(text)?;
        for tail in line.split(" --extern ").skip(1) {
            let item = tail
                .split_whitespace()
                .next()
                .ok_or("extern ausente")?
                .trim_matches('\'');
            let (name, location) = item.split_once('=').ok_or("extern sem arquivo")?;
            let path = Path::new(location);
            let (name, id) = dependency(name, root, path)?;
            if ids.get(name).is_some_and(|prior| prior != &id) {
                return Err("metadados de outra unidade".into());
            }
            ids.insert(name, id);
            if files.insert(path.to_owned(), hash(path)?).is_some() {
                return Err("produto repetido".into());
            }
        }
        if files.len() != 2 * LIBRARIES.len() || ids.len() != LIBRARIES.len() {
            return Err("conjunto de bibliotecas incompleto".into());
        }
        Ok(Self(files))
    }
    pub(super) fn verify(
        &self,
        hash: impl Fn(&Path) -> Result<String, String>,
    ) -> Result<(), String> {
        for (path, prior) in &self.0 {
            if hash(path)? != *prior {
                return Err("dependência alterada após a compilação".into());
            }
        }
        Ok(())
    }
}
