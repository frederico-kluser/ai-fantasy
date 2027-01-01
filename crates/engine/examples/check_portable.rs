//! POR-02. Usage: check_portable WORKER WIDTH OUT [INPUT].
//! OUT must be a fresh directory in trusted private storage. Accept a run
//! only after successful process exit. Copy only cut.hcf and walk.hcw to
//! the other host. Keep the comparison transcripts private on each host.
use hermeneutic_core::{Error, LocalGpu};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

#[path = "check_portable/consumer.rs"]
mod consumer;
#[path = "check_market/market.rs"]
mod market;

fn client(worker: &Path) -> Result<LocalGpu, Error> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        hermeneutic_core::Gpu::open(worker, root).map(LocalGpu::from)
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        LocalGpu::open(worker, root)
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    )))]
    {
        let _ = (worker, root);
        Err(Error::Worker)
    }
}

fn receive(path: &Path, name: &str) -> io::Result<Vec<u8>> {
    // Outer transport bound. Each replay checks its own stricter envelope.
    const LIMIT: usize = 1024 * 1024;
    let mut bytes = Vec::new();
    fs::File::open(path.join(name))?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

fn private(path: &Path) -> io::Result<()> {
    let mut dir = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut dir, 0o700);
    dir.create(path)
}

fn publish(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn run(worker: &Path, width: u32, out: &Path, source: Option<&Path>) -> io::Result<()> {
    let gpu = client(worker).map_err(|e| io::Error::other(format!("{e:?}")))?;
    let input = match source {
        Some(path) => Some((receive(path, "cut.hcf")?, receive(path, "walk.hcw")?)),
        None => None,
    };
    let pair = input.as_ref().map(|(a, b)| (&a[..], &b[..]));
    private(out)?;
    consumer::play(&gpu, width, pair, |name, bytes| {
        publish(&out.join(name), bytes)
    })?;
    println!("portable width={width} days=15,30 people=100 queries=400 door=locked");
    Ok(())
}

fn usage() -> ExitCode {
    eprintln!(
        "Erro: argumentos inválidos — Solução: use check_portable WORKER 64|128|256 OUT [INPUT]"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [worker, width, out, extra @ ..] = &args[..] else {
        return usage();
    };
    let Some(width @ (64 | 128 | 256)) = width.to_str().and_then(|w| w.parse().ok()) else {
        return usage();
    };
    if extra.len() > 1 {
        return usage();
    }
    let source = extra.first().map(Path::new);
    match run(Path::new(worker), width, Path::new(out), source) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!(
                "Erro: ensaio interrompido ({error}) — Solução: confira a GPU, os arquivos e a pasta nova"
            );
            ExitCode::FAILURE
        }
    }
}
