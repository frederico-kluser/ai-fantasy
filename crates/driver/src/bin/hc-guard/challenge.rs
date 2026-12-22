//! Qualification CLI. Corruption controls operate only on the host's
//! returned copy after the worker and its CUDA context have been released.

use hermeneutic_driver::device::{
    image::Image,
    link::Receipt,
    probe::{Difference, Invalid, Job, Pattern, Plan},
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
enum Rejection {
    Original(Difference),
    Control(Difference),
    Missed,
    Output,
}

fn number(text: &OsStr) -> Result<u32, Invalid> {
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

pub(super) fn run(args: &[OsString]) -> ExitCode {
    let explicit = args.last().is_some_and(|arg| arg == "--stdin");
    let args = &args[..args.len() - usize::from(explicit)];
    let [dir, rest @ ..] = args else {
        return usage();
    };
    match Challenge::parse(rest) {
        Ok(challenge) => super::inspect::open(dir, explicit, challenge),
        Err(Invalid::Command) => usage(),
        Err(e) => {
            eprintln!("Erro: lote recusado ({e:?}) — Solução: respeite os limites da sonda");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "Erro: sonda inválida — Solução: use hc-guard abi DIR N BLOCO zero|max|alternating|mixed [--inject CAMPO] [--stdin]"
    );
    ExitCode::from(2)
}

impl Challenge {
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

    pub fn report(self, image: Image, proof: Receipt) -> ExitCode {
        if let Err(reason) = self.emit(image, proof, io::stdout().lock()) {
            eprintln!(
                "Erro: retorno recusado ({reason:?}) — Solução: interrompa a qualificação e confira o primeiro desvio"
            );
            return ExitCode::FAILURE;
        }
        ExitCode::SUCCESS
    }

    fn emit(self, image: Image, mut proof: Receipt, mut out: impl Write) -> Result<(), Rejection> {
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
            "load=ok sha256={} entry=hc_abi_v1 sm=89 missing=500 context_free={} module_free={} launches={} live=0",
            image.digest(),
            proof.context_free,
            proof.module_free,
            u8::from(proof.progress.submitted)
        ).map_err(|_|Rejection::Output)
    }

    fn trace(self, mut out: impl Write, image: Image, proof: &Receipt) -> io::Result<()> {
        let trace = proof.progress;
        writeln!(
            out,
            "diagnostic={:?} sha256={} entry=hc_abi_v1 bytes={} free_before={} submitted={} confirmed={} gpu_ns={} wall_us={} release={:?} injected={:?} domain=0 live=0",
            self.job,
            image.digest(),
            proof.bytes.len(),
            trace.free,
            trace.submitted,
            trace.confirmed,
            trace.gpu_ns,
            trace.wall_us,
            trace.release,
            self.damage
        )?;
        if !proof.bytes.is_empty() {
            write!(out, "readback=")?;
            for value in &proof.bytes {
                write!(out, "{value:02x}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/challenge.rs"]
mod tests;
