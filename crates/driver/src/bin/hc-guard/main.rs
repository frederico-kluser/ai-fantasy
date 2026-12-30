//! Guard qualification. Accepts no arbitrary command, process or cgroup.

mod challenge;
mod exercise;
mod inspect;
mod linux;
mod memory;
mod policy;
mod pressure;
mod simulate;
#[cfg(test)]
mod tests;

use exercise::Lab;
use policy::Policy;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let Some((name, rest)) = args.split_first() else {
        return usage();
    };
    match name.to_str() {
        #[cfg(target_os = "macos")]
        Some("metal" | "--metal-worker") if rest.is_empty() => metal(name == "metal"),
        Some("simulate") => simulate::run(rest, Policy::Reference),
        #[cfg(target_os = "linux")]
        Some("simulate-local") => simulate::run(rest, Policy::Local),
        Some("abi") => challenge::run(rest, challenge::Mode::Abi),
        Some("dispatch") => challenge::run(rest, challenge::Mode::Dispatch),
        Some("memory") => memory::run(rest),
        Some("pressure") => memory::pressure(rest),
        _ => fixed(&args),
    }
}

/// Commands without a geometry. One extra argument refuses the whole line.
fn fixed(args: &[OsString]) -> ExitCode {
    let names: Vec<_> = args
        .iter()
        .map(|a| a.to_str().unwrap_or_default())
        .collect();
    match names.as_slice() {
        [pressure::CHILD] => pressure::child(),
        [policy::IDLE_CHILD] => inspect::child(Policy::Reference),
        #[cfg(target_os = "linux")]
        [policy::LOCAL_CHILD] => inspect::child(Policy::Local),
        ["inspect"] => inspect::run(false, None),
        ["inspect", "--stdin"] => inspect::run(true, None),
        ["load", _] => inspect::load(&args[1], false),
        ["load", _, "--stdin"] => inspect::load(&args[1], true),
        ["observe"] => diagnose(true),
        ["exercise"] => diagnose(false),
        _ => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "Erro: comando inválido — Solução: use hc-guard observe, exercise, inspect, load, abi, dispatch, memory ou pressure"
    );
    ExitCode::from(2)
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

#[cfg(target_os = "macos")]
fn metal(check: bool) -> ExitCode {
    use hermeneutic_driver::device::metal;
    let result = if check {
        std::env::current_exe()
            .map_err(|_| metal::Error::Unavailable)
            .and_then(|path| {
                [64, 128, 256]
                    .into_iter()
                    .try_for_each(|width| metal::check(&path, width))
            })
    } else {
        metal::serve()
    };
    if let Err(error) = result {
        eprintln!(
            "Erro: falha Metal ({error:?}) — Solução: confira a GPU, os limites e a compilação local"
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
