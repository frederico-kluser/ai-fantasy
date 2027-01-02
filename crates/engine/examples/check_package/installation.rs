//! Only the consumer knows how to prepare and move a game installation.
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const LIMIT: u64 = 128 << 20;

fn require(ok: bool) -> io::Result<()> {
    ok.then_some(()).ok_or(io::ErrorKind::InvalidData.into())
}

fn folder(path: &Path) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    require(meta.is_dir() && meta.mode() & 0o7777 == 0o700 && path.canonicalize()? == path)
}

fn empty(path: &Path) -> io::Result<()> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(io::ErrorKind::AlreadyExists.into()),
    }
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    require(meta.is_file() && (1..=LIMIT).contains(&meta.len()))?;
    require(path.canonicalize()? == path)?;
    fs::read(path)
}

struct Component {
    name: &'static str,
    mode: u32,
    bytes: Vec<u8>,
}

impl Component {
    fn check(&self, dir: &Path) -> io::Result<()> {
        let path = dir.join(self.name);
        let meta = path.symlink_metadata()?;
        require(meta.nlink() == 1 && meta.mode() & 0o7777 == self.mode)?;
        require(read(&path)? == self.bytes)
    }

    fn write(&self, dir: &Path, bytes: &[u8]) -> io::Result<()> {
        require(bytes == self.bytes)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(self.mode)
            .open(dir.join(self.name))?;
        file.write_all(bytes)?;
        file.sync_all()?;
        self.check(dir)
    }
}

pub(super) struct Installations {
    root: PathBuf,
    parts: [Component; 5],
}

impl Installations {
    pub(super) fn new(play: &Path, game: &Path, world: &[u8], width: u32) -> io::Result<Self> {
        let key = match width {
            64 => "HC_DELIVERY_64",
            128 => "HC_DELIVERY_128",
            256 => "HC_DELIVERY",
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        };
        let base = std::env::var_os(key).ok_or(io::ErrorKind::NotFound)?;
        Self::at(base.into(), play, game, world)
    }

    pub(super) fn at(root: PathBuf, play: &Path, game: &Path, world: &[u8]) -> io::Result<Self> {
        folder(&root)?;
        require(root.read_dir()?.next().is_none())?;
        require(
            world.starts_with(b"HCU1LE\r\n") && world.len() > 8 && world.len() <= LIMIT as usize,
        )?;
        let binary = |name, path: &Path| -> io::Result<Component> {
            Ok(Component {
                name,
                mode: 0o700,
                bytes: read(path)?,
            })
        };
        let data = |name, bytes: &[u8]| Component {
            name,
            mode: 0o600,
            bytes: bytes.to_vec(),
        };
        let parts = [
            binary("hc-game", game)?,
            binary("hc-guard", play)?,
            data("world.hcu", world),
            data("LICENSE", include_bytes!("LICENSE")),
            data("README.md", include_bytes!("README.md")),
        ];
        let this = Self { root, parts };
        let a = this.root.join("A");
        DirBuilder::new().mode(0o700).create(&a)?;
        for part in &this.parts {
            part.write(&a, &part.bytes)?;
        }
        this.check(&a)?;
        Ok(this)
    }

    fn check(&self, path: &Path) -> io::Result<()> {
        folder(path)?;
        require(path.read_dir()?.count() == self.parts.len())?;
        self.parts.iter().try_for_each(|part| part.check(path))
    }

    pub(super) fn server_a(&self) -> PathBuf {
        self.root.join("A/hc-game")
    }

    pub(super) fn server_b(&self) -> PathBuf {
        self.root.join("B/hc-game")
    }

    pub(super) fn transfer(&self) -> io::Result<()> {
        let a = self.root.join("A");
        let b = self.root.join("B");
        let hidden = self.root.join("suspended");
        folder(&self.root)?;
        self.check(&a)?;
        empty(&hidden)?;
        DirBuilder::new().mode(0o700).create(&b)?;
        for part in &self.parts {
            part.write(&b, &read(&a.join(part.name))?)?;
        }
        self.check(&b)?;
        fs::rename(a, hidden)
    }

    pub(super) fn verify(&self) -> io::Result<()> {
        let a = self.root.join("A");
        let hidden = self.root.join("suspended");
        folder(&self.root)?;
        empty(&a)?;
        self.check(&hidden)?;
        self.check(&self.root.join("B"))?;
        fs::rename(hidden, &a)?;
        self.check(&a)
    }
}
