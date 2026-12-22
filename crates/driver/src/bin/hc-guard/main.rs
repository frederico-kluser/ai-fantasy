//! Guard qualification. Accepts no arbitrary command, process or cgroup.

mod exercise;
mod linux;
#[cfg(test)]
mod tests;

use exercise::Lab;
use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args == ["--idle-child"] {
        return idle_child();
    }
    if args != ["observe"] && args != ["exercise"] {
        eprintln!("Erro: comando inválido — Solução: use hc-guard observe ou hc-guard exercise");
        return ExitCode::from(2);
    }
    let mut lab = Lab::new();
    let mut host = match linux::Linux::new() {
        Ok(h) => h,
        Err(_) => {
            eprintln!("Erro: supervisor indisponível — Solução: verifique os recursos locais");
            return ExitCode::FAILURE;
        }
    };
    let outcome = if args == ["observe"] {
        lab.idle(&mut host)
    } else {
        lab.exercise(&mut host)
    };
    drop(host);
    if lab.report(&mut std::io::stdout().lock()).is_err() {
        eprintln!("Erro: telemetria sem saída — Solução: confira o destino do registro");
        return ExitCode::FAILURE;
    }
    if let Err(reason) = outcome {
        eprintln!(
            "Erro: supervisão recusada ({reason:?}) — Solução: confira a primeira amostra insegura antes de retomar"
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn idle_child() -> ExitCode {
    // EOF is a clean stop, including when the supervisor exits unexpectedly.
    match std::io::stdin().read(&mut [0_u8; 1]) {
        Ok(0) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
