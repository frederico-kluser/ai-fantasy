//! Cross-process hardware test of the first month with private files.
//! Each reference is the exact output of the legacy experiment in native order.
use hermeneutic_core::{Gpu, Refusal, month::*, scene::Failure};
use std::{
    fs::{self, File},
    io::Write,
    os::unix::fs::PermissionsExt,
    path::Path,
    time::Instant,
};

fn expected(line: &str) -> Vec<u32> {
    let (_, right) = line.split_once("=>").unwrap();
    let mut tokens = right.split_whitespace();
    assert_eq!(tokens.next(), Some("0"));
    tokens
        .map(|word| word.parse::<i64>().unwrap() as u32)
        .collect()
}
fn view(n: usize) -> Vec<u32> {
    expected(
        include_str!("../../../eval/native/month.txt")
            .lines()
            .nth(n)
            .unwrap(),
    )
}
fn talk(n: usize) -> Vec<u32> {
    let cases = include_str!("../../../eval/native/play.txt");
    expected(cases.lines().rev().nth(2 - n).unwrap())
}
fn recipe(index: usize) -> Plan {
    if index >= 32 {
        return Plan {
            late: true,
            spontaneous: Some([(index - 31) as u32, 23]),
            ..Plan::default()
        };
    }
    Plan {
        grid: index & 1 == 0,
        reverse: index & 4 != 0,
        late: index & 8 != 0,
        correction: index & 16 != 0,
        ..Plan::default()
    }
}
fn restore(index: usize) -> bool {
    index >= 32 || index & 2 != 0
}
fn bytes(month: &Month) -> Vec<u8> {
    let mut bytes = Vec::new();
    month.save(&mut bytes).unwrap();
    bytes
}
fn simulate(gpu: &Gpu, trials: &[Trial], block: u32) -> Vec<Month> {
    let before = Instant::now();
    let batch = gpu.months(trials, block).unwrap();
    let elapsed = before.elapsed().as_micros();
    let launches: u32 = batch.timings.iter().map(|t| t.launches).sum();
    let gpu_ns: u64 = batch.timings.iter().map(|t| t.total_gpu_ns).sum();
    let peak = batch.timings.iter().map(|t| t.gpu_ns).max().unwrap();
    println!(
        "block={block} rows={} elapsed_us={elapsed} launches={launches} gpu_ns={gpu_ns} max_gpu_ns={peak}",
        trials.len()
    );
    batch.months.into_iter().collect::<Result<_, _>>().unwrap()
}

fn readers(month: &Month) {
    let original = bytes(month);
    let mut pipe = Vec::new();
    for v in month.observations() {
        pipe.write_all(&v.at.to_le_bytes()).unwrap();
    }
    assert_eq!(pipe.len(), 34 * 4);
    assert_eq!(bytes(month), original);
    for v in month.observations().iter().rev() {
        assert!((&mut [0u8; 2][..]).write_all(&v.at.to_le_bytes()).is_err())
    }
    assert_eq!(bytes(month), original);
}
fn compare(n: usize, m: &Month) {
    assert_eq!(m.plan(), recipe(n));
    assert!(m.words() == view(n), "calendar row {n}");
    assert_eq!(m.plans().len(), 61);
    if m.current().met {
        let actual = m.occurrence().unwrap();
        let interrupted = m.interruption().unwrap();
        assert!(
            actual.words() == talk(usize::from(m.plan().correction)),
            "exchange row {n}"
        );
        assert!(interrupted.words() == talk(2), "interruption row {n}");
        assert_ne!(actual.at, interrupted.at);
    } else {
        assert!(m.occurrence().is_none() && m.interruption().is_none());
    }
    readers(m);
}

