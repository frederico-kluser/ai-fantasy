//! Physical LIN-01 checks. Run with the trusted hc-guard path as the only argument.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::{Clock, ClockError, Event},
    journal::{Command, Journal, JournalError},
};
use std::{
    env, fs,
    io::{self, ErrorKind, Write},
    path::Path,
    process,
};

fn origin() -> Clock {
    let trip = Event {
        id: u64::MAX,
        actor: 11,
        phase: 2,
        resource: 0,
        priority: 1,
        start: 10,
        due: 20,
    };
    let bid = Event {
        id: 1,
        start: 0,
        due: 5,
        resource: 1,
        ..trip
    };
    Clock {
        now: 0,
        seed: 0x1020_3040_5060_7080,
        cursor: u32::MAX as u64,
        events: vec![
            trip,
            Event {
                id: 2,
                actor: 12,
                ..bid
            },
            Event {
                id: 3,
                start: 24,
                due: 30,
                ..trip
            },
            bid,
        ],
    }
}

fn continue_trip() -> Command {
    Command {
        until: 22,
        events: vec![Event {
            id: 4,
            start: 16,
            due: 22,
            ..origin().events[0]
        }],
    }
}

fn compare_direct(gpu: &LocalGpu, width: u32, journal: &Journal) {
    let mut all = origin();
    all.events.extend(continue_trip().events);
    let direct = gpu.advance_clock(&all, 22, width).unwrap();
    let decisions: Vec<_> = journal
        .records()
        .iter()
        .flat_map(|cut| cut.tick.resolved.iter().copied())
        .collect();
    assert_eq!(decisions, direct.resolved);
    assert_eq!(journal.latest().clock, direct.clock);
    assert_eq!(journal.latest().active, direct.active);
    assert_eq!(journal.latest().next, direct.next);
    assert_eq!(direct.clock.events, [origin().events[2]]);
}

fn resume(gpu: &LocalGpu, width: u32, dir: &Path) {
    let saved = fs::File::open(dir.join("pause")).unwrap();
    let mut journal = Journal::reopen(gpu, saved, width).unwrap();
    let pause = journal.latest();
    assert_eq!(journal.revision(), 1);
    assert_eq!(journal.records()[0].command.events, origin().events);
    assert_eq!(pause.active, [u64::MAX]);
    assert_eq!(pause.clock.events, [origin().events[0], origin().events[2]]);
    assert_eq!(pause.clock.cursor, u32::MAX as u64 + 2);
    assert!(pause.resolved[0].granted && !pause.resolved[1].granted);
    let preview = pause.next[0];
    journal.advance(gpu, continue_trip(), width).unwrap();
    assert_eq!(journal.latest().resolved[0].draw, preview);
    assert_eq!(journal.records()[1].command, continue_trip());
    compare_direct(gpu, width, &journal);
    assert_eq!(journal.publish(dir.join("end")).unwrap(), 2);
    let end = fs::File::open(dir.join("end")).unwrap();
    assert_eq!(Journal::reopen(gpu, end, width).unwrap(), journal);
}

fn tamper(gpu: &LocalGpu, width: u32, mut bytes: Vec<u8>) {
    // Corrupt the saved Philox preview. Even a matching storage checksum
    // cannot make this different GPU reply a valid receipt.
    let end = bytes.len() - 8;
    bytes[end - 1] ^= 1;
    assert_eq!(
        Journal::reopen(gpu, &bytes[..], width),
        Err(JournalError::Format)
    );
    let mut sum = 0xcbf29ce484222325_u64;
    for &byte in &bytes[..end] {
        sum = (sum ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    bytes[end..].copy_from_slice(&sum.to_le_bytes());
    assert_eq!(
        Journal::reopen(gpu, &bytes[..], width),
        Err(JournalError::Mismatch)
    );
}

// A finite sink backed by a real file. The second write has no capacity.
struct ShortFile {
    file: fs::File,
    left: usize,
}

impl Write for ShortFile {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let n = self.file.write(&data[..self.left.min(data.len())])?;
        self.left -= n;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

fn short_write(journal: &Journal, path: &Path) {
    let file = fs::File::create_new(path).unwrap();
    assert_eq!(
        journal.save(ShortFile { file, left: 17 }),
        Err(JournalError::Io(ErrorKind::WriteZero))
    );
    assert_eq!(path.metadata().unwrap().len(), 17);
    fs::remove_file(path).unwrap();
}

fn interrupt(gpu: &LocalGpu, width: u32, dir: &Path) -> Vec<u8> {
    let path = dir.join("pause");
    let mut journal = Journal::start(gpu, origin(), 15, width).unwrap();
    assert_eq!(journal.publish(&path).unwrap(), 1);
    let first = fs::read(&path).unwrap();
    assert_eq!(first.len(), 450);
    tamper(gpu, width, first.clone());
    let before = journal.clone();
    let backward = Command {
        until: 14,
        events: vec![],
    };
    assert_eq!(
        journal.advance(gpu, backward, width),
        Err(JournalError::Clock(ClockError::Refused(Refusal::Time)))
    );
    assert_eq!(journal, before);
    journal.advance(gpu, continue_trip(), width).unwrap();
    short_write(&journal, &dir.join("incomplete"));
    assert_eq!(
        journal.publish(&path),
        Err(JournalError::Io(ErrorKind::AlreadyExists))
    );
    assert_eq!(fs::read(&path).unwrap(), first);
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    let mut bytes = Vec::new();
    journal.save(&mut bytes).unwrap();
    bytes
}

fn check(gpu: &LocalGpu, worker: &Path, width: u32) -> Vec<u8> {
    use std::os::unix::fs::DirBuilderExt;
    let dir = env::temp_dir().join(format!("hc-journal-{}-{width}", process::id()));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let expected = interrupt(gpu, width, &dir);
    let child = process::Command::new(env::current_exe().unwrap())
        .arg(worker)
        .arg(&dir)
        .arg(width.to_string())
        .status()
        .unwrap();
    assert!(child.success());
    assert_eq!(fs::read(dir.join("end")).unwrap(), expected);
    assert_eq!(expected.len(), 688);
    println!("T1 width={width} reopened=2 active=1 decisions=4 pending=1 direct_equal=1");
    println!("T2 width={width} damaged=Format resealed=Mismatch backward=Time");
    println!(
        "T3 width={width} short_write=WriteZero collision=AlreadyExists recovered=1 bytes={}",
        expected.len()
    );
    fs::remove_file(dir.join("pause")).unwrap();
    fs::remove_file(dir.join("end")).unwrap();
    fs::remove_dir(dir).unwrap();
    expected
}

fn main() {
    let mut args = env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(&worker, root).unwrap();
    if let Some(dir) = args.next() {
        let width = args.next().unwrap().to_str().unwrap().parse().unwrap();
        resume(&gpu, width, Path::new(&dir));
        return;
    }
    let first = check(&gpu, Path::new(&worker), 64);
    assert_eq!(first, check(&gpu, Path::new(&worker), 128));
    assert_eq!(first, check(&gpu, Path::new(&worker), 256));
}
