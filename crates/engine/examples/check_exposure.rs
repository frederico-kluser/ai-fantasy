//! Full VID-06 comparison. Provide a third path for a byte-for-byte
//! comparison against the original uint32-LE quantile stream.
use hermeneutic_core::{Call, Gpu, Rule};
use std::{
    fs::File,
    io::{Read, Write},
    process::{Command, Stdio},
};

const REFERENCE: &str = "c6db83b2f828d3e243a9b9227260796e1381228cbe4c323c88c8b84aadce80e4";
const END: u32 = 1 << 24;
const WIDTH: u32 = 220;
fn pages(g: &Gpu, start: u32, end: u32, gpu_ns: &mut u64) -> Vec<u8> {
    let input: Vec<_> = (start..end)
        .step_by(WIDTH as usize)
        .map(|k| Call::new(Rule::Thresholds, &[k, WIDTH.min(end - k)]).unwrap())
        .collect();
    let out = g.evaluate(&input, 128).unwrap();
    *gpu_ns += out.timing.gpu_ns;
    let mut data = Vec::with_capacity((end - start) as usize * 4);
    for i in 0..out.count() {
        let row = out.outcome(i).unwrap();
        assert_eq!(row.refusal, None);
        for value in row.values() {
            data.extend(value.to_le_bytes())
        }
    }
    assert_eq!(data.len(), (end - start) as usize * 4);
    println!("verified GPU pages {start}..{end}, {:?}", out.timing);
    data
}
fn compare(source: &mut File, start: u32, data: &[u8]) {
    let mut expected = vec![0; data.len()];
    source.read_exact(&mut expected).unwrap();
    if let Some(i) = expected.iter().zip(data).position(|(a, b)| a != b) {
        panic!("mismatch at quantile {}", start + i as u32 / 4)
    }
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    let mut source = args.next().map(|p| File::open(p).unwrap());
    let mut digest = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (mut start, mut size, mut gpu_ns) = (0, 1024, 0);
    while start < END {
        let end = END.min(start + size * WIDTH);
        let data = pages(&g, start, end, &mut gpu_ns);
        if let Some(file) = &mut source {
            compare(file, start, &data)
        }
        digest.stdin.as_mut().unwrap().write_all(&data).unwrap();
        start = end;
        size = 8192.min(4 * size);
    }
    if let Some(mut file) = source {
        assert_eq!(file.read(&mut [0]).unwrap(), 0)
    }
    let result = digest.wait_with_output().unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    assert_eq!(output.split_whitespace().next(), Some(REFERENCE));
    println!("matched {END} thresholds, {gpu_ns} device ns, sha256 {REFERENCE}");
}
