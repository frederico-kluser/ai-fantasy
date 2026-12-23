//! Real-device replay and branching of the three-character recording.
//! Build with --release. Use write, read, resume, fork, observe, campaign and reunion, in
//! order, with the same private directory. No legacy runtime is needed.
#[path = "support/scene.rs"]
mod story;
use hermeneutic_core::{Gpu, Refusal, scene::*};
use std::{
    fs::{self, File},
    path::Path,
};
use story::{recipe, script};

fn write(gpu: &Gpu, dir: &Path) {
    let actions = script();
    let setup = recipe();
    let runs = [
        Run::start(&setup, &actions).unwrap(),
        Run::start(&setup, &actions[..5]).unwrap(),
        Run::start(&setup, &[]).unwrap(),
        Run::start(&setup, &actions[3..4]).unwrap(),
    ];
    let batch = gpu.record(&runs, 64).unwrap();
    let results = &batch.sessions;
    let full = results[0].as_ref().unwrap();
    let cut = results[1].as_ref().unwrap();
    let opening = results[2].as_ref().unwrap();
    assert!(matches!(
        results[3],
        Err(Failure::Refused(Refusal::Conflict))
    ));
    check_recording(full, cut, opening);
    full.publish(dir.join("full.hcs")).unwrap();
    cut.publish(dir.join("cut.hcs")).unwrap();
    opening.publish(dir.join("opening.hcs")).unwrap();
    println!(
        "verified opening, prefix, full recording and refusal {:?}",
        batch.timing
    )
}
fn check_recording(full: &Session, cut: &Session, opening: &Session) {
    assert_eq!(full.len(), 12);
    assert_eq!(full.opening_draws().len(), 175);
    assert_eq!(full.steps().map(|s| s.draws().len()).sum::<usize>(), 26);
    assert_eq!(full.steps().map(|s| s.events().count()).sum::<usize>(), 24);
    assert_eq!(full.state().tick(), 13);
    assert_eq!(full.step(12).unwrap().marker(), 16481355853476846580);
    assert!(cut.steps().eq(full.steps().take(5)));
    assert!(opening.is_empty());
    assert_eq!(opening.opening_marker(), cut.opening_marker());
}

fn verify(s: &Session, file: &Path) {
    let mut actual = Vec::new();
    s.save(&mut actual).unwrap();
    let stored = fs::read(file).unwrap();
    assert!(stored == actual, "different recording bytes");
    println!(
        "verified {} steps tick={} bytes={}",
        s.len(),
        s.state().tick(),
        actual.len()
    )
}
fn open(g: &Gpu, file: &Path, block: u32) -> Session {
    let s = g.reopen_scene(File::open(file).unwrap(), block).unwrap();
    verify(&s, file);
    s
}

fn read(gpu: &Gpu, dir: &Path) {
    let path = dir.join("full.hcs");
    let full = open(gpu, &path, 128);
    assert_eq!(gpu.fork_scene(&full, 13, 64).err(), Some(Failure::Format));
    let mut changed = fs::read(&path).unwrap();
    let n = changed.len();
    assert_eq!(
        gpu.reopen_scene(&changed[..n - 1], 128).err(),
        Some(Failure::Format)
    );
    changed[54] ^= 128;
    assert_eq!(
        gpu.reopen_scene(&changed[..], 128).err(),
        Some(Failure::Format)
    );
    changed[54] ^= 128;
    changed.push(0);
    assert_eq!(
        gpu.reopen_scene(&changed[..], 128).err(),
        Some(Failure::Format)
    );
    println!("verified damaged, truncated and extended archives")
}

fn resume(gpu: &Gpu, dir: &Path) {
    let cut = open(gpu, &dir.join("cut.hcs"), 256);
    let runs = [
        Run::resume(&cut, &script()[5..]).unwrap(),
        Run::resume(
            &cut,
            &[Input::Control {
                character: 0,
                manual: false,
            }],
        )
        .unwrap(),
        Run::start(&recipe(), &script()).unwrap(),
    ];
    let batch = gpu.record(&runs, 128).unwrap();
    let continued = batch.sessions[0].as_ref().unwrap();
    let fork = batch.sessions[1].as_ref().unwrap();
    let direct = batch.sessions[2].as_ref().unwrap();
    assert!(continued == direct);
    assert!(fork.steps().take(5).eq(cut.steps()));
    assert_ne!(
        fork.step(6).unwrap().marker(),
        direct.step(6).unwrap().marker()
    );
    verify(continued, &dir.join("full.hcs"));
    verify(&cut, &dir.join("cut.hcs"));
    println!(
        "verified mixed execution and branch at step six {:?}",
        batch.timing
    )
}

