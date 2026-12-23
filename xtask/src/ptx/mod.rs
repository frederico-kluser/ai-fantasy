//! Reproduce a frozen PTX release and compare it with the reviewed fixture.
//! Does not create a context or promote a new image.

mod recipe;
mod shared;

#[cfg(test)]
mod tests;

use recipe::{CHANNEL, REVISION, TARGET, UNITS};
use std::fs;
use std::path::Path;

const FILE: &str = "hermeneutic_kernels.ptx";
const GOLDEN: &str = "kernels/probe/reviewed";
const BUNDLES: &[&str] = &[
    "history",
    "archive",
    "settlement",
    "credit",
    "home",
    "daily",
    "vital",
    "cohort",
    "family",
    "mind",
    "disposition",
    "appraisal",
    "reason",
    "goal",
    "risk",
    "moral",
    "plan",
    "skill",
    "inventory",
    "factory",
    "payroll",
    "market",
    "finance",
    "budget",
    "exchange",
    "relation",
    "milling",
    "customs",
    "journey",
    "entropy",
    "space",
    "pulse",
    "cast",
    "floor",
    "voice",
    "response",
    "impact",
    "chronicle",
    "interval",
    "reunion",
    "insight",
    "menu",
    "utility",
    "verdict",
    "direction",
    "march",
    "play",
    "month",
];
const INPUTS: &[&str] = &[
    ".cargo/config.toml",
    "kernels/Cargo.lock",
    "kernels/Cargo.toml",
    "kernels/schema/Cargo.toml",
    "kernels/rust-toolchain.toml",
    "kernels/src/lib.rs",
    "kernels/probe/mod.rs",
    "kernels/probe/abi.rs",
    "kernels/probe/dispatch.rs",
    "crates/schema/Cargo.toml",
    "crates/schema/src/lib.rs",
    "crates/schema/src/probe.rs",
    "crates/schema/src/batch.rs",
    "crates/schema/src/program.rs",
    "crates/schema/src/rule.rs",
    "kernels/src/device.rs",
    "kernels/src/draws.rs",
    "kernels/src/village/mod.rs",
    "kernels/src/village/foundation.rs",
    "kernels/src/village/calendar.rs",
    "kernels/src/village/contacts.rs",
    "kernels/src/village/ledger.rs",
    "kernels/src/village/memory.rs",
    "kernels/src/village/resume.rs",
];

/// Run a cold build in a previously absent directory. For review, leave
/// the candidate separate from the trusted files even if comparison fails.
pub fn command(args: &[&str]) -> Option<Result<String, String>> {
    match args {
        [name] => Some(build(Path::new(name), None)),
        [name, "primary"] => Some(build(Path::new(name), Some(""))),
        [name, family] if BUNDLES.contains(family) => Some(build(Path::new(name), Some(family))),
        _ => None,
    }
}

fn build(out: &Path, only: Option<&str>) -> Result<String, String> {
    fs::create_dir(out).map_err(|_| "destino deve ser novo e gravável")?;
    let out = out.canonicalize().map_err(|_| "destino inválido")?;
    let root = recipe::rustc(&["--print", "sysroot"])?;
    let base = Path::new(root.trim());
    let compiler = toolchain(base)?;
    let mut proof = None;
    let mut items = Vec::new();
    for family in selection(only) {
        let dest = if only.is_some() || family.is_empty() {
            out.clone()
        } else {
            let dir = out.join(family);
            fs::create_dir(&dir).map_err(|_| "subdiretório deve ser novo")?;
            dir
        };
        let before = inputs(Path::new("."), family)?;
        let ptx = compile(&out, base, family, &mut proof)?;
        let record = manifest(&compiler, &before, &ptx)?;
        fs::write(dest.join(FILE), ptx).map_err(|_| "escrita da candidata")?;
        fs::write(dest.join("manifest.txt"), &record).map_err(|_| "escrita do manifesto")?;
        items.push((family, dest, before, record));
    }
    if toolchain(base)? != compiler {
        return Err("compilador alterado durante a construção".into());
    }
    let mut report = String::new();
    for (family, dest, before, record) in items {
        if before != inputs(Path::new("."), family)? {
            return Err("fontes alteradas durante a compilação".into());
        }
        let image = fs::read(dest.join(FILE)).map_err(|_| "PTX ausente após a construção")?;
        let saved =
            fs::read_to_string(dest.join("manifest.txt")).map_err(|_| "manifesto ausente")?;
        compare_fields(&record, &saved)?;
        compare(&Path::new(GOLDEN).join(family), &image, &record)?;
        report.push_str(&record);
    }
    Ok(report)
}

