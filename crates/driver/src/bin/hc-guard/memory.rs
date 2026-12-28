//! Memory probe command. The price is admitted with a live reading before any
//! worker exists and is printed next to what the worker measured.

use super::challenge::{Challenge, number};
use super::exercise::{Failure, Host, Lab};
use super::inspect;
use hermeneutic_driver::capacity::{Footprint, MIB, Sample};
use hermeneutic_driver::device::{
    link::Receipt,
    probe::{Invalid, Job, Probe, memory::PHASES},
};
use hermeneutic_memory::{Budget, Cost, Limits, Plan, Reading, Refusal, probe::plan};
use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;

/// Protocol allowance for the context and its modules. The receipt shows the
/// measured amount apart from the buffers.
const CONTEXT: Cost = Cost {
    device: 512 * MIB,
    pinned: 0,
    pageable: 512 * MIB,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request {
    rows: u64,
    block: u32,
    reader: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Rejection {
    /// Unsupported geometry, regardless of the free memory.
    Shape(Invalid),
    /// The sensors did not give a safe reading.
    Reading(Failure),
    /// Dimensions beyond the integer type and the largest profile that fits.
    Size(hermeneutic_memory::Invalid, u64),
    /// Every exceeded ceiling and the largest profile that fits.
    Budget(Vec<Refusal>, u64),
}

impl std::fmt::Display for Rejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let fit = |rows: &u64| format!("Solução: o maior perfil admissível tem {rows} linhas");
        match self {
            Self::Shape(e) => {
                write!(
                    f,
                    "lote recusado ({e:?}) — Solução: respeite os limites da sonda"
                )
            }
            Self::Reading(e) => {
                write!(
                    f,
                    "leitura recusada ({e:?}) — Solução: confira os sensores locais"
                )
            }
            Self::Size(e, rows) => write!(f, "dimensões recusadas ({e:?}) — {}", fit(rows)),
            Self::Budget(refused, rows) => {
                let reasons: Vec<_> = refused.iter().map(Refusal::to_string).collect();
                write!(f, "lote recusado, {} — {}", reasons.join("; "), fit(rows))
            }
        }
    }
}

fn parse(args: &[OsString]) -> Result<Request, Invalid> {
    let (rows, block, reader) = match args {
        [rows, block] => (rows, block, false),
        [rows, block, flag] if flag == "--reader" => (rows, block, true),
        _ => return Err(Invalid::Command),
    };
    let request = Request {
        rows: number(rows)?,
        block: number(block)?,
        reader,
    };
    // Zero rows and an unsupported block never depend on the free memory.
    Probe::new(request.rows.min(1) as u32, request.block, reader)?;
    Ok(request)
}

fn budget(sample: Sample) -> Budget {
    let used = sample.used;
    Budget {
        limits: Limits::PROBE,
        context: CONTEXT,
        reading: Reading {
            used: Cost {
                device: used.device,
                pinned: used.pinned,
                pageable: used.rss.saturating_sub(used.pinned),
            },
            device: sample.free.device,
            ram: sample.free.ram,
        },
    }
}

/// Price the request with one reading and charge it to the supervised attempt.
fn admit(lab: &mut Lab, host: &mut impl Host, request: Request) -> Result<Probe, Rejection> {
    let budget = budget(lab.reading(host).map_err(Rejection::Reading)?);
    let plan: Plan = plan(request.reader);
    let largest = budget.largest(&plan).unwrap_or(0);
    let price = plan
        .price(request.rows)
        .map_err(|e| Rejection::Size(e, largest))?;
    let cost = budget
        .admit(&price)
        .map_err(|refused| Rejection::Budget(refused, largest))?;
    lab.peak = Footprint {
        rss: cost.rss(),
        pinned: cost.pinned,
        device: cost.device,
        buffers: price.peak().device,
        ..lab.peak
    };
    let rows = u32::try_from(request.rows).map_err(|_| Rejection::Shape(Invalid::Count))?;
    Probe::new(rows, request.block, request.reader).map_err(Rejection::Shape)
}

/// Predicted and observed bytes of each phase, written before any verdict.
pub(super) fn table(mut out: impl Write, probe: Probe, proof: &Receipt) -> io::Result<()> {
    let Ok(price) = probe.price() else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    let trace = probe.trace(&proof.bytes);
    write!(out, "{price}")?;
    for (i, (name, cost)) in price.names.iter().zip(&price.phases).enumerate() {
        writeln!(
            out,
            "observed={name} device={} predicted={} free={} rss={}",
            trace.cost(i),
            cost.device,
            trace.phases[i],
            trace.resident[i + 1]
        )?;
    }
    writeln!(
        out,
        "baseline free={} released={} rss={} context_free={} module_free={} allowance={}",
        trace.before,
        trace.after,
        trace.resident[0],
        proof.context_free,
        proof.module_free,
        CONTEXT.device
    )
}

pub(super) fn run(args: &[OsString]) -> ExitCode {
    let explicit = args.last().is_some_and(|arg| arg == "--stdin");
    let args = &args[..args.len() - usize::from(explicit)];
    let [dir, rest @ ..] = args else {
        return usage();
    };
    let request = match parse(rest) {
        Ok(request) => request,
        Err(Invalid::Command) => return usage(),
        Err(e) => return refuse(&Rejection::Shape(e)),
    };
    supervise(dir, explicit, request).unwrap_or(ExitCode::FAILURE)
}

fn supervise(dir: &std::ffi::OsStr, explicit: bool, request: Request) -> Option<ExitCode> {
    // Any probe names the module. The admitted one replaces it below.
    let any = Probe::new(1, request.block, request.reader).ok()?;
    let image = inspect::reviewed(dir, Job::Memory(any))?;
    let (id, mut host) = inspect::attach(explicit)?;
    let mut lab = Lab::steps(PHASES.len());
    match admit(&mut lab, &mut host, request) {
        Ok(probe) => {
            let challenge = Challenge::new(Job::Memory(probe));
            Some(inspect::module(host, lab, id, (image, challenge)))
        }
        Err(rejection) => {
            lab.report(&mut io::stdout().lock()).ok()?;
            Some(refuse(&rejection))
        }
    }
}

fn refuse(rejection: &Rejection) -> ExitCode {
    eprintln!("Erro: {rejection}");
    ExitCode::FAILURE
}

fn usage() -> ExitCode {
    eprintln!(
        "Erro: sonda inválida — Solução: use hc-guard memory DIR LINHAS BLOCO [--reader] [--stdin]"
    );
    ExitCode::from(2)
}

#[cfg(test)]
#[path = "tests/memory.rs"]
mod tests;
