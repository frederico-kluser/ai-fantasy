//! Embed only locally validated Rust-generated Metal images on macOS.
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let root = "../../kernels";
    for file in [
        "metal",
        "probe/dispatch.rs",
        "memory/mod.rs",
        "src/draws.rs",
        "src/device.rs",
        "src/rules.rs",
        "src/history",
        "src/society",
        "src/village",
    ] {
        println!("cargo:rerun-if-changed={root}/{file}");
    }
    for file in ["memory.rs", "batch.rs", "rule.rs", "program.rs"] {
        println!("cargo:rerun-if-changed=../schema/src/{file}");
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let dest = fresh_dir(output);
    let status = Command::new("python3")
        .args(["-B", "../../kernels/metal/build.py"])
        .arg(&dest)
        .status();
    assert!(
        status.is_ok_and(|exit| exit.success()),
        "Erro: falha ao compilar Metal — Solução: confira kernels/metal/README.md"
    );
    println!("cargo:rustc-env=HC_METAL_DIR={}", dest.display());
}

fn fresh_dir(output: PathBuf) -> PathBuf {
    for n in 0..1024 {
        let path = output.join(format!("metal-{}-{n}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => return path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => break,
        }
    }
    panic!("Erro: saída Metal indisponível — Solução: confira a pasta de construção");
}
