//! Reproduce a frozen PTX release and compare it with the reviewed fixture.
//! Does not create a context or promote a new image.

mod recipe;

#[cfg(test)]
mod tests;

use recipe::{CHANNEL, REVISION, TARGET, UNITS};
use std::fs;
use std::path::Path;

const FILE: &str = "hermeneutic_kernels.ptx";
const GOLDEN: &str = "kernels/probe/reviewed";
const INPUTS: [&str; 11] = [
    ".cargo/config.toml",
    "kernels/Cargo.lock",
    "kernels/Cargo.toml",
    "kernels/rust-toolchain.toml",
    "kernels/src/lib.rs",
    "kernels/probe/mod.rs",
    "kernels/probe/abi.rs",
    "kernels/probe/dispatch.rs",
    "crates/schema/Cargo.toml",
    "crates/schema/src/lib.rs",
    "crates/schema/src/probe.rs",
];

/// Run a cold build in a previously absent directory. For review, leave
/// the candidate separate from the trusted files even if comparison fails.
pub fn command(args: &[&str]) -> Option<Result<String, String>> {
    let [name] = args else { return None };
    Some(build(Path::new(name)))
}

fn build(out: &Path) -> Result<String, String> {
    fs::create_dir(out).map_err(|_| "destino deve ser novo e gravável")?;
    let out = out.canonicalize().map_err(|_| "destino inválido")?;
    let before = sources(Path::new("."))?;
    let root = recipe::rustc(&["--print", "sysroot"])?;
    let base = Path::new(root.trim());
    let compiler = toolchain(base)?;
    let image = compile(&out, base)?;
    if before != sources(Path::new("."))? {
        return Err("fontes alteradas durante a compilação".into());
    }
    let receipt = manifest(&compiler, &before, &image)?;
    fs::write(out.join(FILE), &image).map_err(|_| "escrita da candidata")?;
    fs::write(out.join("manifest.txt"), &receipt).map_err(|_| "escrita do manifesto")?;
    compare(Path::new(GOLDEN), &image, &receipt)?;
    Ok(receipt)
}

fn sources(root: &Path) -> Result<String, String> {
    let mut rows = String::new();
    for name in INPUTS {
        let hash = recipe::sha_file(&root.join(name))?;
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

fn compile(out: &Path, base: &Path) -> Result<Vec<u8>, String> {
    let target = out.join("artifacts");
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
        .arg(&target)
        .env("CARGO_INCREMENTAL", "0")
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .map_err(|_| "ferramenta ausente: Cargo da nightly")?;
    if !result.status.success() {
        return Err("compilação NVPTX recusada".into());
    }
    let log = std::str::from_utf8(&result.stderr).map_err(|_| "inventário Cargo inválido")?;
    recipe::check(log, rustc.to_str().ok_or("caminho de compilador inválido")?)?;
    let file = target.join(TARGET).join("release").join(FILE);
    fs::read(file).map_err(|_| "módulo PTX ausente".into())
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
