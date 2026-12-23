//! Test double for the *wire*, using the historical vectors. No rules
//! run in these tests. Physical comparison uses check_rules and check_month.
use super::*;
use crate::{Call, Rule};
use std::{
    fs::{self, DirBuilder, File, Permissions},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    sync::atomic::{AtomicU32, Ordering},
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
const PLAY: &str = include_str!("../../../../../eval/native/play.txt");
const MONTH: &str = include_str!("../../../../../eval/native/month.txt");
const INTERVAL: &str = include_str!("../../../../../eval/native/interval.txt");
const WORKER: &str = r#"#!/bin/sh
set -eu
test "$#" = 2 && test "$1" = simulate || exit 1
cd "${0%/*}"
for request in *.req; do
    test -f "$request" || exit 2
    /usr/bin/cmp -s "$request" - || exit 3
    /usr/bin/cat "${request%.req}.bin"
    /usr/bin/rm -- "$request"
    exit 0
done
exit 4
"#;

pub(super) struct Frame(Call, Vec<u32>);
impl Frame {
    pub fn sample(rule: Rule, index: usize) -> Self {
        let source = match rule {
            Rule::Month => MONTH,
            Rule::Adjourn => INTERVAL,
            _ => PLAY,
        };
        let tag = format!("{} ", rule as u32);
        let (q, r) = source
            .lines()
            .filter_map(|line| line.strip_prefix(&tag))
            .nth(index)
            .unwrap()
            .split_once("=>")
            .unwrap();
        let words = |text: &str| {
            text.split_whitespace()
                .map(|s| s.parse::<i64>().unwrap() as u32)
                .collect::<Vec<_>>()
        };
        Self(Call::new(rule, &words(q)).unwrap(), words(r))
    }
    pub fn replace(mut self, output: &[u32]) -> Self {
        self.1 = output.to_vec();
        self
    }
    fn write(&self, row: &mut [u8], input: &[u8], index: usize) {
        let tail = row.len() - 4 * FENCE;
        row[..4 * FENCE].fill(CANARY);
        row[tail..].fill(CANARY);
        let h = self.0.rule().mode().header() * 4;
        row[4 * FENCE..h].copy_from_slice(input);
        let header = [
            DONE,
            ((index as u32) << 16) | 64,
            self.1[0],
            (self.1.len() - 1) as u32,
        ];
        let words = header.iter().chain(&self.1[1..]);
        for (slot, word) in row[h..].as_chunks_mut::<4>().0.iter_mut().zip(words) {
            *slot = word.to_le_bytes();
        }
    }
}
fn progress(job: Job) -> Progress {
    let mut p = Progress {
        free: 4 << 30,
        created: 63,
        closed: 63,
        submitted: true,
        confirmed: true,
        gpu_ns: 536,
        wall_us: 3,
        ..Progress::default()
    };
    if job.program() {
        p.program.launches = 1;
        p.program.gpu_ns = p.gpu_ns;
        p.program.wall_us = p.wall_us;
    }
    p
}
fn reply(q: &Request, group: &[Frame], mut output: File) {
    let image = Image::open_for(Path::new(ROOT), q.job.image()).unwrap();
    output.write_all(image.digest().as_bytes()).unwrap();
    q.job.send(&mut output).unwrap();
    let mut bytes = vec![0; q.job.size()];
    let rows = bytes.chunks_exact_mut(4 * q.mode.stride());
    let inputs = q.data.chunks_exact(4 * q.mode.inputs());
    for (i, (row, input)) in rows.zip(inputs).enumerate() {
        group[i].write(row, input, i);
    }
    let proof = Receipt {
        context_free: 5 << 30,
        module_free: 5 << 30,
        progress: progress(q.job),
        bytes,
    };
    Receipt::send(Ok(proof), &mut output).unwrap();
}

pub(super) struct Tape {
    dir: PathBuf,
    pub gpu: Gpu,
}
impl Tape {
    pub fn new(groups: &[&[Frame]]) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "hc-wire-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let dir = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join(name);
        DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let path = dir.join("worker");
        fs::write(&path, WORKER).unwrap();
        fs::set_permissions(&path, Permissions::from_mode(0o700)).unwrap();
        let gpu = Gpu::open(path, ROOT).unwrap();
        let tape = Self { dir, gpu };
        for (i, frames) in groups.iter().enumerate() {
            let calls = frames.iter().map(|row| row.0.clone()).collect::<Vec<_>>();
            let packet = Request::calls(calls[0].rule().mode(), &calls, 64).unwrap();
            packet.send(tape.file(i, "req")).unwrap();
            reply(&packet, frames, tape.file(i, "bin"));
        }
        tape
    }
    fn file(&self, i: usize, ext: &str) -> File {
        File::create_new(self.dir.join(format!("{i:03}.{ext}"))).unwrap()
    }
    pub fn finished(&self) -> bool {
        fs::read_dir(&self.dir).unwrap().all(|item| {
            item.unwrap()
                .path()
                .extension()
                .is_none_or(|ext| ext != "req")
        })
    }
}
impl Drop for Tape {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
