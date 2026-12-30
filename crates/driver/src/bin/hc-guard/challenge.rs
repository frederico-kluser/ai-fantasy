//! Qualification CLI. Corruption controls operate only on the host's
//! returned copy after the worker and its CUDA context have been released.

use hermeneutic_driver::device::{
    image::Image,
    link::{Fault, Receipt, Stage},
    probe::{Difference, Invalid, Job, Pattern, Plan, Progress, Vector},
};
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Clone, Copy, Default)]
pub(super) struct Challenge {
    pub job: Job,
    damage: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Rejection {
    Original(Difference),
    Control(Difference),
    Missed,
    Output,
}

pub(super) fn number<T: std::str::FromStr>(text: &OsStr) -> Result<T, Invalid> {
    let s = text.to_str().ok_or(Invalid::Command)?;
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Invalid::Command);
    }
    s.parse().map_err(|_| Invalid::Command)
}

fn pattern(text: &OsStr) -> Result<Pattern, Invalid> {
    match text.to_str() {
        Some("zero") => Ok(Pattern::Zero),
        Some("max") => Ok(Pattern::Max),
        Some("alternating") => Ok(Pattern::Alternating),
        Some("mixed") => Ok(Pattern::Mixed),
        _ => Err(Invalid::Command),
    }
}

fn damage(mode: &OsStr, count: u32) -> Result<usize, Invalid> {
    const FIELDS: [(&str, usize); 12] = [
        ("version", 68),
        ("offset", 108),
        ("size", 76),
        ("alignment", 80),
        ("order", 72),
        ("prefix", 0),
        ("suffix", 2367),
        ("gap1", 1249),
        ("gap2", 1279),
        ("input", 192),
        ("owner", 1276),
        ("field", 1256),
    ];
    if count == 0 {
        return Err(Invalid::Command);
    }
    if mode == "unused" && count < 33 {
        return Ok(1248 + 32 * count as usize);
    }
    FIELDS
        .into_iter()
        .find(|(name, _)| mode == *name)
        .map(|(_, pos)| pos)
        .ok_or(Invalid::Command)
}

#[derive(Clone, Copy)]
pub(super) enum Mode {
    Abi,
    Dispatch,
}

pub(super) fn run(args: &[OsString], mode: Mode) -> ExitCode {
    let explicit = args.last().is_some_and(|arg| arg == "--stdin");
    let args = &args[..args.len() - usize::from(explicit)];
    let [dir, rest @ ..] = args else {
        return usage(mode);
    };
    let command = match mode {
        Mode::Abi => Challenge::parse(rest),
        Mode::Dispatch => Challenge::dispatch(rest),
    };
    match command {
        Ok(challenge) => super::inspect::open(dir, explicit, challenge),
        Err(Invalid::Command) => usage(mode),
        Err(e) => {
            eprintln!("Erro: lote recusado ({e:?}) — Solução: respeite os limites da sonda");
            ExitCode::FAILURE
        }
    }
}

fn usage(mode: Mode) -> ExitCode {
    let help = match mode {
        Mode::Abi => "abi DIR N BLOCO zero|max|alternating|mixed [--inject CAMPO]",
        Mode::Dispatch => "dispatch DIR N BLOCO [--inject sync]",
    };
    eprintln!("Erro: sonda inválida — Solução: use hc-guard {help} [--stdin]");
    ExitCode::from(2)
}

impl Challenge {
    pub(super) fn new(job: Job) -> Self {
        Self { job, damage: None }
    }

    fn parse(args: &[OsString]) -> Result<Self, Invalid> {
        let [n, block, value, opts @ ..] = args else {
            return Err(Invalid::Command);
        };
        let job = Job::Abi(Plan::new(number(n)?, number(block)?, pattern(value)?)?);
        let damage = match opts {
            [] => None,
            [flag, mode] if flag == "--inject" => Some(damage(mode, job.count())?),
            _ => return Err(Invalid::Command),
        };
        Ok(Self { job, damage })
    }

    fn dispatch(args: &[OsString]) -> Result<Self, Invalid> {
        let [n, b, rest @ ..] = args else {
            return Err(Invalid::Command);
        };
        let v = Vector::new(number(n)?, number(b)?)?;
        let vector = match rest {
            [] => v,
            [flag, value] if flag == "--inject" && value == "sync" => v.with_sync_fault()?,
            _ => return Err(Invalid::Command),
        };
        Ok(Self::new(Job::Dispatch(vector)))
    }

