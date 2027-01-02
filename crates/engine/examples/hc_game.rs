//! The local game server. Its only external interface is one supervised
//! stdio session. It never opens a network endpoint or an authoring channel.
use hermeneutic_core::{Backend, LocalGpu, package::Session, world::Error};
use std::{
    env,
    io::{self, BufRead, Write},
    path::Path,
};

#[path = "hc_game/frames.rs"]
mod frames;
#[path = "hc_game/storage.rs"]
mod storage;
use frames::{Frame, Options};
use storage::Store;

struct Server {
    gpu: LocalGpu,
    session: Session,
    store: Store,
}

impl Server {
    fn open(root: &Path, opts: Options) -> Result<Self, Error> {
        let mut gpu = LocalGpu::open(root.join("hc-guard"), "").map_err(|_| Error::Rules)?;
        if gpu.backend() != Backend::Metal {
            return Err(Error::Rules);
        }
        let dir = env::current_dir()?;
        if root == dir {
            return Err(Error::Rules);
        }
        let world = storage::read(&root.join("world.hcu"))?;
        let mut store = Store::open(&dir, opts.source)?;
        let mut session = match store.input() {
            None => Session::open(&mut gpu, opts.width, &world)?,
            Some(data) => Session::resume(&mut gpu, opts.width, &world, data)?,
        };
        if let Some(branch) = opts.fork {
            session.fork(branch)?
        }
        store.commit(&session.save()?)?;
        Ok(Self {
            gpu,
            session,
            store,
        })
    }

    fn run(&mut self, line: &str) -> Result<String, Error> {
        if let Some(n) = frames::slot(line) {
            return match self.store.snapshot(n) {
                Ok(()) => Ok(format!("SAVED {n}")),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(Error::Format),
                Err(e) => Err(e.into()),
            };
        }
        let (response, changed) = self.session.apply(&mut self.gpu, line)?;
        if changed {
            self.store.commit(&self.session.save()?)?;
        }
        Ok(response)
    }

    fn serve(mut self, mut input: impl BufRead, mut output: impl Write) -> Result<(), Error> {
        loop {
            let result = match frames::read(&mut input)? {
                Frame::End => return Ok(()),
                Frame::Invalid => Err(Error::Format),
                Frame::Line(line) if line == "QUIT" => {
                    writeln!(output, "BYE")?;
                    return Ok(output.flush()?);
                }
                Frame::Line(line) => self.run(&line),
            };
            match result {
                Ok(response) => writeln!(output, "{response}")?,
                Err(Error::Format) => writeln!(output, "ERR")?,
                Err(e) => return Err(e),
            }
            output.flush()?;
        }
    }
}

fn launch() -> Result<(), Error> {
    let args = env::args_os().skip(1).take(6).collect::<Vec<_>>();
    let fields = args
        .iter()
        .map(|v| v.to_str().ok_or(Error::Format))
        .collect::<Result<Vec<_>, _>>()?;
    let options = Options::parse(&fields)?;
    let exe = env::current_exe()?;
    let server = Server::open(exe.parent().ok_or(Error::Format)?, options)?;
    server.serve(io::stdin().lock(), io::stdout().lock())
}

fn main() -> std::process::ExitCode {
    match launch() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!(
                "Erro: partida recusada ({e:?}) — Solução: confira o perfil Metal, a pasta privada, o pacote completo e o último corte confirmado"
            );
            std::process::ExitCode::FAILURE
        }
    }
}
