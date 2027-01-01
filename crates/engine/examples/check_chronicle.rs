//! LIN-02. Run with the absolute path of the supervised worker.
//! Private comparisons use an anonymous pipe between two copies of this executable.
use hermeneutic_core::{
    LocalGpu,
    chronicle::{Chronicle, ChronicleError},
    scene::Act,
};
use std::{
    env,
    ffi::OsStr,
    io::{self, Write},
    process::{Command, Stdio},
};

fn saved(village: &Chronicle) -> Vec<u8> {
    let mut bytes = Vec::new();
    village.save(&mut bytes).unwrap();
    bytes
}

// Ephemeral comparison between identical binaries. Only HCF1 is a file format.
fn transcript(village: &Chronicle) -> Vec<u8> {
    let mut bytes = saved(village);
    writeln!(bytes, "{:?}", village.occupation()).unwrap();
    for day in 1..=village.day() {
        let cut = village.on(day).unwrap();
        writeln!(bytes, "{:?} {:?}", cut.residents(), cut.accounts()).unwrap();
        writeln!(bytes, "{:?} {:?}", cut.sale(), cut.credit()).unwrap();
        if let Some(turn) = cut.encounter() {
            writeln!(bytes, "{} {:?}", turn.at(), turn.outcome()).unwrap();
            for slot in 0..2 {
                let id = turn.person(slot).unwrap();
                writeln!(bytes, "{id} {:?} {:?}", turn.witness(id), turn.resume(id)).unwrap();
            }
        }
    }
    bytes
}

fn child(gpu: &LocalGpu, width: u32) {
    let mut cut = Chronicle::reopen(gpu, io::stdin().lock(), width).unwrap();
    assert_eq!(cut.day(), 15);
    cut.advance(gpu, 30, width).unwrap();
    io::stdout().lock().write_all(&transcript(&cut)).unwrap();
}

fn transfer(worker: &OsStr, width: u32, bytes: &[u8]) -> Vec<u8> {
    let mut process = Command::new(env::current_exe().unwrap())
        .arg(worker)
        .arg(width.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    process.stdin.take().unwrap().write_all(bytes).unwrap();
    let result = process.wait_with_output().unwrap();
    assert!(result.status.success());
    result.stdout
}

fn past(cut: &Chronicle, width: u32) {
    let clock = &cut.journal().latest().clock;
    assert_eq!((cut.day(), clock.cursor), (15, 5));
    assert_eq!(
        clock.events.iter().map(|e| e.id).collect::<Vec<_>>(),
        [20, 23, 31]
    );
    let copy = cut.witness(5, 77, 18).unwrap().perception.unwrap();
    assert_eq!((copy.source, copy.recipient), (Some(17), 18));
    assert_eq!(cut.witness(5, 42, 18), None);
    assert_eq!(cut.witness(5, 77, 7), None);
    assert_eq!(cut.witness(23, 77, 17), None);
    assert!(cut.on(16).is_none());
    assert_eq!(cut.fork(16), Err(ChronicleError::Day));
    let review = cut.current().credit().unwrap();
    assert_eq!((review.trust, review.answer), (-3000, Act::Refuse));
    assert_eq!(cut.current().sale().unwrap().debt(), 100);
    println!(
        "past width={width} day=15 source=17 listener=18 place=77 trust=-3000 answer=Refuse future=hidden"
    );
}

fn full(month: &Chronicle, width: u32) {
    let (shop, buyer) = month.current().accounts();
    let clock = &month.journal().latest().clock;
    assert_eq!(
        (month.population(), month.day(), clock.cursor),
        (100, 30, 7)
    );
    assert_eq!(clock.events.len(), 1);
    assert_eq!(clock.events[0].id, 31);
    assert_eq!((shop.cash, buyer.cash), (13700, 86310));
    assert_eq!(month.current().sale().unwrap().debt(), 0);
    assert!(month.witness(23, 77, 17).is_some());
    println!(
        "month width={width} people=100 days=30 cursor=7 pending=31 cash=13700 buyer=86310 debt=0"
    );
}

fn compare(gpu: &LocalGpu, worker: &OsStr, width: u32) {
    let month = Chronicle::run(gpu, 91, 30, width).unwrap();
    let original = transcript(&month);
    full(&month, width);
    let mut branch = month.fork(15).unwrap();
    let mut bytes = saved(&branch);
    past(&branch, width);
    assert_eq!(bytes, saved(&branch));
    branch.advance(gpu, 30, width).unwrap();
    assert_eq!(branch, month);
    assert!(transfer(worker, width, &bytes) == original);
    bytes[8] ^= 1;
    assert_eq!(
        Chronicle::reopen(gpu, &bytes[..], width),
        Err(ChronicleError::Format)
    );
    println!("reopen width={width} child=true replay=equal corrupt=Format");
    assert!(transcript(&month) == original);
    println!("branch width={width} history=equal origin=unchanged");
}

fn main() {
    let mut args = env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    if let Some(width) = args.next() {
        return child(&gpu, width.to_str().unwrap().parse().unwrap());
    }
    for width in [64, 128, 256] {
        compare(&gpu, &worker, width);
    }
}
