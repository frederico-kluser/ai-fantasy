//! Supervised preflight and optional, separately admitted PTX load. No arbitrary commands.

use super::challenge::Challenge;
use super::exercise::{Host, Lab};
use super::linux::Linux;
use super::policy::Policy;
use hermeneutic_driver::device::{self, Error, LocalId, Profile};
use hermeneutic_driver::device::{
    image::Image,
    link::{Fault, Receipt},
    probe::Job,
};
use hermeneutic_driver::telemetry;
use std::io::{self, Read, Write};
use std::process::ExitCode;

pub(super) trait Probe: Host {
    fn request(&mut self, id: LocalId) -> Result<(), Error>;
    fn reply(&mut self) -> Option<Result<Profile, Error>>;
}

pub(super) trait Loader: Probe {
    fn permits(&self) -> usize {
        1
    }
    /// Work started by the authorization at this position.
    fn step(&self, index: usize) -> &'static str;
    fn now_us(&self) -> u64;
    fn activate(&mut self) -> Result<(), Error>;
    /// Arrival time of the request to answer. May wait until the next sample.
    fn pending(&mut self) -> Option<u64>;
    /// Whether a request is already here. Never waits for one.
    fn arrived(&mut self) -> bool;
    fn permit(&mut self) -> Result<(), Error>;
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

pub(super) fn resolve(explicit: bool) -> Result<LocalId, Error> {
    let requested = if explicit {
        Some(selector(io::stdin().lock())?)
    } else {
        None
    };
    telemetry::select(requested)
}

pub(super) fn load(dir: &std::ffi::OsStr, explicit: bool) -> ExitCode {
    open(dir, explicit, Challenge::default())
}

pub(super) fn open(dir: &std::ffi::OsStr, explicit: bool, challenge: Challenge) -> ExitCode {
    match reviewed(dir, challenge.job) {
        Some(image) => run(explicit, Some((image, challenge))),
        None => ExitCode::FAILURE,
    }
}

/// Reviewed module of a job. A refusal is already explained when this returns.
pub(super) fn reviewed(dir: &std::ffi::OsStr, job: Job) -> Option<Image> {
    Image::open_for(std::path::Path::new(dir), job.image())
        .inspect_err(|issue| {
            eprintln!(
                "Erro: módulo recusado ({issue:?}) — Solução: confira a imagem e o manifesto revisados"
            );
        })
        .ok()
}

/// Selected adapter and its supervisor. No worker or context exists yet.
pub(super) fn attach(explicit: bool) -> Option<(LocalId, Linux)> {
    let id = resolve(explicit)
        .inspect_err(|error| {
            eprintln!(
                "Erro: seleção recusada ({error:?}) — Solução: confira a placa e o seletor local"
            );
        })
        .ok()?;
    let host = Linux::for_device(id);
    if host.is_err() {
        eprintln!("Erro: supervisor indisponível — Solução: verifique os recursos locais");
    }
    Some((id, host.ok()?))
}

pub(super) fn run(explicit: bool, image: Option<(Image, Challenge)>) -> ExitCode {
    let Some((id, mut host)) = attach(explicit) else {
        return ExitCode::FAILURE;
    };
    if let Some((image, challenge)) = image {
        return module(host, Lab::inspection(), id, (image, challenge));
    }
    let mut lab = Lab::inspection();
    let result = lab.inspect(&mut host, id);
    let closed = host.finish();
    let result = result.and_then(|profile| closed.map(|()| profile));
    report(&lab, result)
}

pub(super) fn module(
    mut host: Linux,
    mut lab: Lab,
    id: LocalId,
    (image, challenge): (Image, Challenge),
) -> ExitCode {
    host.job = challenge.job;
    host.arm(image);
    let result = lab.load(&mut host, id);
    let closed = host.finish();
    let result = result.and_then(|pair| closed.map(|()| pair));
    let (profile, proof) = match result {
        Ok(pair) => pair,
        Err(e) => {
            if let super::exercise::Failure::Module(fault) = &e
                && challenge.abort(io::stdout().lock(), image, *fault).is_err()
            {
                eprintln!("Erro: rastro incompleto — Solução: confira a saída de diagnóstico");
            }
            return report(&lab, Err(e));
        }
    };
    let status = report(&lab, Ok(profile));
    if status != ExitCode::SUCCESS {
        return status;
    }
    challenge.report(image, proof)
}

pub(super) fn report(lab: &Lab, result: Result<Profile, super::exercise::Failure>) -> ExitCode {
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

fn reservation(input: &mut impl Read, output: &mut impl Write) -> bool {
    let mut reply = [0; 1];
    output.write_all(b"P").is_ok()
        && output.flush().is_ok()
        && input.read_exact(&mut reply).is_ok()
        && &reply == b"Y"
}

fn handshake(policy: Policy, input: &mut impl Read) -> Result<Option<(u64, LocalId)>, Error> {
    let mut attempt = [0_u8; 8];
    match input.read(&mut attempt[..1]) {
        // Only an idle exercise can stop before the profile request.
        Ok(0) if matches!(policy, Policy::Reference) => return Ok(None),
        Ok(1) => (),
        _ => return Err(Error::Protocol),
    }
    input
        .read_exact(&mut attempt[1..])
        .map_err(|_| Error::Protocol)?;
    Ok(Some((
        u64::from_le_bytes(attempt),
        LocalId::receive(input)?,
    )))
}

pub(super) fn prepare(
    policy: Policy,
    input: &mut impl Read,
    output: &mut impl Write,
) -> Result<Option<Result<device::Ready, Error>>, Error> {
    let Some((attempt, id)) = handshake(policy, input)? else {
        return Ok(None);
    };
    let prepared = policy.prepare(attempt, id);
    if matches!(prepared, Err(Error::Protocol)) {
        return Err(Error::Protocol);
    }
    let profile = prepared
        .as_ref()
        .map(device::Ready::profile)
        .map_err(|e| *e);
    Profile::send(profile, output)?;
    Ok(Some(prepared))
}

fn work(policy: Policy, input: &mut impl Read, mut output: impl Write) -> Result<(), Error> {
    let Some(prepared) = prepare(policy, input, &mut output)? else {
        return Ok(());
    };
    let mut digest = [0; 64];
    match input.read(&mut digest[..1]) {
        Ok(0) => return Ok(()),
        Ok(1) => (),
        _ => return Err(Error::Protocol),
    }
    input
        .read_exact(&mut digest[1..])
        .map_err(|_| Error::Protocol)?;
    let job = policy.read_job(&mut *input)?;
    let mut data = vec![0; job.payload_size()];
    input.read_exact(&mut data).map_err(|_| Error::Protocol)?;
    let result = prepared?.execute(&digest, job, &data, || reservation(input, &mut output));
    answer(&mut output, &digest, job, result)?;
    // Keep the worker available for the last supervised measurement.
    match input.read(&mut [0; 1]) {
        Ok(0) => Ok(()),
        _ => Err(Error::Protocol),
    }
}

pub(super) fn answer(
    mut output: impl Write,
    digest: &[u8; 64],
    job: Job,
    result: Result<Receipt, Fault>,
) -> Result<(), Error> {
    output.write_all(b"R").map_err(|_| Error::Protocol)?;
    output.write_all(digest).map_err(|_| Error::Protocol)?;
    job.send(&mut output).map_err(|_| Error::Protocol)?;
    Receipt::send(result, &mut output).map_err(|_| Error::Protocol)
}

pub(super) fn child(policy: Policy) -> ExitCode {
    match work(policy, &mut io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn given_a_local_simulation_when_the_private_handshake_stops_then_no_profile_is_emitted() {
        let mut output = Vec::new();
        assert_eq!(
            work(Policy::Local, &mut &[][..], &mut output),
            Err(Error::Protocol)
        );
        assert_eq!(
            work(Policy::Local, &mut &[1; 23][..], &mut output),
            Err(Error::Protocol)
        );
        assert_eq!(work(Policy::Reference, &mut &[][..], &mut output), Ok(()));
        assert!(output.is_empty());
    }

    #[test]
    fn given_a_local_simulation_when_reading_the_private_identity_then_the_next_frame_is_preserved()
    {
        let key = LocalId::parse("GPU-01234567-89ab-cdef-0123-456789abcdef").unwrap();
        let mut bytes = 7_u64.to_le_bytes().to_vec();
        key.send(&mut bytes).unwrap();
        bytes.extend([42; 64]);
        let mut input = bytes.as_slice();

        assert_eq!(handshake(Policy::Local, &mut input), Ok(Some((7, key))));
        assert_eq!(input, &[42; 64]);
    }
}
