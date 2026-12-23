//! Hardware-only independent semantic vectors. No CPU implementation.
use hermeneutic_core::{Call, Gpu, Mode, Output, Rule};

fn workspace(output: &Output, mode: Mode) {
    if mode.workspace() == mode.stride() - 16 {
        return;
    }
    for i in 0..output.count() {
        let row = output.record(i).unwrap();
        assert!(
            (mode.workspace()..mode.stride() - 16).all(|j| row.get(j) == Some(0)),
            "workspace {i}"
        );
    }
}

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
    workspace(&out, calls[0].rule().mode());
    for (i, sample) in items.into_iter().enumerate() {
        let r = out.outcome(i).unwrap();
        assert_eq!(r.rule, sample.call.rule());
        let status = r.refusal.map_or(0, |v| v as u32);
        let actual: Vec<_> = std::iter::once(status).chain(r.values()).collect();
        if actual != sample.expected {
            let shared = actual
                .iter()
                .zip(&sample.expected)
                .take_while(|(a, b)| a == b)
                .count();
            panic!(
                "sample {:?} at line {} word {shared}: got {:?} of {}, expected {:?} of {}",
                r.rule,
                sample.line,
                actual.get(shared),
                actual.len(),
                sample.expected.get(shared),
                sample.expected.len()
            )
        }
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
    let half = rows[0].call.rule().mode().limit() as usize / 2;
    let mut calls = Vec::with_capacity(2 * half);
    for i in 0..half {
        let sample = &rows[i % rows.len()];
        let variant = (i / rows.len()).wrapping_mul(197) + sample.line * 997;
        calls.push(perturb(sample, variant));
    }
    for i in (0..half).rev() {
        calls.push(calls[i].clone())
    }
    let output = g.evaluate(&calls, 128).unwrap();
    workspace(&output, calls[0].rule().mode());
    let mut rejected = 0;
    for i in 0..half {
        let a = output.outcome(i).unwrap();
        let b = output.outcome(2 * half - 1 - i).unwrap();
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
        "verified {half} pairs with {rejected} refusals {:?}",
        output.timing
    )
}

// R10 records a single response for every ordering of each opening.
// Reorder the original wire fields without deciding a trade on the host.
fn books(rows: &mut Vec<Case>) {
    let base = rows.len();
    for (sample, n) in [6_usize, 6, 6, 3].into_iter().enumerate() {
        let src = &rows[sample];
        let offset = src.input.len() - n * 9;
        assert_eq!(src.input[offset - 1] as usize, n);
        let reference = src.input.clone();
        let original = reference[offset..].as_chunks::<9>().0.to_vec();
        for mut number in 1..(1..=n).product::<usize>() {
            let mut input = reference[..offset].to_vec();
            let mut orders = original.clone();
            for size in (1..=n).rev() {
                input.extend_from_slice(&orders.remove(number % size));
                number /= size;
            }
            rows.push(Case {
                line: sample + 1,
                call: Call::new(rows[sample].call.rule(), &input).unwrap(),
                input,
                expected: rows[sample].expected.clone(),
            });
        }
    }
    assert_eq!(rows.len() - base + 4, 2166);
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    let selected = args.next().and_then(|x| x.into_string().ok());
    let mut extra = args.peekable();
    let stress = extra.next_if(|s| s == "boundaries").is_some();
    let g = match extra.next() {
        Some(flag) if flag == "--cache-in" => g
            .with_jit_cache(extra.next().expect("cache parent"))
            .unwrap(),
        Some(_) => panic!("unknown option"),
        None => g,
    };
    assert!(extra.next().is_none(), "trailing option");
    let all = catalog();
    let mut checked = 0;
    for (name, source) in all.iter().copied() {
        if selected
            .as_ref()
            .is_some_and(|s| s != "all" && !s.split(',').any(|item| item == name))
        {
            continue;
        }
        verify(&g, name, source, stress);
        checked += 1;
    }
    assert!(checked > 0, "unknown module");
}
fn catalog() -> &'static [(&'static str, &'static str)] {
    &[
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
        (
            "inventory",
            include_str!("../../../eval/native/inventory.txt"),
        ),
        ("factory", include_str!("../../../eval/native/factory.txt")),
        ("payroll", include_str!("../../../eval/native/payroll.txt")),
        ("market", include_str!("../../../eval/native/market.txt")),
        ("finance", include_str!("../../../eval/native/finance.txt")),
        ("budget", include_str!("../../../eval/native/budget.txt")),
        (
            "exchange",
            include_str!("../../../eval/native/exchange.txt"),
        ),
        (
            "relation",
            include_str!("../../../eval/native/relation.txt"),
        ),
        ("milling", include_str!("../../../eval/native/milling.txt")),
        ("customs", include_str!("../../../eval/native/customs.txt")),
        ("journey", include_str!("../../../eval/native/journey.txt")),
        ("entropy", include_str!("../../../eval/native/entropy.txt")),
        ("space", include_str!("../../../eval/native/space.txt")),
        ("pulse", include_str!("../../../eval/native/pulse.txt")),
        ("cast", include_str!("../../../eval/native/cast.txt")),
        ("floor", include_str!("../../../eval/native/floor.txt")),
        ("voice", include_str!("../../../eval/native/voice.txt")),
        (
            "response",
            include_str!("../../../eval/native/response.txt"),
        ),
        ("impact", include_str!("../../../eval/native/impact.txt")),
        (
            "chronicle",
            include_str!("../../../eval/native/chronicle.txt"),
        ),
        (
            "interval",
            include_str!("../../../eval/native/interval.txt"),
        ),
        ("reunion", include_str!("../../../eval/native/reunion.txt")),
        ("insight", include_str!("../../../eval/native/insight.txt")),
        ("menu", include_str!("../../../eval/native/menu.txt")),
        ("utility", include_str!("../../../eval/native/utility.txt")),
        ("verdict", include_str!("../../../eval/native/verdict.txt")),
        (
            "direction",
            include_str!("../../../eval/native/direction.txt"),
        ),
        ("march", include_str!("../../../eval/native/march.txt")),
        ("play", include_str!("../../../eval/native/play.txt")),
    ]
}
fn verify(g: &Gpu, name: &str, source: &str, stress: bool) {
    let mut rows = cases(source);
    if name == "market" && !stress {
        books(&mut rows)
    }
    assert!(!rows.is_empty());
    println!("checking {name} with {} reference cases", rows.len());
    if stress {
        return boundaries(g, &rows);
    }
    let limit = rows[0].call.rule().mode().limit() as usize;
    for part in rows.chunks(limit) {
        compare(g, part, 64, part.len())
    }
    compare(g, &rows, 128, limit / 2 + 1);
    compare(g, &rows, 256, limit);
    if name == "pulse" {
        let dense = &rows[63..65];
        assert!(dense.iter().all(|case| case.expected.len() > 10000));
        println!("exercising {limit} dense casts of eight people");
        compare(g, dense, 128, limit)
    }
    if name == "milling" {
        let trained = &rows[80..82];
        assert!(trained.iter().all(|case| case.call.rule() == Rule::Milling
            && case.expected[0] == 0
            && case.input.len() > 300));
        println!("exercising {limit} combined learning and production journals");
        compare(g, trained, 64, limit)
    }
    if name == "budget" {
        let twelve = &rows[102..104];
        assert!(twelve.iter().all(|case| case.input[37] == 12));
        println!("exercising {limit} households with 4096 baskets each");
        compare(g, twelve, 128, limit)
    }
}