fn selection(only: Option<&str>) -> Vec<&str> {
    match only {
        Some(name) => vec![name],
        None => std::iter::once("").chain(BUNDLES.iter().copied()).collect(),
    }
}

#[cfg(test)]
fn sources(root: &Path) -> Result<String, String> {
    inputs(root, "")
}

fn shared_files(name: &str, paths: &mut Vec<String>) {
    if matches!(
        name,
        "exchange"
            | "space"
            | "pulse"
            | "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
    ) {
        paths.push(String::from("kernels/src/ray.rs"));
    }
    if matches!(
        name,
        "entropy"
            | "pulse"
            | "cast"
            | "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
    ) {
        paths.push(String::from("kernels/src/streams.rs"));
    }
    if matches!(
        name,
        "pulse"
            | "space"
            | "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
    ) {
        paths.push(String::from("kernels/src/terrain.rs"));
    }
    if matches!(
        name,
        "pulse"
            | "entropy"
            | "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
    ) {
        paths.push(String::from("kernels/src/light.rs"));
    }
    if matches!(
        name,
        "pulse"
            | "cast"
            | "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
            | "play"
    ) {
        paths.push(String::from("kernels/src/people.rs"));
    }
    if matches!(
        name,
        "pulse"
            | "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
    ) {
        paths.push(String::from("kernels/src/weather.rs"));
    }
    if matches!(
        name,
        "floor"
            | "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "interval"
            | "reunion"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "march"
    ) {
        paths.push(String::from("kernels/src/scene.rs"));
    }
    if matches!(
        name,
        "floor" | "impact" | "insight" | "utility" | "direction"
    ) {
        paths.push(String::from("kernels/src/motivation.rs"));
    }
    if matches!(
        name,
        "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
            | "play"
    ) {
        paths.push(String::from("kernels/src/verbs.rs"));
    }
    if matches!(
        name,
        "voice"
            | "response"
            | "impact"
            | "chronicle"
            | "insight"
            | "menu"
            | "utility"
            | "verdict"
            | "direction"
    ) {
        paths.push(String::from("kernels/src/utterance.rs"));
    }
    if matches!(name, "voice" | "space" | "insight" | "direction" | "march") {
        paths.push(String::from("kernels/src/acoustics.rs"));
    }
    if matches!(name, "response" | "menu") {
        paths.push(String::from("kernels/src/persuasion.rs"));
    }
    if matches!(name, "impact" | "march") {
        paths.push(String::from("kernels/src/changes.rs"));
    }
    if matches!(name, "chronicle" | "cast") {
        paths.push(String::from("kernels/src/backstory.rs"));
    }
    if matches!(name, "cast" | "reunion") {
        paths.push(String::from("kernels/src/opening.rs"));
    }
    if matches!(name, "play" | "month") {
        paths.push(String::from("kernels/src/bus.rs"));
        paths.push(String::from("kernels/src/vars.rs"));
        paths.push(String::from("kernels/src/tape.rs"));
    }
    if matches!(name, "interval" | "play") {
        paths.push(String::from("kernels/src/frame.rs"));
        paths.push(String::from("kernels/src/tape.rs"));
    }
    if matches!(name, "interval" | "reunion" | "march") {
        paths.push(String::from("kernels/src/campaign.rs"));
    }
    if matches!(name, "menu" | "utility") {
        paths.push(String::from("kernels/src/preference.rs"));
    }
    if matches!(name, "utility" | "verdict") {
        paths.push(String::from("kernels/src/alternative.rs"));
    }
    if matches!(name, "pulse" | "direction") {
        paths.push(String::from("kernels/src/conduct.rs"));
    }
}

