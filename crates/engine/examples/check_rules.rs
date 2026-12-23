//! Hardware-only independent semantic vectors. No CPU implementation.
use hermeneutic_core::{Call, Gpu, Rule};

struct Case {
    line: usize,
    call: Call,
    expected: Vec<u32>,
}
fn words(text: &str) -> Vec<u32> {
    text.split_whitespace()
        .map(|v| v.parse::<i64>().unwrap() as u32)
        .collect()
}
fn cases(data: &str) -> Vec<Case> {
    data.lines()
        .enumerate()
        .filter_map(|(line, raw)| {
            let line = line + 1;
            let raw = raw.split('#').next()?.trim();
            if raw.is_empty() {
                return None;
            }
            let (left, right) = raw.split_once("=>").unwrap();
            let args = words(left);
            let op = Rule::decode(args[0]).unwrap();
            let call = Call::new(op, &args[1..]).unwrap();
            Some(Case {
                line,
                call,
                expected: words(right),
            })
        })
        .collect()
}

fn compare(g: &Gpu, rows: &[Case], block: u32, n: usize) {
    let items: Vec<_> = (0..n).map(|j| &rows[(n - 1 - j) % rows.len()]).collect();
    let calls: Vec<_> = items.iter().map(|case| case.call.clone()).collect();
    let out = g.evaluate(&calls, block).unwrap();
    assert_eq!(out.count(), n);
    for (i, sample) in items.into_iter().enumerate() {
        let r = out.outcome(i).unwrap();
        assert_eq!(r.rule, sample.call.rule());
        let status = r.refusal.map_or(0, |v| v as u32);
        let actual: Vec<_> = std::iter::once(status).chain(r.values()).collect();
        assert_eq!(
            actual, sample.expected,
            "sample {:?} at line {}",
            r.rule, sample.line
        )
    }
    println!("verified {n} commands block={block} {:?}", out.timing)
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    let selected = args.next().and_then(|x| x.into_string().ok());
    let all = [
        ("history", include_str!("../../../eval/native/history.txt")),
        ("archive", include_str!("../../../eval/native/archive.txt")),
        (
            "settlement",
            include_str!("../../../eval/native/settlement.txt"),
        ),
        ("credit", include_str!("../../../eval/native/credit.txt")),
    ];
    let mut checked = 0;
    for (name, source) in all {
        if selected.as_ref().is_some_and(|s| s != name) {
            continue;
        }
        let rows = cases(source);
        assert!(!rows.is_empty());
        println!("checking {name} with {} reference cases", rows.len());
        compare(&g, &rows, 64, rows.len());
        compare(&g, &rows, 128, 4097);
        compare(&g, &rows, 256, 8192);
        checked += 1
    }
    assert!(checked > 0, "unknown module")
}
