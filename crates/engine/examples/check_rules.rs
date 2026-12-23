//! Hardware-only independent semantic vectors. No CPU implementation.
use hermeneutic_core::{Call, Gpu, Rule};

struct Case {
    line: usize,
    input: Vec<u32>,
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
                input: args[1..].to_vec(),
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

fn perturb(sample: &Case, n: usize) -> Call {
    let mut data = sample.input.clone();
    let position = (n / 7) % data.len().max(1);
    if !data.is_empty() {
        match n % 7 {
            0 => data.truncate(position),
            1 => data[position] = 0,
            2 => data[position] = u32::MAX,
            3 => data[position] = i32::MAX as u32,
            4 => data[position] = i32::MIN as u32,
            5 => data[position] = data[position].wrapping_sub(1),
            _ => data[position] = data[position].wrapping_add(1),
        }
    }
    Call::new(sample.call.rule(), &data).unwrap()
}
fn boundaries(g: &Gpu, rows: &[Case]) {
    let mut calls = Vec::with_capacity(8192);
    for i in 0..4096 {
        let sample = &rows[i % rows.len()];
        let variant = (i / rows.len()).wrapping_mul(197) + sample.line * 997;
        calls.push(perturb(sample, variant));
    }
    for i in (0..4096).rev() {
        calls.push(calls[i].clone())
    }
    let output = g.evaluate(&calls, 128).unwrap();
    let mut rejected = 0;
    for i in 0..4096 {
        let a = output.outcome(i).unwrap();
        let b = output.outcome(8191 - i).unwrap();
        assert_eq!(a.refusal, b.refusal);
        if a.refusal.is_some() {
            assert_eq!(a.values().len(), 0);
            rejected += 1
        }
        assert_eq!(
            a.values().collect::<Vec<_>>(),
            b.values().collect::<Vec<_>>()
        )
    }
    assert!(rejected > 0);
    println!(
        "verified 4096 pairs with {rejected} refusals {:?}",
        output.timing
    )
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    let selected = args.next().and_then(|x| x.into_string().ok());
    let stress = args.next().is_some_and(|s| s == "boundaries");
    let all = [
        ("history", include_str!("../../../eval/native/history.txt")),
        ("archive", include_str!("../../../eval/native/archive.txt")),
        (
            "settlement",
            include_str!("../../../eval/native/settlement.txt"),
        ),
        ("credit", include_str!("../../../eval/native/credit.txt")),
        ("home", include_str!("../../../eval/native/home.txt")),
        ("daily", include_str!("../../../eval/native/daily.txt")),
        ("vital", include_str!("../../../eval/native/vital.txt")),
        ("cohort", include_str!("../../../eval/native/cohort.txt")),
        ("family", include_str!("../../../eval/native/family.txt")),
        ("mind", include_str!("../../../eval/native/mind.txt")),
        (
            "disposition",
            include_str!("../../../eval/native/disposition.txt"),
        ),
        (
            "appraisal",
            include_str!("../../../eval/native/appraisal.txt"),
        ),
        ("reason", include_str!("../../../eval/native/reason.txt")),
        ("goal", include_str!("../../../eval/native/goal.txt")),
        ("risk", include_str!("../../../eval/native/risk.txt")),
        ("moral", include_str!("../../../eval/native/moral.txt")),
        ("plan", include_str!("../../../eval/native/plan.txt")),
        ("skill", include_str!("../../../eval/native/skill.txt")),
    ];
    let mut checked = 0;
    for (name, source) in all {
        if selected.as_ref().is_some_and(|s| s != "all" && s != name) {
            continue;
        }
        let rows = cases(source);
        assert!(!rows.is_empty());
        println!("checking {name} with {} reference cases", rows.len());
        if stress {
            boundaries(&g, &rows);
            checked += 1;
            continue;
        }
        compare(&g, &rows, 64, rows.len());
        compare(&g, &rows, 128, 4097);
        compare(&g, &rows, 256, 8192);
        checked += 1
    }
    assert!(checked > 0, "unknown module")
}