fn family_sources(root: &Path, name: &str) -> Result<Vec<String>, String> {
    let prefix = format!("kernels/src/{name}");
    let mut paths = vec![String::from("kernels/src/rules.rs")];
    let shared: &[&str] = match name {
        "milling" => &["skill", "factory"],
        "journey" => &["mind"],
        "direction" => &["space"],
        "march" => &["space", "pulse"],
        _ => &[],
    };
    for dependency in shared {
        paths.extend(
            family_sources(root, dependency)?
                .into_iter()
                .filter(|p| p != "kernels/src/rules.rs"),
        );
    }
    shared_files(name, &mut paths);
    if name == "family" {
        paths.push(String::from("kernels/src/history/calendar.rs"));
        paths.push(String::from("kernels/src/history/stages.rs"));
    }
    for entry in fs::read_dir(root.join(&prefix)).map_err(|_| "família ausente")? {
        let file = entry.map_err(|_| "fonte inválida")?;
        let name = file
            .file_name()
            .into_string()
            .map_err(|_| "nome inválido")?;
        let stem = name.strip_suffix(".rs").ok_or("extensão inválida")?;
        if !file.file_type().is_ok_and(|m| m.is_file())
            || !stem.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'_')
        {
            return Err("fonte inesperada".into());
        }
        paths.push(format!("{prefix}/{name}"))
    }
    paths.sort_unstable();
    paths.dedup();
    Ok(paths)
}

fn inputs(root: &Path, family: &str) -> Result<String, String> {
    let mut rows = String::new();
    let mut paths: Vec<String> = INPUTS
        .iter()
        .filter(|s| family.is_empty() || !s.contains("/village/"))
        .map(|s| s.to_string())
        .collect();
    if !family.is_empty() {
        paths.extend(family_sources(root, family)?);
        rows.push_str(&format!("source.feature={family}\n"));
    }
    for name in paths {
        let hash = recipe::sha_file(&root.join(&name))?;
        rows.push_str(&format!("source.{name}={hash}\n"));
    }
    Ok(rows)
}

fn toolchain(base: &Path) -> Result<String, String> {
    recipe::compiler(&recipe::rustc(&["-vV"])?)?;
    let rustc = recipe::sha_file(&base.join("bin/rustc"))?;
    let cargo = recipe::sha_file(&base.join("bin/cargo"))?;
    let bin = base.join("lib/rustlib/x86_64-unknown-linux-gnu/bin");
    let linker = recipe::sha_file(&bin.join("self-contained/llvm-bitcode-linker"))?;
    let llc = recipe::sha_file(&bin.join("llc"))?;
    let core = recipe::sha_file(&base.join("lib/rustlib/src/rust/library/core/src/lib.rs"))?;
    Ok(format!(
        "channel={CHANNEL}\nrustc={REVISION}\nrustc_bin={rustc}\ncargo_bin={cargo}\nllvm=23.1.8\nlinker={linker}\nllc={llc}\ncore_root={core}\n"
    ))
}