fn write(gpu: &Gpu, dir: &Path) {
    let indices = (0..48).filter(|&n| restore(n)).collect::<Vec<_>>();
    for group in indices.chunks(8) {
        let cuts: Vec<_> = group.iter().map(|&n| Trial::deadline(recipe(n))).collect();
        let months = simulate(gpu, &cuts, 64);
        for (&n, m) in group.iter().zip(months) {
            let reference = view(n);
            assert!(m.words() == &reference[..reference[15] as usize]);
            assert_eq!(m.observations().len(), 16);
            assert!(m.occurrence().is_none());
            let file = dir.join(format!("day15-{n}.hcm"));
            m.publish(&file).unwrap();
            assert_eq!(m.publish(&file), Err(Failure::Io));
            assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
            assert_eq!(fs::read(file).unwrap(), bytes(&m))
        }
    }
    let a = Trial::full(Plan::default());
    let b = Trial::full(Plan {
        late: true,
        ..Plan::default()
    });
    for (n, m) in [17, 25].into_iter().zip(simulate(gpu, &[a, b], 128)) {
        compare(n, &m);
        m.publish(dir.join(format!("full-{n}.hcm"))).unwrap();
    }
    println!(
        "published {} cuts and 2 complete HCM1 archives",
        indices.len()
    )
}
fn trial(dir: &Path, n: usize) -> Trial {
    if restore(n) {
        let file = File::open(dir.join(format!("day15-{n}.hcm"))).unwrap();
        Trial::reopen(file).unwrap()
    } else {
        Trial::full(recipe(n))
    }
}
fn verify(gpu: &Gpu, dir: &Path) {
    let mut totals = (0, 0, 0);
    for base in (0..48).step_by(8) {
        let requests: Vec<_> = (base..base + 8).map(|n| trial(dir, n)).collect();
        let block = if base % 16 == 0 { 256 } else { 128 };
        for (i, m) in simulate(gpu, &requests, block).iter().enumerate() {
            compare(base + i, m);
            if base >= 32 {
                totals.0 += u32::from(m.current().asked);
                totals.1 += u32::from(m.current().help > 0);
                totals.2 += u32::from(m.current().met);
            }
        }
    }
    assert_eq!(totals, (13, 8, 11));
    println!(
        "verified 32 directed variants with 3 reader modes and 16 spontaneous months {totals:?}"
    )
}
fn branch(gpu: &Gpu, dir: &Path) {
    let sources = [17, 25].map(|n| fs::read(dir.join(format!("full-{n}.hcm"))).unwrap());
    let trials = sources
        .each_ref()
        .map(|bytes| Trial::reopen(bytes.as_slice()).unwrap());
    let prior = simulate(gpu, &trials, 64);
    let forks: Vec<_> = prior.iter().map(|m| Trial::branch(m, false)).collect();
    for (i, m) in simulate(gpu, &forks, 256).iter().enumerate() {
        compare([1, 9][i], m);
        assert_eq!(m.prefix(), prior[i].prefix());
        assert_eq!(m.current(), prior[i].current());
        assert_eq!(
            m.interruption().unwrap().words(),
            prior[i].interruption().unwrap().words()
        );
        assert_eq!(m.occurrence().unwrap().news, 2);
        assert_eq!(prior[i].occurrence().unwrap().news, 4);
        assert_eq!(bytes(&prior[i]), sources[i]);
    }
    println!("same prefix and interruption, different listeners' histories for both alternatives")
}
fn contracts(gpu: &Gpu) {
    let trial = |rent, wage| {
        Trial::full(Plan {
            rent,
            wage,
            ..Plan::default()
        })
    };
    let batch = gpu
        .months(&[trial(7, 11), trial(0, 9), trial(10, 9), trial(7, 1)], 128)
        .unwrap();
    let mut rows = batch.months.into_iter();
    assert_eq!(rows.next().unwrap().unwrap().current().balances, [4, 14]);
    assert_eq!(
        rows.next().unwrap().err(),
        Some(Failure::Refused(Refusal::Range))
    );
    let third = rows.next().unwrap().unwrap().current();
    assert_eq!(third.debt, 10);
    assert_eq!(third.arrears, 2);
    let last = rows.next().unwrap().unwrap().current();
    assert_eq!(last.arrears, 2);
    assert_eq!(last.debt, 7);
    println!("verified variable terms, missed payments and independent invalid contract")
}
fn main() {
    let args = std::env::args_os().collect::<Vec<_>>();
    assert_eq!(args.len(), 5);
    let dir = Path::new(&args[4]);
    let gpu = Gpu::open(Path::new(&args[1]), Path::new(&args[2]))
        .unwrap()
        .with_jit_cache(dir)
        .unwrap();
    match args[3].to_str().unwrap() {
        "write" => write(&gpu, dir),
        "verify" => {
            verify(&gpu, dir);
            branch(&gpu, dir);
            contracts(&gpu)
        }
        _ => panic!("expected write or verify"),
    }
}
