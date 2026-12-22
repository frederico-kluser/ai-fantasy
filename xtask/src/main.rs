//! Command-line entry point for development checks.

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    if !env::args_os().skip(1).eq(["graph"]) {
        eprintln!("Erro: comando inválido — Solução: execute cargo xtask graph");
        return ExitCode::from(2);
    }
    let result = env::current_dir()
        .map_err(|e| e.to_string())
        .and_then(|root| xtask::graph::audit(&root));
    match result {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("Erro: {reason} — Solução: confira os manifests, as travas e os inventários");
            ExitCode::FAILURE
        }
    }
}
