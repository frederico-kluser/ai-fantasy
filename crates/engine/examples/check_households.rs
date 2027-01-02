//! VIV-04. No order, participant, price or shipment is seeded by this consumer.
use hermeneutic_core::{
    LocalGpu, Refusal, households::*, society::Program, world_map::authored::Home,
};

#[path = "check_households/guards.rs"]
mod guards;
#[path = "check_households/map.rs"]
mod map;

const TERMS: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: false,
};

#[path = "check_households/periods.rs"]
mod periods;
use periods::Period;

fn refusal(code: Decision) -> bool {
    matches!(
        code,
        Decision::Refused | Decision::Empty | Decision::Overdue
    )
}

fn period(day: &Day, home: u32) -> Period {
    let residents = &day.receipts;
    let people = residents
        .iter()
        .filter(|r| r.quote.resident.home == Home::Existing(home));
    let bids = people
        .clone()
        .filter(|r| r.quote.merchant.is_some())
        .map(|r| r.quote.bid);
    let debts = people.clone().filter_map(|r| r.book.debt);
    let late = debts.clone().filter(|d| d.day < day.start);
    let workers = day.work.iter().filter_map(|report| report.production);
    let wages = workers.filter(|w| people.clone().any(|r| r.book.actor == w.worker.id));
    let refused = people.clone().filter(|r| refusal(r.quote.decision));
    Period {
        home,
        start: day.start,
        people: people.clone().count() as u32,
        bids: bids.clone().count() as u32,
        low: bids.clone().min(),
        high: bids.max(),
        refused: refused.count() as u32,
        meals: people.clone().map(|r| r.meals.count_ones()).sum(),
        stock: people.clone().map(|r| r.book.food).sum(),
        delinquent: late.map(|d| d.amount).sum(),
        foodless: people.clone().filter(|r| r.meals == 0).count() as u32,
        deficit: people.clone().filter(|r| r.hunger.points >= 1000).count() as u32,
        produced: people.clone().map(|r| r.quote.produced).sum(),
        wages: wages.map(|w| w.paid).sum(),
        coin: people.clone().map(|r| u64::from(r.cash)).sum(),
        debt: debts.map(|d| d.amount).sum(),
        paid: people.clone().map(|r| r.quote.installment).sum(),
        lost: people.clone().map(|r| r.lost).sum(),
        purchases: people
            .filter(|r| r.delivered && r.quote.decision == Decision::Reserved)
            .count() as u32,
    }
}

fn check_work(day: &Day) {
    assert_eq!(day.work.len(), 3);
    for report in &day.work {
        let production = report.production.unwrap();
        assert_eq!(
            (production.produced, production.paid, production.consumed),
            (16, 960, 16)
        );
        assert!(report.grant.unwrap().granted);
        let meetings = report
            .decisions
            .iter()
            .filter(|d| d.trip.as_ref().is_some_and(|t| t.meeting.is_some()))
            .count();
        if day.start == 0 {
            assert_eq!((report.applicants, meetings), (12, 12));
        } else {
            assert_eq!((report.applicants, meetings), (1, 0));
        }
    }
    assert_eq!(
        day.receipts.iter().filter(|r| r.quote.produced > 0).count(),
        2
    );
    assert!(
        day.receipts
            .iter()
            .any(|r| r.quote.worked > 0 && r.book.wear.is_some())
    );
}

