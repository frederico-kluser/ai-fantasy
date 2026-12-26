//! Explicit hardware comparison of cold and warm village workloads.
//! Run in a new private directory. Checkpoints remain there for inspection.
use hermeneutic_core::{Gpu, Output, village::Village};
use std::{
    fs::{self, File},
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    time::Instant,
};

#[path = "support/projection.rs"]
mod projection;
use projection::{REFERENCE, cases, hash};

fn same(v: Village<'_>, i: usize) {
    let column = if v.days() == 365 { 5 } else { 4 };
    let digest = REFERENCE
        .lines()
        .nth(i)
        .unwrap()
        .split_whitespace()
        .nth(column)
        .unwrap();
    assert_eq!(hash(v), digest, "historical case {i}")
}

fn compute(g: &Gpu, width: usize) {
    assert!(matches!(width, 1 | 4 | 16 | 64));
    let all = cases(365);
    let plans = all
        .iter()
        .rev()
        .copied()
        .cycle()
        .take(width)
        .collect::<Vec<_>>();
    for round in 0..6 {
        let start = Instant::now();
        let out = g.villages(&plans, 128).unwrap();
        let us = start.elapsed().as_micros();
        let sample = out.village(0).unwrap();
        assert_eq!(out.count(), width);
        for i in 0..width {
            same(out.village(i).unwrap(), 15 - i % 16)
        }
        println!(
            "compute round={round} width={width} us={us} gpu_ns={} launch_wall_us={} bytes={} operations={} next={}",
            out.timing.total_gpu_ns,
            out.timing.total_wall_us,
            out.timing.buffer_bytes,
            sample.totals()[5],
            sample.next()
        )
    }
}
fn publish(out: &Output, path: &Path) -> (u64, u64) {
    out.village(0).unwrap().publish(path).unwrap();
    let meta = fs::metadata(path).unwrap();
    assert_eq!(meta.mode() & 0o777, 0o600);
    (meta.len(), meta.blocks() * 512)
}
fn read(g: &Gpu, paths: &[PathBuf; 2], block: u32) -> Output {
    let mut readers = paths.each_ref().map(|path| File::open(path).unwrap());
    g.reopen_villages(&mut readers, block).unwrap()
}
fn bytes(v: Village<'_>) -> Vec<u8> {
    let mut b = Vec::new();
    v.save(&mut b).unwrap();
    b
}
fn verify(outputs: [&Output; 5]) {
    let [june, end, first, second, branch] = outputs;
    let prior = june.village(0).unwrap();
    let whole = end.village(0).unwrap();
    same(prior, 15);
    same(whole, 15);
    assert_eq!(whole.days() - prior.days(), 184);
    for reader in [first, second] {
        assert!(bytes(reader.village(0).unwrap()) == bytes(prior));
        assert!(bytes(reader.village(1).unwrap()) == bytes(whole))
    }
    assert!(bytes(whole) == bytes(branch.village(0).unwrap()));
}
fn full(g: &Gpu, root: &Path, round: usize) {
    let dir = root.join(format!("year-{round}"));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let paths = [dir.join("day-181.hcv"), dir.join("day-365.hcv")];
    let start = Instant::now();
    let june = g.villages(&[cases(181)[15]], 128).unwrap();
    let end = g.advance(&[(june.village(0).unwrap(), 365)], 128).unwrap();
    let generation = start.elapsed().as_micros();
    let (a, x) = publish(&june, &paths[0]);
    let (b, y) = publish(&end, &paths[1]);
    let written = start.elapsed().as_micros();
    let first = read(g, &paths, 64);
    let second = read(g, &paths, 256);
    let recovered = start.elapsed().as_micros();
    let branch = g
        .advance(&[(second.village(0).unwrap(), 365)], 128)
        .unwrap();
    let us = start.elapsed().as_micros();
    let outputs = [&june, &end, &first, &second, &branch];
    let gpu_ns = outputs
        .iter()
        .map(|out| out.timing.total_gpu_ns)
        .sum::<u64>();
    verify(outputs);
    println!(
        "full round={round} us={us} gen_us={generation} write_us={} read_us={} replay_us={} gpu_ns={gpu_ns} written={} allocated={}",
        written - generation,
        recovered - written,
        us - recovered,
        a + b,
        x + y
    )
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().unwrap();
    let images = args.next().unwrap();
    let dir = PathBuf::from(args.next().unwrap());
    let mode = args.next().unwrap();
    assert!(args.next().is_none());
    let g = Gpu::open(worker, images)
        .unwrap()
        .with_jit_cache(&dir)
        .unwrap();
    if mode == "full" {
        for r in 0..6 {
            full(&g, &dir, r)
        }
    } else {
        compute(&g, mode.to_str().unwrap().parse().unwrap())
    }
}
