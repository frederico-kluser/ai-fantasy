//! Compare two private beliefs and two pricing rules on independent food lots.
use hermeneutic_core::{
    LocalGpu, Refusal,
    pickup::{Balance, Offer},
    prices::{Decision, Key, Listing, Order, Policy, Prices, Rules, Signal},
    society::SocietyError,
};
#[path = "check_prices/service.rs"]
mod service;
use service::account;

const BREAD: Listing = Listing {
    product: 42,
    offer: Offer {
        id: 10,
        revision: 3,
        place: 1,
        seller: 9,
        price: 5,
        opens: 10,
        closes: 700,
        stock: 1,
    },
};
const RULES: Rules = Rules {
    learning: 2500,
    minimum: 175,
};
const ADAPT: Policy = Policy::Adaptive;

fn new(actor: u32) -> Prices {
    Prices::new(
        Key {
            actor,
            product: 42,
            market: 1,
        },
        RULES,
    )
}

fn order(actor: u32, policy: Policy) -> Order {
    Order {
        listing: BREAD,
        buyer: Balance {
            account: account(actor, 8),
            frozen: 0,
        },
        limit: 8,
        urgency: 0,
        travel: 0,
        cost: 1,
        policy,
    }
}

struct Run<'a>(&'a LocalGpu, u32);
impl Run<'_> {
    fn step(&self, state: &Prices, at: u32, event: Signal<'_>) -> Prices {
        state.advance(self.0, at, event, self.1).unwrap()
    }

    fn origins(&self) -> [Prices; 2] {
        [
            self.step(
                &new(7),
                1,
                Signal::Origin {
                    low: 500,
                    high: 900,
                },
            ),
            self.step(
                &new(8),
                1,
                Signal::Origin {
                    low: 100,
                    high: 100,
                },
            ),
        ]
    }

    fn compare(&self, people: &[Prices; 2], policy: Policy) -> [Prices; 2] {
        [
            self.step(&people[0], 30, Signal::Bid(order(7, policy))),
            self.step(&people[1], 30, Signal::Bid(order(8, policy))),
        ]
    }

    fn information(&self, people: &[Prices; 2], offers: &[Prices; 2]) {
        let request = order(7, ADAPT);
        let low = self.step(&people[1], 30, Signal::Bid(order(8, ADAPT)));
        let high = self.step(&people[0], 30, Signal::Bid(request));
        assert_eq!(&[high, low], offers);
        assert_eq!([offers[0].bid(), offers[1].bid()], [7, 1]);
        assert_eq!(offers[1].decision(), Decision::NoDeal);
        let empty = self.step(&new(7), 30, Signal::Bid(request));
        assert_eq!(empty.decision(), Decision::Unknown);
        assert_eq!(empty.estimate(), None);
        let seeded = self.step(&new(7), 10, Signal::Notice(BREAD));
        assert_eq!(seeded.estimate(), Some(500));
        self.sensitivity(&people[0], request);
        assert_eq!(offers[0].ask(), 2);
        println!("private width={} bids=7/1 unknown=true notice=500", self.1);
    }

    fn sensitivity(&self, first: &Prices, request: Order) {
        let quote = |r| self.step(first, 30, Signal::Bid(r));
        assert_eq!(
            quote(Order {
                urgency: 10000,
                ..request
            })
            .bid(),
            8
        );
        assert_eq!(
            quote(Order {
                travel: 100,
                ..request
            })
            .bid(),
            6
        );
        assert_eq!(
            quote(Order {
                limit: 3,
                ..request
            })
            .bid(),
            3
        );
        let mut held = request;
        held.buyer.frozen = 6;
        assert_eq!(quote(held).bid(), 2);
        let mut plenty = request;
        plenty.listing.offer.stock = 2;
        assert_eq!(quote(plenty).ask(), 1);
        plenty.listing.offer.stock = 0;
        assert_eq!(quote(plenty).decision(), Decision::NoDeal);
    }

    fn history(&self, origin: &Prices) -> Prices {
        let closed = self.step(origin, 5, Signal::Notice(BREAD));
        assert_eq!(closed.decision(), Decision::Closed);
        assert_eq!(closed.observation(), None);
        let notice = self.step(&closed, 10, Signal::Notice(BREAD));
        assert_eq!(notice.decision(), Decision::Advertised);
        assert_eq!(notice.observation().unwrap().price, 5);
        assert_eq!(notice.estimate(), Some(700));
        assert_eq!(notice.sale(), None);
        let dear = Order {
            cost: 7,
            ..order(7, ADAPT)
        };
        let failed = self.step(&notice, 20, Signal::Bid(dear));
        assert_eq!(failed.decision(), Decision::NoDeal);
        assert_eq!(failed.uncertainty(), 300);
        assert_eq!(failed.sale(), None);
        assert_eq!(failed.observation(), notice.observation());
        let matched = self.step(&failed, 30, Signal::Bid(order(7, ADAPT)));
        assert_eq!(matched.decision(), Decision::Agreed);
        assert_eq!(matched.agreement().unwrap().price, 4);
        assert_eq!(matched.sale(), None);
        matched
    }

    fn learn(&self, quote: &Prices, mismatched: &Prices) {
        let (held, paid) = self.settle(quote);
        let wrong = Signal::Payment {
            ledger: &held,
            receipt: 30,
        };
        self.refuse(quote, 110, wrong, Refusal::Denied);
        let payment = Signal::Payment {
            ledger: &paid,
            receipt: 31,
        };
        self.refuse(mismatched, 111, payment, Refusal::Conflict);
        let learned = self.step(quote, 111, payment);
        assert_eq!(learned.decision(), Decision::Realized);
        let sale = learned.sale().unwrap();
        assert_eq!([sale.lot, sale.revision, sale.receipt], [10, 4, 31]);
        assert_eq!(sale.observation.at, 111);
        assert_eq!(learned.observation().unwrap().price, 4);
        assert_eq!(learned.estimate(), Some(625));
        assert_eq!(learned.uncertainty(), 175);
        assert_eq!(learned.confidence(), 10000);
        assert_eq!(learned, self.step(quote, 111, payment));
        self.refuse(&learned, 112, payment, Refusal::Time);
        self.retention(&learned);
        let bid = self.step(&learned, 112, Signal::Bid(order(7, ADAPT)));
        assert_eq!(bid.bid(), 6);
        println!(
            "learn width={} advertised=5 failed=300 paid=4 estimate=625 confidence=9000",
            self.1
        );
    }

    fn retention(&self, learned: &Prices) {
        let mut bytes = learned.save();
        let reopened = Prices::reopen(self.0, &bytes, self.1).unwrap();
        assert_eq!(&reopened, learned);
        assert_eq!(reopened.save(), bytes);
        bytes[21] ^= 1;
        assert_eq!(
            Prices::reopen(self.0, &bytes, self.1),
            Err(SocietyError::Reply)
        );
        let next = self.step(learned, 112, Signal::Notice(BREAD));
        assert_eq!(next.observation().unwrap().price, 5);
        assert_eq!(next.sale(), learned.sale());
        let later = self.step(learned, 1111, Signal::Wait);
        assert_eq!(later.confidence(), 9000);
        assert_eq!(later.sale(), learned.sale());
        assert_eq!(later.estimate(), Some(625));
        let interim = self.step(learned, 411, Signal::Wait);
        let split = self.step(&interim, 1111, Signal::Wait);
        assert_eq!(split.confidence(), later.confidence());
        assert_eq!(split.estimate(), later.estimate());
        assert_eq!(split.sale(), later.sale());
        let old = self.step(&split, 20111, Signal::Wait);
        assert_eq!(old.confidence(), 0);
        assert_eq!(old.observation(), learned.observation());
    }

    fn refuse(&self, s: &Prices, at: u32, e: Signal<'_>, reason: Refusal) {
        assert_eq!(
            s.advance(self.0, at, e, self.1),
            Err(SocietyError::Refused(reason))
        );
    }

    fn limits(&self, first: &Prices, second: &Prices) {
        let mut request = order(7, ADAPT);
        self.refuse(first, 1, Signal::Wait, Refusal::Time);
        self.refuse(second, 15, Signal::Bid(request), Refusal::Denied);
        request.listing.product = 41;
        self.refuse(first, 15, Signal::Bid(request), Refusal::Conflict);
        request.listing = BREAD;
        request.listing.offer.place = 2;
        self.refuse(first, 15, Signal::Bid(request), Refusal::Conflict);
        request.listing.offer.place = 1;
        request.listing.offer.price = 15;
        self.refuse(first, 15, Signal::Bid(request), Refusal::Range);
        let invalid = Prices::new(
            first.key(),
            Rules {
                learning: 10001,
                ..RULES
            },
        );
        self.refuse(&invalid, 1, Signal::Wait, Refusal::Range);
        let mut rich = order(7, ADAPT);
        rich.listing.offer.revision = u32::MAX;
        self.refuse(first, 15, Signal::Bid(rich), Refusal::Range);
        assert_eq!(first.estimate(), Some(700));
    }

    fn boundaries(&self, first: &Prices) {
        let mut request = order(7, ADAPT);
        request.urgency = 10001;
        self.refuse(first, 15, Signal::Bid(request), Refusal::Range);
        request.urgency = 10000;
        request.buyer.frozen = 9;
        self.refuse(first, 15, Signal::Bid(request), Refusal::Funds);
        request.buyer.frozen = 0;
        request.buyer.account.cash = 15;
        request.limit = 15;
        request.cost = 14;
        let origin = Signal::Origin {
            low: 1400,
            high: 1400,
        };
        self.refuse(first, 15, origin, Refusal::Duplicate);
        let highest = self.step(&new(7), 1, origin);
        let ceiling = self.step(&highest, 15, Signal::Bid(request));
        assert_eq!(
            [
                ceiling.bid(),
                ceiling.ask(),
                ceiling.agreement().unwrap().price
            ],
            [14; 3]
        );
        request.travel = u32::MAX;
        let far = self.step(&highest, 15, Signal::Bid(request));
        assert_eq!(far.decision(), Decision::NoDeal);
        assert_eq!(far.bid(), 0);
    }
}

impl Run<'_> {
    fn trials(&self) {
        let people = self.origins();
        let adaptive = self.compare(&people, ADAPT);
        self.information(&people, &adaptive);
        let agreement = self.history(&people[0]);
        let fixed = self.compare(&people, Policy::Fixed);
        assert_eq!([fixed[0].bid(), fixed[1].bid()], [5, 5]);
        assert_eq!(fixed[0].agreement().unwrap().price, 5);
        assert_eq!(fixed[1].agreement().unwrap().price, 5);
        self.learn(&agreement, &fixed[0]);
        self.limits(&people[0], &people[1]);
        self.boundaries(&people[0]);
        let a = self.measure(&fixed);
        let b = self.measure(&adaptive);
        assert_eq!(a, [0, 0, 2, 36, 2]);
        assert_eq!(b, [1, 6, 1, 36, 2]);
        println!("control width={} fixed={a:?} adaptive={b:?}", self.1);
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        Run(&gpu, width).trials();
    }
}
