//! Context-free, supervised CUDA device inspection. No arbitrary commands.

use super::exercise::{Host, Lab};
use super::linux::Linux;
use hermeneutic_driver::device::{self, Error, LocalId, Profile};
use hermeneutic_driver::telemetry::{self, Worker};
use std::io::{self, Read, Write};
use std::process::ExitCode;

pub(super) trait Probe: Host {
    fn request(&mut self, id: LocalId) -> Result<(), Error>;
    fn reply(&mut self) -> Option<Result<Profile, Error>>;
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

pub(super) fn run(explicit: bool) -> ExitCode {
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
    let mut lab = Lab::inspection();
    let result = lab.inspect(&mut host, id);
    let closed = host.finish();
    let result = result.and_then(|profile| closed.map(|()| profile));
    report(&lab, result)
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
    if !Worker::isolated(u64::from_le_bytes(attempt)) {
        return Err(Error::Protocol);
    }
    let id = LocalId::receive(input)?;
    Profile::send(device::inspect(id), &mut output)?;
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
