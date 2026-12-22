//! Supervised preflight and optional, separately admitted PTX load. No arbitrary commands.

use super::exercise::{Host, Lab};
use super::linux::Linux;
use hermeneutic_driver::device::{self, Error, LocalId, Profile};
use hermeneutic_driver::device::{
    image::Image,
    link::{Fault, Receipt},
};
use hermeneutic_driver::telemetry;
use std::io::{self, Read, Write};
use std::process::ExitCode;

pub(super) trait Probe: Host {
    fn request(&mut self, id: LocalId) -> Result<(), Error>;
    fn reply(&mut self) -> Option<Result<Profile, Error>>;
}

pub(super) trait Loader: Probe {
    fn activate(&mut self) -> Result<(), Error>;
    fn loaded(&mut self) -> Option<Result<Receipt, Fault>>;
}

pub(super) fn selector(stream: impl Read) -> Result<LocalId, Error> {
    let mut text = String::new();
    stream
        .take(42)
        .read_to_string(&mut text)
        .map_err(|_| Error::InvalidSelector)?;
    LocalId::parse(text.strip_suffix('\n').unwrap_or(&text))
}

fn resolve(explicit: bool) -> Result<LocalId, Error> {
    let requested = if explicit {
        Some(selector(io::stdin().lock())?)
    } else {
        None
    };
    telemetry::select(requested)
}

pub(super) fn load(dir: &std::ffi::OsStr, explicit: bool) -> ExitCode {
    match Image::open(std::path::Path::new(dir)) {
        Ok(image) => run(explicit, Some(image)),
        Err(issue) => {
            eprintln!(
                "Erro: módulo recusado ({issue:?}) — Solução: confira a imagem e o manifesto revisados"
            );
            ExitCode::FAILURE
        }
    }
}

pub(super) fn run(explicit: bool, image: Option<Image>) -> ExitCode {
    let id = match resolve(explicit) {
        Ok(id) => id,
        Err(error) => {
            eprintln!(
                "Erro: seleção recusada ({error:?}) — Solução: confira a placa e o seletor local"
            );
            return ExitCode::FAILURE;
        }
    };
    let Ok(mut host) = Linux::for_device(id) else {
        eprintln!("Erro: supervisor indisponível — Solução: verifique os recursos locais");
        return ExitCode::FAILURE;
    };
    if let Some(image) = image {
        host.arm(image);
        return module(host, id, image);
    }
    let mut lab = Lab::inspection();
    let result = lab.inspect(&mut host, id);
    let closed = host.finish();
    let result = result.and_then(|profile| closed.map(|()| profile));
    report(&lab, result)
}

fn module(mut host: Linux, id: LocalId, image: Image) -> ExitCode {
    let mut lab = Lab::inspection();
    let result = lab.load(&mut host, id);
    let closed = host.finish();
    let result = result.and_then(|pair| closed.map(|()| pair));
    let (profile, proof) = match result {
        Ok(pair) => pair,
        Err(e) => return report(&lab, Err(e)),
    };
    let status = report(&lab, Ok(profile));
    if status != ExitCode::SUCCESS {
        return status;
    }
    let result = writeln!(
        io::stdout().lock(),
        "load=ok sha256={} entry=hc_probe_v1 sm=89 missing=500 context_free={} module_free={} launches=0 live=0",
        image.digest(),
        proof.context_free,
        proof.module_free
    );
    if result.is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn report(lab: &Lab, result: Result<Profile, super::exercise::Failure>) -> ExitCode {
    let mut output = io::stdout().lock();
    if lab.report(&mut output).is_err() {
        return ExitCode::FAILURE;
    }
    match result {
        Ok(profile)
            if writeln!(
                output,
                "{profile} cuda_free_min={}",
                lab.available(&profile)
            )
            .is_ok() =>
        {
            ExitCode::SUCCESS
        }
        Ok(_) => ExitCode::FAILURE,
        Err(reason) => {
            eprintln!(
                "Erro: inspeção recusada ({reason:?}) — Solução: corrija a causa e repita a admissão"
            );
            ExitCode::FAILURE
        }
    }
}

fn work(input: &mut impl Read, mut output: impl Write) -> Result<(), Error> {
    let mut attempt = [0_u8; 8];
    match input.read(&mut attempt[..1]) {
        Ok(0) => return Ok(()), // No work in an idle exercise. EOF is an orderly stop.
        Ok(1) => (),
        _ => return Err(Error::Protocol),
    }
    input
        .read_exact(&mut attempt[1..])
        .map_err(|_| Error::Protocol)?;
    let id = LocalId::receive(input)?;
    let prepared = device::Ready::prepare(u64::from_le_bytes(attempt), id);
    if matches!(prepared, Err(Error::Protocol)) {
        return Err(Error::Protocol);
    }
    let profile = prepared
        .as_ref()
        .map(device::Ready::profile)
        .map_err(|e| *e);
    Profile::send(profile, &mut output)?;
    let mut digest = [0; 64];
    match input.read(&mut digest[..1]) {
        Ok(0) => return Ok(()),
        Ok(1) => (),
        _ => return Err(Error::Protocol),
    }
    input
        .read_exact(&mut digest[1..])
        .map_err(|_| Error::Protocol)?;
    let result = prepared?.load(&digest);
    Receipt::send(result, &mut output).map_err(|_| Error::Protocol)?;
    // Keep the worker available for the last supervised measurement.
    match input.read(&mut [0; 1]) {
        Ok(0) => Ok(()),
        _ => Err(Error::Protocol),
    }
}

pub(super) fn child() -> ExitCode {
    match work(&mut io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
