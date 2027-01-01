//! A witnessed promise and three continuations of the same food sale.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::Clock,
    encounter::Encounter,
    planning::MealPlan,
    resident::{Emotion, Resident, Signal},
    scene::Act,
    trade::{CreditReview, Promise, Sale, Trade, TradeError},
};

#[path = "check_credit/batch.rs"]
mod batch;
#[path = "check_credit/market.rs"]
mod market;

const NOW: u64 = 21600;
const DUE: u64 = 22000;

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

struct Market {
    credit: Trade,
    cash: Sale,
    ask: Encounter,
    other: Encounter,
    due: MealPlan,
    clock: Clock,
    people: Vec<Resident>,
    plans: [MealPlan; 3],
    away: MealPlan,
}

fn known(review: &CreditReview, promise: Promise, trust: i32, answer: Act, signal: Signal) {
    assert_eq!(review.promise, promise);
    assert_eq!((review.trust, review.answer), (trust, answer));
    let copy = review.memory.unwrap();
    assert_eq!((copy.id, copy.recipient, copy.source), (12, 8, Some(7)));
    assert_eq!((copy.subject, copy.signal), (42, signal));
}

impl Probe<'_> {
    fn promise(&self, m: &Market, paid: &Sale) {
        let review = |sale, turn| self.gpu.review_credit(sale, turn, &m.due, self.width);
        let open = review(&m.credit.sale, &m.ask).unwrap();
        known(&open, Promise::Open, 0, Act::Accept, Signal::Surprise);
        assert_eq!(open.memory.unwrap().at, DUE);
        assert_eq!((m.credit.buyer.cash, m.credit.workshop.cash), (250, 260));
        assert_eq!((m.credit.sale.debt(), m.credit.sale.paid_at()), (10, None));
        assert_eq!(
            review(&m.cash, &m.ask),
            Err(TradeError::Refused(Refusal::Invalid))
        );
        assert_eq!(
            review(&m.credit.sale, &m.other),
            Err(TradeError::Refused(Refusal::Conflict))
        );
        assert_eq!(
            review(paid, &m.ask),
            Err(TradeError::Refused(Refusal::Time))
        );
        println!(
            "promise width={} buyer=7 witness=8 due=22000 debt=10 paid=0 trust=0 answer=Accept rejected=Invalid,Conflict,Time",
            self.width
        );
    }

    fn reaction(&self, m: &Market, review: &CreditReview) {
        let copy = review.memory.unwrap();
        assert_eq!(copy.at, DUE + 1);
        let after = self.advance(&m.people, &m.clock, &[copy]);
        let fear = |p: &Resident| p.feeling(Emotion::Fear).unwrap().level;
        assert!(fear(&after[1]) > fear(&m.people[1]));
        assert_eq!(after[1].memories().last(), Some(&copy));
        for i in [0, 2, 3] {
            assert_eq!(after[i], m.people[i]);
        }
        assert_eq!(after[1].traits().trust, 0);
    }

    fn witnessed(&self, m: &Market, paid: &Sale, late: &Sale) -> CreditReview {
        let review = |sale| {
            self.gpu
                .review_credit(sale, &m.ask, &m.plans[0], self.width)
                .unwrap()
        };
        let broken = review(&m.credit.sale);
        known(&broken, Promise::Broken, -3000, Act::Refuse, Signal::Threat);
        self.reaction(m, &broken);
        known(
            &review(paid),
            Promise::Kept,
            1000,
            Act::Accept,
            Signal::Gain,
        );
        known(
            &review(late),
            Promise::Late,
            -3000,
            Act::Refuse,
            Signal::Threat,
        );
        assert_eq!(review(&m.credit.sale), broken);
        println!(
            "witness width={} broken=-3000,Refuse kept=1000,Accept late=-3000,Refuse fear=increased memory=12",
            self.width
        );
        broken
    }

    fn unseen(&self, m: &Market, paid: &Sale) {
        for plan in [&m.plans[1], &m.plans[2], &m.away] {
            let review = |sale| {
                self.gpu
                    .review_credit(sale, &m.ask, plan, self.width)
                    .unwrap()
            };
            let control = review(paid);
            assert_eq!(control.promise, Promise::Unknown);
            assert_eq!((control.trust, control.answer), (0, Act::Accept));
            assert_eq!(control.memory, None);
            assert_eq!(review(&m.credit.sale), control);
        }
        println!(
            "control width={} fragment=9 absent=10 away=8 trust=0 answer=Accept memory=none equal=true",
            self.width
        );
    }

    fn check(&self) -> CreditReview {
        let m = self.open();
        let pay = |now| self.gpu.repay(&m.credit, now, self.width).unwrap();
        let paid = pay(DUE);
        let late = pay(DUE + 1);
        for (trade, when) in [(paid, DUE), (late, DUE + 1)] {
            assert_eq!((trade.buyer.cash, trade.workshop.cash), (240, 270));
            assert_eq!((trade.sale.debt(), trade.sale.paid_at()), (0, Some(when)));
        }
        self.promise(&m, &late.sale);
        let result = self.witnessed(&m, &paid.sale, &late.sale);
        self.unseen(&m, &paid.sale);
        batch::check(self.gpu, self.width);
        result
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let result = Probe { gpu: &gpu, width }.check();
        assert_eq!(reference.get_or_insert(result), &result);
    }
}
