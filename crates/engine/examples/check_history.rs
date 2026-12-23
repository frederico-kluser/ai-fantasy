//! Exhaustive RET-00 windows and the full TEM-01 round-trip horizon.
use hermeneutic_core::{Call, Gpu, Rule};
const HOLDERS: [u32; 4] = [4, 1, 2, 3];
const TABLE: [u32; 19] = [
    1, 0, 0, 1, 1, 1, 12, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
];

fn owners(mut i: usize) -> [u32; 6] {
    std::array::from_fn(|_| {
        let value = HOLDERS[i % 4];
        i /= 4;
        value
    })
}
fn join(g: &Gpu) {
    let cases: Vec<_> = (0..4096)
        .map(|i| Call::new(Rule::Join, &owners(i)).unwrap())
        .collect();
    let output = g.evaluate(&cases, 256).unwrap();
    let mut accepted = 0;
    for i in 0..output.count() {
        let [a, b, c, d, e, f] = owners(i);
        let result = output.outcome(i).unwrap();
        assert_eq!(result.refusal, None);
        let check = if b == c && d == e {
            accepted += 1;
            vec![1, a, f]
        } else {
            vec![0]
        };
        assert_eq!(result.values().collect::<Vec<_>>(), check)
    }
    assert_eq!(accepted, 256);
    println!("All 4096 chains, both association orders, 256 accepted, 3840 refused");
}

fn date_request(query: &[u32]) -> Call {
    Call::new(Rule::Calendar, &[&TABLE[..], query].concat()).unwrap()
}

fn days(g: &Gpu, lo: usize, hi: usize) {
    let lookups: Vec<_> = (lo..hi)
        .map(|i| date_request(&[0, i as u32 * 86400]))
        .collect();
    let result = g.evaluate(&lookups, 256).unwrap();
    let mut dates = Vec::new();
    for i in 0..result.count() {
        let row = result.outcome(i).unwrap();
        let fields: Vec<_> = row.values().collect();
        assert_eq!(fields.len(), 5);
        dates.push(date_request(&[
            1, fields[0], fields[1], fields[2], fields[4],
        ]))
    }
    let output = g.evaluate(&dates, 128).unwrap();
    for i in 0..output.count() {
        let row = output.outcome(i).unwrap();
        assert_eq!(
            row.values().collect::<Vec<_>>(),
            [(lo + i) as u32 * 86400, 0]
        )
    }
    println!("All days {lo}..{hi} round-tripped")
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let g = Gpu::open(args.next().unwrap(), args.next().unwrap()).unwrap();
    join(&g);
    days(&g, 0, 8192);
    days(&g, 8192, 16384);
    days(&g, 16384, 18250)
}