    pub fn report(self, image: Image, proof: Receipt) -> ExitCode {
        if let Err(reason) = self.emit(image, proof, io::stdout().lock()) {
            eprintln!(
                "Erro: retorno recusado ({reason:?}) — Solução: interrompa a qualificação e confira o primeiro desvio"
            );
            return ExitCode::FAILURE;
        }
        ExitCode::SUCCESS
    }

    pub(super) fn emit(
        self,
        image: Image,
        mut proof: Receipt,
        mut out: impl Write,
    ) -> Result<(), Rejection> {
        // A peak above its price must still leave the readings that show it.
        if let Job::Memory(probe) = self.job {
            super::memory::table(&mut out, probe, &proof).map_err(|_| Rejection::Output)?;
        }
        self.job
            .verify(&proof.bytes, &proof.progress)
            .map_err(Rejection::Original)?;
        if self.job != Job::Load {
            self.trace(&mut out, image, &proof)
                .map_err(|_| Rejection::Output)?;
        }
        if let Some(pos) = self.damage {
            let target = proof.bytes.get_mut(pos).ok_or(Rejection::Missed)?;
            *target ^= 1;
            self.job
                .verify(&proof.bytes, &proof.progress)
                .map_err(Rejection::Control)?;
            return Err(Rejection::Missed);
        }
        writeln!(
            out,
            "load=ok sha256={} entry={} sm=89 missing=500 context_free={} module_free={} created={} closed={} launches={} live={}",
            image.digest(), self.job.entry().to_string_lossy(),proof.context_free,proof.module_free,
            proof.progress.created,proof.progress.closed,launches(&proof.progress),proof.progress.live()
        ).map_err(|_|Rejection::Output)
    }

    fn status(self, mut out: impl Write, image: Image, trace: Progress) -> io::Result<()> {
        writeln!(
            out,
            "diagnostic={:?} sha256={} entry={} grid={} block={} bytes={} free_before={} submitted={} confirmed={} gpu_ns={} wall_us={} release={:?} created={} closed={} fallback={} sync_control={} injected={:?} domain=0 live={}",
            self.job,
            image.digest(),
            self.job.entry().to_string_lossy(),
            self.job.grid(),
            self.job.block(),
            self.job.size(),
            trace.free,
            trace.submitted,
            trace.confirmed,
            trace.gpu_ns,
            trace.wall_us,
            trace.release,
            trace.created,
            trace.closed,
            trace.fallback,
            self.job.inject_sync(),
            self.damage,
            trace.live()
        )
    }

    pub(super) fn abort(self, mut out: impl Write, image: Image, fault: Fault) -> io::Result<()> {
        if fault.step == Stage::Protocol {
            return writeln!(out, "abort stage=Protocol code={} live=unknown", fault.code);
        }
        self.status(&mut out, image, fault.progress)?;
        if fault.step == Stage::InjectedCapacity {
            capacity_control(&mut out, fault)?;
        }
        writeln!(
            out,
            "abort stage={:?} code={} cleanup={:?} published=0",
            fault.step, fault.code, fault.cleanup
        )
    }

    fn trace(self, mut out: impl Write, image: Image, proof: &Receipt) -> io::Result<()> {
        self.status(&mut out, image, proof.progress)?;
        // The table replaces a dump of up to 16 MiB. Every row was compared.
        if !proof.bytes.is_empty() && !matches!(self.job, Job::Memory(_)) {
            write!(out, "readback=")?;
            for value in &proof.bytes {
                write!(out, "{value:02x}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}

fn capacity_control(out: &mut impl Write, fault: Fault) -> io::Result<()> {
    let detail = match fault.code {
        -601 => "page requested_bytes=2097152 available_bytes=0",
        -602 => "header requested_bytes=96 available_bytes=0",
        -603 => "prefix requested_bytes=32 available_bytes=0",
        -604 => "output requested_bytes=256 available_bytes=0",
        -605 => "pressure requested_bytes=256 available_bytes=255",
        -606 => "device_lost",
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    writeln!(
        out,
        "capacity_control={detail} launches={} emitted=0",
        fault.progress.program.launches
    )
}

/// A sequence counts its launches. The other jobs submit at most one.
fn launches(progress: &Progress) -> u32 {
    progress.program.launches.max(u32::from(progress.submitted))
}

#[cfg(test)]
#[path = "tests/challenge.rs"]
mod tests;
