//! External game client. It uses only the public line protocol.
//! The test coordinator separately compares private checkpoint files.
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

pub(super) struct Client {
    process: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    work: PathBuf,
}

pub(super) fn directory(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("hc-{}-{name}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&folder).unwrap();
    folder
}

impl Client {
    pub(super) fn start(server: &Path, width: u32, work: PathBuf, options: &[&str]) -> Self {
        assert!(server.is_absolute());
        let mut process = Command::new(server)
            .current_dir(&work)
            .env("PATH", "/usr/bin:/bin")
            .env_remove("HC_OBSERVATIONS")
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("HC_DELIVERY")
            .env_remove("HC_DELIVERY_64")
            .env_remove("HC_DELIVERY_128")
            .args(["--width", &width.to_string()])
            .args(options)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let input = process.stdin.take().unwrap();
        let output = BufReader::new(process.stdout.take().unwrap());
        let mut client = Self {
            process,
            input,
            output,
            work,
        };
        // The first reply is a publication barrier. A spawned server can still
        // be replaying its checkpoint and must not be inspected before then.
        let ready = client.ask("CAPS");
        assert!(ready.starts_with("CAPS places=0,1,2,42 "));
        client
    }

    pub(super) fn ask(&mut self, line: &str) -> String {
        writeln!(self.input, "{line}").unwrap();
        self.input.flush().unwrap();
        let mut text = String::new();
        let size = self.output.read_line(&mut text).unwrap();
        assert!((2..=512).contains(&size) && text.is_ascii() && text.ends_with('\n'));
        text.pop();
        text
    }

    pub(super) fn live(&self) -> Vec<u8> {
        fs::read(self.work.join("live.hcu")).unwrap()
    }

    pub(super) fn save(&mut self) -> Vec<u8> {
        assert_eq!(self.ask("SAVE 0"), "SAVED 0");
        assert_eq!(self.ask("SAVE 0"), "ERR");
        self.saved(0)
    }

    pub(super) fn saved(&self, slot: u8) -> Vec<u8> {
        let image = fs::read(self.work.join(format!("save-{slot}.hcu"))).unwrap();
        assert!(self.live() == image);
        image
    }

    pub(super) fn finish(mut self) {
        assert_eq!(self.ask("QUIT"), "BYE");
        assert!(self.process.wait().unwrap().success());
        assert!(self.output.fill_buf().unwrap().is_empty());
        fs::remove_dir_all(self.work).unwrap();
    }
}
