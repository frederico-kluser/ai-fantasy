//! Cold versus scoped NVIDIA JIT cache. A fresh worker is supervised for
//! each batch. Device records, not timing fields, must agree exactly.
#[path = "support/scene.rs"]
mod story;
use hermeneutic_core::{Gpu, scene::*};
use std::{path::Path, time::Instant};

fn run(gpu: &Gpu, stage: &str) -> Vec<Session> {
    let setup = story::recipe();
    let mut automatic = setup.clone();
    automatic.venue.manual = false;
    let calls = [
        Run::start(&setup, &story::script()).unwrap(),
        Run::start(&automatic, &[Input::Wait; 30]).unwrap(),
    ];
    eprintln!("phase={stage}");
    let before = Instant::now();
    let rows = gpu.record(&calls, 64).unwrap();
    let us = before.elapsed().as_micros();
    let sessions = rows
        .sessions
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(sessions[0].len(), 12);
    assert_eq!(sessions[1].len(), 30);
    let timing = rows.timing;
    println!("phase={stage} elapsed_us={us} {timing:?}");
    sessions
}

fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    assert_eq!(args.len(), 4);
    let gpu = Gpu::open(Path::new(&args[1]), Path::new(&args[2])).unwrap();
    let cold = run(&gpu, "uncached");
    let client = gpu.with_jit_cache(Path::new(&args[3])).unwrap();
    assert!(run(&client, "first") == cold);
    for index in 1..=5 {
        let warm = run(&client, &format!("warm-{index}"));
        assert!(warm == cold);
    }
    println!("verified 42 inputs, both immutable journals and all final state words");
}
