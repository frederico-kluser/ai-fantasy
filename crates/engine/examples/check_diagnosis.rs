//! VIV-07. One paid transaction is altered only in the investigator's copy.
use hermeneutic_core::{LocalGpu, households::*};

#[path = "check_diagnosis/indicators.rs"]
mod indicators;
#[path = "check_households/map.rs"]
pub mod map;

const TERMS: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: true,
};
const SEEDS: [u64; 3] = [7001, 7003, 7013];
const PROFILE: u64 = 0x5649_5630_3700_0001;
const INDEX: usize = 15;

fn damage(copy: &mut [Day]) -> Issue {
    let day = &mut copy[INDEX];
    let row = day
        .receipts
        .iter_mut()
        .find(|r| r.delivered && r.payment > 0)
        .unwrap();
    let ticket = row.quote.ticket.unwrap();
    assert_ne!(ticket.seller, ticket.buyer);
    let expected = row.payment;
    assert_eq!(row.quote.cash.checked_sub(row.cash), Some(expected));
    row.payment += 1;
    let issue = Issue::Payment {
        buyer: row.book.actor,
        seller: row.quote.merchant.unwrap(),
        cash_before: row.quote.cash,
        cash_after: row.cash,
        expected,
        observed: row.payment,
    };
    assert!(day.audit().is_err());
    issue
}

fn investigate(trace: &Investigation, gpu: &LocalGpu, width: u32) -> Issue {
    let witness = trace.witness(PROFILE).unwrap();
    trace.confirm(PROFILE, &witness).unwrap();
    let mut copy = trace.days().to_vec();
    assert_eq!(trace.first(&copy), None);
    let issue = damage(&mut copy);
    let found = trace.first(&copy).unwrap();
    assert_eq!(found.issue, issue);
    assert_eq!(found.index, INDEX);
    assert_eq!(found.start, Some(15 * 86400));
    copy[found.index] = trace.recover(gpu, found.index, width).unwrap();
    assert_eq!(trace.first(&copy), None);
    assert!(trace.witness(PROFILE).unwrap() == witness);
    assert!(trace.confirm(PROFILE, &witness[1..]).is_err());
    assert!(trace.confirm(PROFILE + 1, &witness).is_err());
    assert!(trace.recover(gpu, copy.len(), width).is_err());
    copy[INDEX].receipts[0].hunger.points = 10001;
    assert!(copy[INDEX].audit().is_err());
    assert_eq!(trace.first(&copy).unwrap().issue, Issue::Record);
    copy[INDEX] = trace.days()[INDEX].clone();
    let wear = copy[INDEX]
        .receipts
        .iter_mut()
        .find_map(|r| r.book.wear.as_mut())
        .unwrap();
    wear.points = 10_000;
    wear.remainder = 1;
    assert!(copy[INDEX].audit().is_err());
    assert_eq!(trace.first(&copy).unwrap().issue, Issue::Record);
    issue
}

fn run(gpu: &LocalGpu, width: u32, seed: u64) -> Investigation {
    let mut trace = Investigation::new(map::seeded(gpu, width, seed));
    let mut stock = 100;
    for n in 1..=30 {
        trace.advance(gpu, TERMS, Response::Arrived, width).unwrap();
        let day = trace.days().last().unwrap();
        assert_eq!(day.start, (n - 1) * 86400);
        stock = indicators::reconcile(day, stock);
    }
    assert_eq!(trace.closed().schedule().clock().now, 30 * 86400);
    assert!(trace.advance(gpu, TERMS, Response::Arrived, width).is_err());
    assert_eq!(trace.days().len(), 30);
    trace
}

fn compare(trace: &Investigation, control: &Investigation) {
    assert!(trace.days() == control.days());
    assert!(trace.closed() == control.closed());
    trace
        .confirm(PROFILE, &control.witness(PROFILE).unwrap())
        .unwrap();
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let export = args.next().is_some_and(|flag| {
        assert_eq!(flag, "--indicators");
        true
    });
    assert!(args.next().is_none());
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    let mut control = Vec::new();
    let mut report = indicators::Report::default();
    for width in [64, 128, 256] {
        for (i, seed) in SEEDS.into_iter().enumerate() {
            let trace = run(gpu, width, seed);
            let issue = investigate(&trace, gpu, width);
            report.read(width, seed, trace.days(), issue);
            if width == 64 {
                control.push(trace);
            } else {
                compare(&trace, &control[i]);
            }
            println!(
                "diagnosis width={width} seed={seed} days=30 accounts=equal first=16 payment=+1 recovered=equal"
            );
        }
    }
    assert!(
        control[0]
            .confirm(PROFILE, &control[1].witness(PROFILE).unwrap())
            .is_err()
    );
    if export {
        report.print();
    }
}
