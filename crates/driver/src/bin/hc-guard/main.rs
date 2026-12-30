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
        #[cfg(target_os = "macos")]
        Some("metal-memory") => metal_memory(rest),
        #[cfg(target_os = "macos")]
        Some("metal-arenas") => metal_arenas(rest),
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
    metal_result(result)
}

#[cfg(target_os = "macos")]
fn geometry(args: &[OsString]) -> Option<(u32, u32, bool)> {
    let (rows, width, reader) = match args {
        [rows, width] => (rows, width, false),
        [rows, width, option] if option == "--reader" => (rows, width, true),
        _ => return None,
    };
    Some((
        challenge::number(rows).ok()?,
        challenge::number(width).ok()?,
        reader,
    ))
}

#[cfg(target_os = "macos")]
fn arena_width(args: &[OsString]) -> Option<u32> {
    let [width] = args else { return None };
    match challenge::number(width).ok()? {
        width @ (64 | 128 | 256) => Some(width),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn metal_arenas(args: &[OsString]) -> ExitCode {
    use hermeneutic_driver::device::metal;
    let Some(width) = arena_width(args) else {
        eprintln!(
            "Erro: comando inválido — Solução: use hc-guard metal-arenas LARGURA (64, 128 ou 256)"
        );
        return ExitCode::from(2);
    };
    let result = std::env::current_exe()
        .map_err(|_| metal::Error::Unavailable)
        .and_then(|path| metal::measure_arenas(&path, width));
    metal_result(result)
}

#[cfg(target_os = "macos")]
fn metal_memory(args: &[OsString]) -> ExitCode {
    use hermeneutic_driver::device::metal;
    let Some((rows, width, reader)) = geometry(args) else {
        eprintln!("Erro: comando inválido — Solução: use hc-guard metal-memory N BLOCO [--reader]");
        return ExitCode::from(2);
    };
    let result = std::env::current_exe()
        .map_err(|_| metal::Error::Unavailable)
        .and_then(|path| metal::measure(&path, rows, width, reader));
    if result == Err(metal::Error::Input)
        && let Some(reason) = metal_refusal(rows, reader)
    {
        eprintln!("{reason}");
        return ExitCode::FAILURE;
    }
    metal_result(result)
}

// Explain the fixed ceilings only. Live sensors belong to the supervisor.
#[cfg(target_os = "macos")]
fn metal_refusal(rows: u32, reader: bool) -> Option<String> {
    use hermeneutic_memory::{Budget, Cost, Limits, Reading, Refusal, probe};
    let ceilings = Budget {
        limits: Limits::PROBE,
        context: Cost::default(),
        reading: Reading {
            used: Cost::default(),
            device: u64::MAX,
            ram: u64::MAX,
        },
    };
    let plan = probe::plan(reader);
    let price = plan.price(rows.into()).ok()?;
    let refused = ceilings.admit(&price).err()?;
    let reasons: Vec<_> = refused.iter().map(Refusal::to_string).collect();
    let largest = ceilings.largest(&plan)?;
    Some(format!(
        "Erro: lote recusado, {} — Solução: o maior perfil admissível tem {largest} linhas",
        reasons.join(", ")
    ))
}

#[cfg(target_os = "macos")]
fn metal_result(result: Result<(), hermeneutic_driver::device::metal::Error>) -> ExitCode {
    if let Err(error) = result {
        eprintln!(
            "Erro: falha Metal ({error:?}) — Solução: confira a GPU, os limites e a compilação local"
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(all(test, target_os = "macos"))]
mod metal_arena_tests {
    use super::arena_width;
    use std::ffi::OsString;

    #[test]
    fn given_arena_widths_when_parsing_then_allow_only_one_supported_block() {
        assert_eq!(arena_width(&["64"].map(OsString::from)), Some(64));
        assert_eq!(arena_width(&["128"].map(OsString::from)), Some(128));
        assert_eq!(arena_width(&["256"].map(OsString::from)), Some(256));
        assert_eq!(arena_width(&[]), None);
        assert_eq!(arena_width(&["64", "--reader"].map(OsString::from)), None);
        assert_eq!(arena_width(&["1", "64"].map(OsString::from)), None);
    }

    #[test]
    fn given_a_foreign_arena_width_when_parsing_then_refuse_before_submission() {
        assert_eq!(arena_width(&["63"].map(OsString::from)), None);
        assert_eq!(arena_width(&["512"].map(OsString::from)), None);
        assert_eq!(arena_width(&["+64"].map(OsString::from)), None);
        assert_eq!(arena_width(&["64 "].map(OsString::from)), None);
        assert_eq!(arena_width(&["4294967296"].map(OsString::from)), None);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod metal_memory_tests {
    use super::{geometry, metal_refusal};
    use std::ffi::OsString;

    #[test]
    fn given_one_row_too_many_when_refused_then_name_the_phase_ceiling_gap_and_limit() {
        assert_eq!(
            metal_refusal(381_301, false).as_deref(),
            Some(
                "Erro: lote recusado, a fase step pede 20971520 bytes e o teto Buffers aceita 16777216, \
             faltam 4194304 — Solução: o maior perfil admissível tem 381300 linhas"
            )
        );
        assert_eq!(
            metal_refusal(190_650, true).as_deref(),
            Some(
                "Erro: lote recusado, a fase step pede 18874368 bytes e o teto Buffers aceita 16777216, \
             faltam 2097152 — Solução: o maior perfil admissível tem 190649 linhas"
            )
        );
        assert_eq!(metal_refusal(0, false), None);
        assert_eq!(metal_refusal(381_300, false), None);
        assert_eq!(metal_refusal(190_649, true), None);
    }

    #[test]
    fn given_exact_geometry_when_parsing_then_only_a_trailing_reader_is_optional() {
        assert_eq!(
            geometry(&["1026", "64"].map(OsString::from)),
            Some((1026, 64, false))
        );
        assert_eq!(
            geometry(&["33", "256", "--reader"].map(OsString::from)),
            Some((33, 256, true))
        );
        assert_eq!(geometry(&["33", "64", "--stdin"].map(OsString::from)), None);
        assert_eq!(
            geometry(&["1", "64", "--reader", "--reader"].map(OsString::from)),
            None
        );
    }

    #[test]
    fn given_non_decimal_or_oversized_words_when_parsing_then_refuse_before_submission() {
        assert_eq!(geometry(&["+1", "64"].map(OsString::from)), None);
        assert_eq!(geometry(&["1", "64 "].map(OsString::from)), None);
        assert_eq!(geometry(&["4294967296", "64"].map(OsString::from)), None);
    }
}
