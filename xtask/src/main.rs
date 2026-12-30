//! Command-line entry point for development checks.

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let args: Vec<_> = args
        .iter()
        .map(|a| a.to_str().unwrap_or_default())
        .collect();
    let result = match args.as_slice() {
        ["graph"] => Some(
            env::current_dir()
                .map_err(|e| e.to_string())
                .and_then(|root| xtask::graph::audit(&root)),
        ),
        ["memory", args @ ..] => xtask::memory::command(args),
        ["ptx", args @ ..] => xtask::ptx::command(args),
        ["roadmap", args @ ..] => xtask::roadmap::check(args),
        _ => None,
    };
    match result {
        Some(Ok(report)) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Some(Err(reason)) => {
            eprintln!("Erro: {reason} — Solução: confira os insumos e repita a verificação");
            ExitCode::from(match reason.as_str() {
                "fora de um repositório git" => 4,
                text if text.contains("ferramenta ausente") => 3,
                _ => 1,
            })
        }
        None => {
            eprintln!(
                "Erro: comando inválido — Solução: execute cargo xtask graph, memory LINHAS [--reader], memory --metal-audit NORMAL INSTRUMENTADO, ptx DESTINO, roadmap audit, roadmap next, roadmap qualify ou roadmap pr BASE HEAD PR BRANCH"
            );
            ExitCode::from(2)
        }
    }
}
