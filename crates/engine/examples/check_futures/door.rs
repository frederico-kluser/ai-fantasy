//! Day fifteen, same paid branch. Only the seller's lock changes.
use crate::sample;
use hermeneutic_core::{
    LocalGpu,
    clock::{Clock, Resolution},
    delegation::{Control, Filter, Finding, Lock, Origin, Reason, Receipt, Session},
    game::{ActionKey, WalkOutcome, WalkReply},
    goals::{Exclusion, Review},
    pickup::{Entry, Ledger, Stage, Status},
    prices::Prices,
    resident::Need,
    world_map::WorldMap,
};

const DAY: u32 = 15 * 86_400;
const PAY: u32 = DAY + 400;
const ARRIVE: u32 = DAY + 408;
const END: u32 = DAY + 409;
const GATE: Lock = Lock {
    by: 9,
    place: 1,
    from: ARRIVE,
    through: ARRIVE,
};
const HOLD: u32 = 15030;
const PAYMENT: u32 = 15031;
const PICKUP: u32 = 15040;
const FINAL: u32 = 15041;
const KEY: ActionKey = ActionKey {
    branch: 2,
    revision: 15400,
    id: 15408,
};

pub(super) struct Input {
    pub cash: u32,
    pub seller: u32,
    pub hunger: Need,
    pub price: u32,
}

pub(super) struct Door {
    pub open: Vec<u8>,
    pub closed: Vec<u8>,
    pub at: u32,
    pub paid: u32,
    pub eaten: Need,
    pub waiting: Need,
}

struct Run<'a>(&'a LocalGpu, u32);
struct Purchase {
    ledger: Ledger,
    prices: Prices,
    map: WorldMap<'static>,
    clock: Clock,
    prefix: [Resolution; 2],
}

fn paid(input: &Input, p: &Purchase) {
    let ledger = &p.ledger;
    assert_eq!((input.cash, input.price), (5, 5));
    assert_eq!(ledger.at(), PAY);
    assert_eq!(ledger.balance(7).unwrap().account.cash, 2);
    assert_eq!(ledger.balance(9).unwrap().account.cash, input.seller + 3);
    assert_eq!(ledger.balance(7).unwrap().account.hunger, input.hunger);
    assert_eq!(ledger.lot().custody, 1);
    let payment = ledger.receipt(PAYMENT).unwrap();
    assert_eq!(
        (payment.at, payment.entry, payment.status),
        (PAY, Entry::Pay(HOLD), Status::Applied)
    );
    let sale = p.prices.sale().unwrap();
    assert_eq!((sale.receipt, sale.observation.price), (PAYMENT, 3));
    assert_eq!(p.prices.estimate(), Some(450));
    assert_eq!((p.clock.cursor, p.clock.now), (2, PAY.into()));
}

fn caused(open: &Session<'_>, closed: &Session<'_>) {
    let a = open.receipt().unwrap();
    let b = closed.receipt().unwrap();
    assert_eq!(a.report, b.report);
    assert_eq!(a.report.key, KEY);
    consequences(open, closed);
}

fn consequences(open: &Session<'_>, closed: &Session<'_>) {
    let a = open.receipt().unwrap();
    let b = closed.receipt().unwrap();
    assert_eq!((a.place, b.place), (1, 1));
    assert_eq!((a.finding, b.finding), (Finding::Collected, Finding::Door));
    assert_eq!(a.collection.status, Status::Applied);
    assert_eq!(b.collection.status, Status::Obstructed);
    assert_eq!(a.collection.entry, Entry::Collect(HOLD));
    assert_eq!(a.collection.entry, b.collection.entry);
    assert_eq!(a.next, b.next);
    assert_eq!(a.next.due, u64::from(END));
    assert_eq!(b.revision, a.revision + 1);
    assert_eq!(open.review(), None);
    let review = closed.review().unwrap();
    assert_eq!(review.event(), b.next);
    assert_eq!(review.assessments()[0].result, Err(Exclusion::Access));
    assert_eq!(open.resolutions()[0], closed.resolutions()[0]);
    assert_eq!(
        open.resolutions()[1].event.resource,
        open.ledger().offer().id
    );
    assert_eq!(closed.resolutions()[1].event.resource, 0);
    assert_eq!(open.resolutions()[1].draw, closed.resolutions()[1].draw);
}

fn hunger(s: &Session<'_>) -> Need {
    s.ledger().balance(7).unwrap().account.hunger
}

fn continued(input: &Input, open: &Session<'_>, closed: &Session<'_>) {
    let (a, b) = (open.ledger(), closed.ledger());
    assert_eq!(open.clock(), closed.clock());
    assert_eq!((open.clock().now, open.clock().cursor), (END.into(), 5));
    assert_eq!(open.next_draw(), closed.next_draw());
    assert_eq!(open.resolutions()[2], closed.resolutions()[2]);
    assert_eq!(a.receipt(PAYMENT), b.receipt(PAYMENT));
    assert_eq!(
        a.balance(7).unwrap().account.cash,
        b.balance(7).unwrap().account.cash
    );
    assert_eq!(a.balance(9), b.balance(9));
    assert_eq!((a.lot().consumed, b.lot().consumed), (1, 0));
    assert_eq!((a.lot().custody, b.lot().custody), (0, 1));
    assert_eq!(a.receipt(HOLD).unwrap().claim.unwrap().stage, Stage::Eaten);
    let held = b.receipt(HOLD).unwrap().claim.unwrap();
    assert_eq!(held.stage, Stage::Paid);
    assert_eq!(held.pending.unwrap().due, u64::from(DAY + 410));
    assert_eq!(hunger(closed), input.hunger);
    assert_eq!(hunger(open).points + 1200, input.hunger.points);
    assert_eq!(hunger(open).remainder, input.hunger.remainder);
    let history = closed.resumed().unwrap().history();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].review, Some(Review::Due));
    assert_eq!(open.resumed(), None);
}

