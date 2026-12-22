//! Guard qualification. Accepts no arbitrary command, process or cgroup.

mod exercise;
mod inspect;
mod linux;
#[cfg(test)]
mod tests;

use exercise::Lab;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args == ["--idle-child"] {
        return inspect::child();
    }
    if args == ["inspect"] || args == ["inspect", "--stdin"] {
        return inspect::run(args.len() == 2);
    }
    if args != ["observe"] && args != ["exercise"] {
        eprintln!(
            "Erro: comando inválido — Solução: use hc-guard observe, exercise ou inspect [--stdin]"
        );
        return ExitCode::from(2);
    }
    diagnose(args == ["observe"])
}

fn diagnose(observe: bool) -> ExitCode {
    let mut lab = Lab::new();
    let mut host = match linux::Linux::new() {
        Ok(h) => h,
        Err(_) => {
            eprintln!("Erro: supervisor indisponível — Solução: verifique os recursos locais");
            return ExitCode::FAILURE;
        }
    };
    let outcome = if observe {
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
