//! Verify the actual device compiler invocations, including rebuilt core.
//! A final .target directive alone cannot reveal mixed dependencies.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub const CHANNEL: &str = "nightly-2026-12-20";
pub const REVISION: &str = "1e69bab43cb8b77ced5a2ef44759136a3b084c0d";
pub const TARGET: &str = "nvptx64-nvidia-cuda";
pub const UNITS: [&str; 4] = [
    "compiler_builtins",
    "core",
    "hermeneutic_schema",
    "hermeneutic_kernels",
];

pub fn check(text: &str, executable: &str) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("Running `"))
    {
        let Some((prefix, args)) = line.split_once(" --crate-name ") else {
            continue;
        };
        let command = prefix.trim_start().trim_start_matches("Running `");
        if command.split_whitespace().next_back() != Some(executable) {
            return Err("compilador fora da distribuição".into());
        }
        let args = args.trim_end_matches('`');
        let name = args.split_whitespace().next().ok_or("unidade ausente")?;
        if name == "build_script_build" && !args.contains(" --target ") {
            continue;
        }
        if !UNITS.contains(&name) || !seen.insert(name) {
            return Err("unidade inesperada ou duplicada".into());
        }
        verify_flags(name, args)?;
    }
    if let Some(unit) = UNITS.into_iter().find(|name| !seen.contains(name)) {
        return Err(format!("compilação ausente para {unit}"));
    }
    Ok(())
}

pub(super) fn verify_flags(name: &str, args: &str) -> Result<(), String> {
    let words: Vec<_> = args.split_whitespace().collect();
    if words.iter().filter(|v| **v == "--target").count() != 1
        || !words.windows(2).any(|v| v == ["--target", TARGET])
    {
        return Err(format!("{name} diverge em --target"));
    }
    let required = [
        ("target-cpu", "target-cpu=sm_89"),
        ("target-feature", "target-feature=+ptx78"),
        ("opt-level", "opt-level=3"),
        ("panic=", "panic=abort"),
        ("overflow-checks", "overflow-checks=on"),
    ];
    for (key, expected) in required {
        if args.matches(key).count() != 1 || !words.windows(2).any(|pair| pair == ["-C", expected])
        {
            return Err(format!("{name} diverge em {key}"));
        }
    }
    if name == "hermeneutic_kernels" {
        check_kernel(&words, args)?;
    }
    Ok(())
}

fn check_kernel(words: &[&str], args: &str) -> Result<(), String> {
    if !words
        .windows(2)
        .any(|pair| pair == ["--crate-type", "cdylib"])
    {
        return Err("imagem cdylib ausente".into());
    }
    if args.matches("codegen-units").count() != 1
        || !words
            .windows(2)
            .any(|pair| pair == ["-C", "codegen-units=1"])
    {
        return Err("hermeneutic_kernels diverge em codegen-units".into());
    }
    Ok(())
}

pub fn compiler(text: &str) -> Result<(), String> {
    for value in [
        format!("commit-hash: {REVISION}"),
        "host: x86_64-unknown-linux-gnu".into(),
        "LLVM version: 23.1.8".into(),
        "release: 1.103.0-nightly".into(),
    ] {
        if !text.lines().any(|s| s == value) {
            return Err("compilador divergente".into());
        }
    }
    Ok(())
}

pub fn tool(name: &str) -> Command {
    let mut cmd = Command::new("rustup");
    cmd.args(["run", CHANNEL, name])
        .env("RUSTUP_AUTO_INSTALL", "0");
    cmd
}

pub fn rustc(args: &[&str]) -> Result<String, String> {
    let out = tool("rustc")
        .args(args)
        .output()
        .map_err(|_| "ferramenta ausente: rustup")?;
    if !out.status.success() {
        return Err("ferramenta ausente: nightly fixada".into());
    }
    String::from_utf8(out.stdout).map_err(|_| "versão inválida".into())
}

fn digest_command() -> Command {
    #[cfg(target_os = "macos")]
    {
        let mut command = Command::new("/usr/bin/shasum");
        command.args(["-a", "256"]);
        command
    }
    #[cfg(not(target_os = "macos"))]
    Command::new("/usr/bin/sha256sum")
}

pub fn sha_file(path: &Path) -> Result<String, String> {
    let file = std::fs::File::open(path).map_err(|_| "arquivo de construção ausente")?;
    let output = digest_command()
        .stdin(file)
        .output()
        .map_err(|_| "ferramenta ausente: SHA-256")?;
    digest(output)
}

pub fn sha(data: &[u8]) -> Result<String, String> {
    let mut child = digest_command()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "ferramenta ausente: SHA-256")?;
    let sent = child
        .stdin
        .take()
        .ok_or("entrada indisponível")?
        .write_all(data);
    let output = child
        .wait_with_output()
        .map_err(|_| "falha de leitura do resumo")?;
    sent.map_err(|_| "falha de envio para o resumo")?;
    digest(output)
}

fn digest(output: std::process::Output) -> Result<String, String> {
    if !output.status.success() {
        return Err("resumo indisponível".into());
    }
    parse_digest(&output.stdout)
}

pub fn parse_digest(bytes: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "resumo inválido")?;
    let value = text
        .strip_suffix("  -\n")
        .ok_or("saída inesperada de SHA-256")?;
    if value.len() != 64
        || !value
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err("SHA-256 inválido".into());
    }
    Ok(value.to_owned())
}