pub(super) fn play(gpu: &LocalGpu, width: u32, input: Input) -> Door {
    let run = Run(gpu, width);
    let purchase = run.purchase(&input);
    paid(&input, &purchase);
    let source = purchase.source();
    let mut open = run.pause(source);
    let mut closed = run.resume(source, &open);
    run.arrivals(&mut open, &mut closed);
    caused(&open, &closed);
    run.follow(&mut open, &mut closed);
    continued(&input, &open, &closed);
    archive::only_lock(&open, &closed);
    Door {
        open: purchase.archive(&open),
        closed: purchase.archive(&closed),
        at: open.ledger().at(),
        paid: open.ledger().offer().price,
        eaten: hunger(&open),
        waiting: hunger(&closed),
    }
}

#[path = "door/purchase.rs"]
mod purchase;

impl Purchase {
    fn source(&self) -> Origin<'_> {
        Origin {
            key: KEY,
            order: HOLD,
            operation: PICKUP,
            objective: 15021,
            from: 3,
            map: self.map,
            pass: None,
            control: Control::Delegated,
            ledger: &self.ledger,
            clock: &self.clock,
        }
    }
}

impl Run<'_> {
    fn query(&self, s: &Session<'_>, place: u32, expected: Option<u32>) {
        let prior = s.clone();
        let view = sample("query", || s.observe(self.0, place, self.1)).unwrap();
        assert_eq!(view.person, expected);
        assert_eq!(s, &prior);
    }

    fn pause<'a>(&self, source: Origin<'a>) -> Session<'a> {
        let mut s = Session::open(self.0, source, self.1).unwrap();
        let request = s.pending().unwrap();
        assert_eq!(
            (request.key(), request.actor(), request.destination()),
            (KEY, 7, 1)
        );
        assert_eq!(
            (request.departure(), request.expected_arrival()),
            (PAY.into(), ARRIVE.into())
        );
        self.query(&s, 3, Some(7));
        let cut = sample("pause", || s.advance(self.0, END, Filter::First, self.1)).unwrap();
        assert_eq!(
            (cut.reason, cut.at, cut.cursor),
            (Reason::Condition, DAY + 401, 3)
        );
        let wait = sample("pause", || s.advance(self.0, END, Filter::None, self.1)).unwrap();
        assert_eq!(
            (wait.reason, wait.at, wait.cursor),
            (Reason::Awaiting, ARRIVE, 3)
        );
        assert_eq!(wait.pending, Some(request));
        assert_eq!(s.clock().now, u64::from(DAY + 407));
        self.query(&s, 1, None);
        s
    }

    fn resume<'a>(&self, source: Origin<'a>, s: &Session<'_>) -> Session<'a> {
        let bytes = s.save();
        let restored =
            sample("resume", || Session::reopen(self.0, source, &bytes, self.1)).unwrap();
        assert_eq!(&restored, s);
        assert_eq!(restored.save(), bytes);
        restored
    }

    fn answer(&self, s: &mut Session<'_>, reply: WalkReply) -> Receipt {
        sample("physical", || s.reply(self.0, reply, self.1)).unwrap()
    }

    fn arrivals(&self, open: &mut Session<'_>, closed: &mut Session<'_>) {
        closed.lock(self.0, GATE, self.1).unwrap();
        assert_eq!(closed.revision(), open.revision() + 1);
        assert_eq!(closed.ledger(), open.ledger());
        assert_eq!(closed.pending(), open.pending());
        assert_eq!(closed.clock(), open.clock());
        assert_eq!(closed.next_draw(), open.next_draw());
        let request = open.pending().unwrap();
        let reply = WalkReply {
            key: request.key(),
            outcome: WalkOutcome::Arrived {
                at: request.expected_arrival(),
            },
        };
        let free = self.answer(open, reply);
        let refused = self.answer(closed, reply);
        assert_eq!(free.collection.id, PICKUP);
        assert_eq!(refused.collection.id, PICKUP);
        assert_eq!(hunger(open), hunger(closed));
        let before = closed.clone();
        assert_eq!(self.answer(closed, reply), refused);
        assert_eq!(*closed, before);
    }

    fn follow(&self, open: &mut Session<'_>, closed: &mut Session<'_>) {
        let eaten = open.follow(self.0, self.1).unwrap();
        let waiting = closed.follow(self.0, self.1).unwrap();
        assert_eq!((eaten.id, waiting.id), (FINAL, FINAL));
        assert_eq!(
            (eaten.entry, waiting.entry),
            (Entry::Eat(HOLD), Entry::Retry(HOLD))
        );
        assert_eq!(
            (eaten.status, waiting.status),
            (Status::Applied, Status::Applied)
        );
    }
}

#[path = "door/archive.rs"]
mod archive;

#[path = "door/continuation.rs"]
mod continuation;

#[path = "door/month.rs"]
mod month;
