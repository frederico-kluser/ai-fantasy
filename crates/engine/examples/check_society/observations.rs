//! Host-only measurements. No duration or observation enters a game command.
use std::{
    fmt::Write,
    fs,
    io::Write as _,
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::PathBuf,
    time::Instant,
};

pub(super) struct Record {
    root: PathBuf,
    width: u32,
    metrics: String,
}

impl Record {
    pub(super) fn new(width: u32) -> Self {
        let root = PathBuf::from(std::env::var_os("HC_OBSERVATIONS").unwrap());
        let meta = root.symlink_metadata().unwrap();
        assert!(meta.is_dir() && meta.mode() & 0o7777 == 0o700);
        assert_eq!(root.canonicalize().unwrap(), root);
        Self {
            root,
            width,
            metrics: String::new(),
        }
    }

    pub(super) fn time<R>(&mut self, name: &str, task: impl FnOnce() -> R) -> R {
        let start = Instant::now();
        let result = task();
        let ns = start.elapsed().as_nanos();
        writeln!(&mut self.metrics, "time {name}_ns={ns}").unwrap();
        result
    }

    fn write(&self, suffix: &str, body: &[u8]) {
        assert!(!body.is_empty());
        let path = self.root.join(format!("{}{suffix}", self.width));
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path)
            .unwrap();
        file.write_all(body).unwrap();
        file.sync_all().unwrap();
    }

    pub(super) fn cut(&self, name: &str, data: &[u8]) {
        assert!(data.starts_with(b"HCU1LE\r\n"));
        self.write(&format!("-{name}.hcu"), data);
    }

    pub(super) fn finish(mut self, measures: &str) {
        assert!(measures.is_ascii() && measures.ends_with('\n'));
        self.metrics.push_str(measures);
        self.write(".txt", self.metrics.as_bytes());
    }
}