fn check_trades(day: &Day) {
    day.audit().unwrap();
    let mut sales = day.receipts.iter().filter(|r| r.delivered && r.payment > 0);
    let first = sales.next().unwrap();
    assert!(sales.any(|r| r.quote.resident.home != first.quote.resident.home));
    assert!(
        day.receipts
            .iter()
            .any(|r| r.meals.count_ones() < 5 && r.hunger.points >= 1000)
    );
    assert!(day.lots > 0 && day.reserved > 0);
    let mut changed = day.clone();
    changed.reserved += 1;
    assert!(changed.audit().is_err());
    changed.reserved -= 1;
    changed.lots += 1;
    assert!(changed.audit().is_err());
    changed.lots -= 1;
    changed.receipts[0].book.rights += 1;
    assert!(changed.audit().is_err());
}

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Trial<'_> {
    fn pending(&self, market: &Market, terms: Terms) -> Pending {
        market.reserve(self.gpu, terms, self.width).unwrap()
    }

    fn complete(&self, cut: Pending, response: Response) -> (Market, Day) {
        cut.close(self.gpu, response, self.width).unwrap()
    }

    fn branch(&self, cut: &Pending, baseline: &Day) {
        let ticket = cut
            .quotes()
            .iter()
            .filter_map(|q| q.ticket)
            .find(|t| t.price > 0 && t.price == t.reserved)
            .unwrap();
        let blocked = Response::Blocked(ticket);
        let (future, day) = self.complete(cut.clone(), blocked);
        assert!(self.complete(cut.clone(), blocked) == (future.clone(), day.clone()));
        let buyer = |d: &Day| {
            *d.receipts
                .iter()
                .find(|r| r.book.actor == ticket.buyer)
                .unwrap()
        };
        let held = buyer(&day);
        assert!(held.book.custody.is_some() && !held.delivered);
        assert_eq!(held.payment, buyer(baseline).payment);
        let disputed = self.complete(cut.clone(), Response::Disputed(ticket)).1;
        let released = buyer(&disputed);
        assert!(!released.delivered && released.book.custody.is_none());
        assert_eq!(released.payment, 0);
        let retry = self.pending(&future, TERMS);
        assert!(matches!(
            retry.clone().close(self.gpu, blocked, self.width),
            Err(Error::Reference)
        ));
        let (_, resumed) = self.complete(retry, Response::Arrived);
        let collected = buyer(&resumed);
        assert_eq!(collected.quote.decision, Decision::Retry);
        assert!(collected.delivered && collected.book.custody.is_none());
        assert_eq!(collected.payment, 0);
    }

    fn month(&self, initial: &Market, terms: Terms) -> Vec<Day> {
        let mut market = initial.clone();
        let mut days = Vec::new();
        for n in 1..=30 {
            let cut = self.pending(&market, terms);
            let (next, day) = self.complete(cut.clone(), Response::Arrived);
            check_work(&day);
            check_trades(&day);
            assert_eq!(day.start, (n - 1) * 86400);
            if n == 15 && !terms.learned {
                self.branch(&cut, &day);
            }
            days.push(day);
            market = next;
        }
        let station = market.schedule().station();
        assert_eq!((station.inputs, station.cash), (2656, 913600));
        assert_eq!(market.schedule().clock().now, 30 * 86400);
        days
    }
}

fn periods(days: &[Day]) -> Vec<Period> {
    days.iter()
        .flat_map(|day| (1..=25).map(move |n| period(day, n)))
        .collect()
}

fn compare(fixed: &[Day], learned: &[Day]) {
    let a = periods(fixed);
    let b = periods(learned);
    assert_eq!((a.len(), b.len()), (750, 750));
    assert!(a != b);
    assert!(a.iter().any(|p| p.delinquent > 0 && p.refused > 0));
    assert!(b.iter().any(|p| p.low != p.high));
    assert!(
        fixed[1]
            .receipts
            .iter()
            .any(|r| r.quote.installment > 0 && r.book.debt.is_some())
    );
    assert!(fixed.iter().all(|d| {
        d.receipts
            .iter()
            .all(|r| r.payment == 0 || r.payment <= d.posted)
    }));
    assert!(learned.iter().any(|d| {
        d.receipts
            .iter()
            .any(|r| r.book.mean != r.quote.opening.mean)
    }));
    assert!(learned.iter().any(|d| {
        d.receipts
            .iter()
            .any(|r| r.quote.decision == Decision::Empty)
    }));
    assert!(
        learned
            .iter()
            .any(|d| d.receipts.iter().any(|r| r.lost > 0))
    );
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let requested = periods::requested(args).expect("hc-guard [--periods]");
    let mut extra = Vec::new();
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let trial = Trial { gpu, width };
        let initial = map::open(gpu, width);
        let fixed = trial.month(&initial, TERMS);
        let learned = trial.month(
            &initial,
            Terms {
                learned: true,
                ..TERMS
            },
        );
        compare(&fixed, &learned);
        if requested {
            extra.extend(periods(&fixed).iter().map(|p| p.row(width, false)));
            extra.extend(periods(&learned).iter().map(|p| p.row(width, true)));
        }
        guards::reject(gpu, width);
        println!(
            "market width={width} days=30 homes=25 people=100 shifts=90 produced=1440 remaining=2656"
        );
        println!(
            "compare width={width} periods=750 bids=different scarcity=observed installments=partial"
        );
        println!(
            "pickup width={width} day=15 blocked=held disputed=released retry=free balances=equal"
        );
    }
    if requested {
        println!("period,{}", periods::HEADER);
        for row in extra {
            println!("period,{row}");
        }
    }
}