fn compile(
    out: &Path,
    base: &Path,
    family: &str,
    proof: &mut Option<shared::Dependencies>,
) -> Result<Vec<u8>, String> {
    let target = out.join("artifacts");
    if let Some(prior) = &proof {
        prior.verify(recipe::sha_file)?
    } else if target.exists() {
        return Err("a construção deve começar sem cache de artefatos".into());
    }
    let raw = invoke(&target, base, family)?;
    let log = std::str::from_utf8(&raw).map_err(|_| "inventário Cargo inválido")?;
    let rustc = base.join("bin/rustc");
    let tool = rustc.to_str().ok_or("caminho de compilador inválido")?;
    if proof.is_none() {
        recipe::check(log, tool)?
    } else {
        shared::follow(log, tool)?
    }
    let bound = shared::Dependencies::capture(log, &target, recipe::sha_file)?;
    if proof.as_ref().is_some_and(|p| p != &bound) {
        return Err("dependências diferentes no pacote".into());
    }
    *proof = Some(bound);
    let file = target.join(TARGET).join("release").join(FILE);
    fs::read(file).map_err(|_| "módulo PTX ausente".into())
}

fn invoke(target: &Path, base: &Path, family: &str) -> Result<Vec<u8>, String> {
    let flags = if family.is_empty() {
        Vec::new()
    } else {
        vec!["--no-default-features", "--features", family]
    };
    let rustc = base.join("bin/rustc");
    let result = std::process::Command::new(base.join("bin/cargo"))
        .env("RUSTC", &rustc)
        .env("RUSTC_WRAPPER", "")
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .args([
            "build",
            "--manifest-path",
            "kernels/Cargo.toml",
            "--release",
            "--target",
            TARGET,
        ])
        .args([
            "-Zbuild-std=core",
            "--frozen",
            "--jobs",
            "1",
            "-vv",
            "--target-dir",
        ])
        .arg(target)
        .args(flags)
        .env("CARGO_INCREMENTAL", "0")
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .map_err(|_| "ferramenta ausente: Cargo da nightly")?;
    if !result.status.success() {
        return Err("compilação NVPTX recusada".into());
    }
    Ok(result.stderr)
}

fn manifest(toolchain: &str, sources: &str, image: &[u8]) -> Result<String, String> {
    let digest = recipe::sha(image)?;
    let entries = entries(image)?;
    let units = UNITS.join(",");
    Ok(format!(
        "format=1\ntarget={TARGET}\ncpu=sm_89\nptx=7.8\naddress=64\nprofile=release\nunits={units}\n{toolchain}{sources}entries={entries}\nbytes={}\nsha256={digest}\n",
        image.len()
    ))
}

fn entries(image: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(image).map_err(|_| "PTX inválido")?;
    if text.contains(".b128") {
        return Err("tipo PTX incompatível com 7.8".into());
    }
    let mut names = Vec::new();
    for line in text
        .lines()
        .filter_map(|s| s.trim_start().strip_prefix(".visible .entry "))
    {
        let (name, _) = line.split_once('(').ok_or("entrada PTX incompleta")?;
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("nome de entrada inválido".into());
        }
        names.push(name);
    }
    names.sort_unstable();
    if names.is_empty() || names.windows(2).any(|p| p[0] == p[1]) {
        return Err("lista de entradas ausente ou duplicada".into());
    }
    Ok(names.join(","))
}

fn compare(trusted: &Path, image: &[u8], receipt: &str) -> Result<(), String> {
    let expected = fs::read_to_string(trusted.join("manifest.txt"))
        .map_err(|_| "manifesto revisado ausente")?;
    compare_fields(&expected, receipt)?;
    if fs::read(trusted.join(FILE)).map_err(|_| "PTX revisado ausente")? != image {
        return Err("bytes divergem do PTX revisado".into());
    }
    Ok(())
}

fn compare_fields(expected: &str, receipt: &str) -> Result<(), String> {
    for (line, got) in expected.lines().zip(receipt.lines()) {
        if line != got {
            let key = line.split_once('=').map_or("campo", |p| p.0);
            return Err(format!("manifesto diverge em {key}"));
        }
    }
    if expected != receipt {
        return Err("manifesto incompleto".into());
    }
    Ok(())
}
