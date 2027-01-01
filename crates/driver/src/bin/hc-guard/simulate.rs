//! Binary IPC for one supervised batch. Keep the trace separate from the result.
use super::{exercise::Lab, linux::Linux, policy::Policy};
use hermeneutic_driver::cache::WorkerCache;
use hermeneutic_driver::device::{
    image::Image,
    probe::{Job, Progress},
};
use std::{
    ffi::{OsStr, OsString},
    io::{self, Read, Write},
    process::ExitCode,
};

fn request(mut pipe: impl Read) -> Result<(Job, Vec<u8>), &'static str> {
    let job = Job::receive(&mut pipe).map_err(|_| "cabeçalho de lote inválido")?;
    if !matches!(job, Job::Batch(_)) {
        return Err("operação externa inválida");
    }
    let mut bytes = vec![0; job.payload_size()];
    pipe.read_exact(&mut bytes)
        .map_err(|_| "entrada incompleta")?;
    if !matches!(pipe.read(&mut [0]), Ok(0)) {
        return Err("dados excedentes");
    }
    Ok((job, bytes))
}

fn execute(
    policy: Policy,
    image: Image,
    job: Job,
    bytes: &[u8],
    cache: Option<WorkerCache>,
) -> Result<(), String> {
    let id = policy
        .select()
        .map_err(|e| format!("GPU indisponível ({e:?})"))?;
    let mut host = Linux::for_policy(id, policy).map_err(|_| "supervisor indisponível")?;
    let mut lab = if job.program() {
        Lab::program()
    } else {
        Lab::inspection()
    };
    if cache.is_some() {
        lab.charge_cache();
    }
    host.cache = cache;
    host.supply(job, bytes.to_vec());
    host.arm(image);
    let result = lab.load(&mut host, id);
    let closed = host.finish();
    lab.report(&mut io::stderr().lock())
        .map_err(|_| "saída de telemetria")?;
    let (profile, proof) = result.map_err(|e| format!("lote interrompido ({e:?})"))?;
    closed.map_err(|e| format!("encerramento do monitor ({e:?})"))?;
    job.confirm(&proof.bytes, &proof.progress, bytes)
        .map_err(|e| format!("retorno inválido ({e:?})"))?;
    trace(profile, image, job, &proof.progress);
    let mut out = io::stdout().lock();
    out.write_all(image.digest().as_bytes())
        .map_err(|_| "identificação de imagem")?;
    job.send(&mut out).map_err(|_| "identificação do pedido")?;
    hermeneutic_driver::device::link::Receipt::send(Ok(proof), out)
        .map_err(|_| "saída incompleta".into())
}

fn trace(profile: impl std::fmt::Display, image: Image, job: Job, progress: &Progress) {
    eprintln!(
        "{profile} module={} entry={} grid={} block={} rows={} bytes={} gpu_ns={} wall_us={} live={}",
        image.digest(),
        job.entry().to_string_lossy(),
        job.grid(),
        job.block(),
        job.count(),
        job.size(),
        progress.gpu_ns,
        progress.wall_us,
        progress.live()
    );
    if job.program() {
        let totals = progress.program;
        eprintln!(
            "launches={} total_gpu_ns={} total_wall_us={}",
            totals.launches, totals.gpu_ns, totals.wall_us
        );
    }
}

fn options(args: &[OsString]) -> Result<(&OsStr, Option<WorkerCache>), &'static str> {
    match args {
        [dir] => Ok((dir, None)),
        [dir, flag, fd] if flag == "--session-cache" => {
            let cache = WorkerCache::receive(fd).map_err(|_| "cache de compilação inválido")?;
            Ok((dir, Some(cache)))
        }
        _ => Err("opções de simulação inválidas"),
    }
}

pub(super) fn run(args: &[OsString], policy: Policy) -> ExitCode {
    let result = options(args)
        .map_err(String::from)
        .and_then(|(dir, cache)| {
            let (job, data) = request(io::stdin().lock())?;
            let image = Image::open_for(std::path::Path::new(dir), job.image_for(&data))
                .map_err(|e| format!("imagem inválida ({e:?})"))?;
            execute(policy, image, job, &data, cache)
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Erro: {e} — Solução: confira o lote, a placa e o registro do supervisor");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermeneutic_driver::device::probe::Batch;
    use hermeneutic_schema::batch::Mode;

    #[test]
    fn given_a_cache_request_when_parsing_then_a_path_or_unknown_argument_is_rejected() {
        let args = [OsString::from("root")];
        assert!(matches!(options(&args), Ok((_, None))));
        assert!(options(&[]).is_err());
        assert!(options(&["root".into(), "--session-cache".into()]).is_err());
        assert!(options(&["root".into(), "--session-cache".into(), "/tmp/no".into()]).is_err());
        assert!(options(&["root".into(), "--cache".into(), "0".into()]).is_err());
    }

    fn packet(size: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        Job::Batch(Batch::new(Mode::Village, 1, 128).unwrap())
            .send(&mut bytes)
            .unwrap();
        bytes.resize(20 + size, 9);
        bytes
    }
    #[test]
    fn given_exact_words_when_reading_then_the_payload_is_preserved() {
        assert_eq!(request(&packet(96)[..]).unwrap().1, vec![9; 96]);
    }
    #[test]
    fn given_truncated_or_surplus_data_when_reading_then_there_is_no_launch() {
        assert!(request(&packet(95)[..]).is_err());
        assert!(request(&packet(97)[..]).is_err());
        assert!(request(&[0; 4][..]).is_err());
    }
    #[test]
    fn given_a_probe_when_expected_a_batch_then_the_program_is_refused() {
        let mut wire = Vec::new();
        Job::Load.send(&mut wire).unwrap();
        assert!(request(&wire[..]).is_err());
    }
}