fn fork(gpu: &Gpu, dir: &Path) {
    let full = open(gpu, &dir.join("full.hcs"), 256);
    let first = gpu.fork_scene(&full, 0, 128).unwrap();
    verify(&first, &dir.join("opening.hcs"));
    let cut = gpu.fork_scene(&full, 5, 64).unwrap();
    verify(&cut, &dir.join("cut.hcs"));
    let next = gpu.replay_step(&full, &cut, 256).unwrap();
    assert!(next.steps().eq(full.steps().take(6)));
    assert_eq!(
        gpu.replay_step(&cut, &next, 64).err(),
        Some(Failure::Diverged { step: 6 })
    );
    verify(&full, &dir.join("full.hcs"));
    println!("verified two prefix replays and single-step playback")
}

fn observe(gpu: &Gpu, dir: &Path) {
    let opening = open(gpu, &dir.join("opening.hcs"), 128);
    let results = gpu
        .perspectives(&opening, &script(), &[7, 0, 1, 2, 7], 256)
        .unwrap();
    assert_eq!(results[0], results[4]);
    let absent = &results[0];
    assert!(
        absent
            .steps
            .iter()
            .all(|s| s.turn.is_none() && s.choice.is_none() && s.perceived.is_none())
    );
    assert_eq!(results[1].steps[0].turn.unwrap()[0], 0);
    assert_eq!(results[2].steps[3].perceived.as_ref().unwrap().fact, 1);
    assert_eq!(results[3].steps[3].perceived.as_ref().unwrap().fact, 1);
    verify(&opening, &dir.join("opening.hcs"));
    println!("verified private perspectives of three participants and one absent observer")
}

fn campaign(gpu: &Gpu, dir: &Path) {
    let source = open(gpu, &dir.join("full.hcs"), 256);
    let after = gpu.adjourn(&source, 24, &[5], 128).unwrap();
    assert_eq!(
        (after.members(), after.next_scene(), after.next_fact()),
        (7, 1, 7)
    );
    let mut venue = Venue::new(Place::Home, Weather::Clear, 42);
    venue.manual = false;
    let setup = Reunion::new(97, venue, 5);
    let next = gpu
        .scene(Run::recast(&after, &setup, &[Input::Wait; 3]).unwrap(), 64)
        .unwrap();
    assert_eq!(next.state().present(), 5);
    assert_eq!(next.state().absent(), 2);
    assert_eq!(next.opening_draws().len(), 14);
    next.publish(dir.join("second.hcs")).unwrap();
    verify(&source, &dir.join("full.hcs"));
    println!("verified campaign with 2 present, 1 absent and 14 opening draws")
}
fn reunion(gpu: &Gpu, dir: &Path) {
    let prior = open(gpu, &dir.join("second.hcs"), 128);
    let after = gpu.adjourn(&prior, 12, &[], 64).unwrap();
    assert_eq!((after.members(), after.next_scene()), (7, 2));
    let venue = Venue::new(Place::PublicSquare, Weather::Clear, 540);
    let setup = Reunion::new(98, venue, 7);
    let stale = Reunion::new(98, venue, 8);
    let calls = [
        Run::recast(&after, &setup, &[]).unwrap(),
        Run::recast(&after, &stale, &[]).unwrap(),
        Run::resume(&prior, &[Input::Wait]).unwrap(),
    ];
    let batch = gpu.record(&calls, 256).unwrap();
    let current = batch.sessions[0].as_ref().unwrap();
    assert_eq!(
        (current.state().present(), current.state().absent()),
        (7, 0)
    );
    assert_eq!(
        batch.sessions[1].as_ref().err(),
        Some(&Failure::Refused(Refusal::Missing))
    );
    assert_eq!(batch.sessions[2].as_ref().unwrap().len(), 4);
    verify(&prior, &dir.join("second.hcs"));
    println!("verified returning participant and two independent continuations")
}

fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    assert_eq!(args.len(), 5);
    let gpu = Gpu::open(&args[1], &args[2]).unwrap();
    let dir = Path::new(&args[4]);
    match args[3].to_str().unwrap() {
        "write" => write(&gpu, dir),
        "read" => read(&gpu, dir),
        "resume" => resume(&gpu, dir),
        "fork" => fork(&gpu, dir),
        "observe" => observe(&gpu, dir),
        "campaign" => campaign(&gpu, dir),
        "reunion" => reunion(&gpu, dir),
        _ => panic!("expected write, read, resume, fork, observe, campaign or reunion"),
    }
}
