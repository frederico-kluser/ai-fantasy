//! UNI-02. Supervised service and return, with and without a visible counter.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::Clock,
    pickup::{Account, Entry, Ledger, Offer, Stage},
    resident::Need,
    society::{Program, SocietyError},
    world_map::authored::{AuthoredVillage, services::*},
};

#[path = "check_services/map.rs"]
mod map;

const CLOSED: Closure = Closure {
    route: 2,
    from: 13,
    through: 19,
};

struct Run<'a>(&'a LocalGpu, u32);

fn request<'a>(clock: &'a Clock, ledger: &'a Ledger) -> Visit<'a> {
    Visit {
        actor: 7,
        post: 20,
        order: 30,
        seconds: 3,
        access: true,
        shown: true,
        closure: None,
        clock,
        ledger,
    }
}

fn assert_delivery(d: &Delivery) {
    let book = &d.ledger;
    let trip = &d.journey;
    assert_eq!(u64::from(book.at()), trip.inbound.arrival);
    assert_eq!(trip.expense, 2);
    assert_eq!(d.custody.stage, Stage::Paid);
    assert_eq!(d.custody.amount, 0);
    assert_eq!(d.custody.changed_at, trip.payment);
    assert_eq!(d.custody.pending, Some(d.agenda[2].resolved[0].event));
    let claim = book.receipt(30).unwrap().claim.unwrap();
    assert_eq!(claim.stage, Stage::Taken);
    assert_eq!(claim.pending, None);
    assert_eq!(book.receipts().len(), 3);
    assert_eq!(book.receipt(31).unwrap().entry, Entry::Pay(30));
    assert_eq!(book.receipt(32).unwrap().entry, Entry::Collect(30));
    let buyer = book.balance(7).unwrap().account;
    assert_eq!((buyer.cash, buyer.hunger.points), (3, 8000));
    assert_eq!(book.balance(5).unwrap().account.cash, 12);
    let lot = book.lot();
    assert_eq!(
        [
            lot.free,
            lot.reserved,
            lot.custody,
            lot.carried,
            lot.consumed
        ],
        [0, 0, 0, 1, 0]
    );
    assert_eq!(d.agenda[3].clock.cursor, 4);
    assert_eq!(d.agenda[3].clock.now, trip.inbound.arrival);
}

fn assert_market(free: &Delivery, blocked: &Delivery) {
    let a = &free.journey;

    assert_eq!(a.outbound.routes, [1, 2]);
    assert_eq!(a.inbound.routes, [3]);
    assert_eq!(a.distance_cm, [500, 500]);
    assert_eq!(a.stop, None);
    assert_eq!((a.counter_wait, a.absence), (2, 24));
    assert_eq!(
        a.meeting,
        Meeting {
            seller: 5,
            place: 11,
            start: 22,
            end: 25
        }
    );
    assert_eq!(
        free.agenda.each_ref().map(|t| t.clock.now),
        [20, 25, 27, 34]
    );
    assert_delayed(blocked);
    assert_eq!(free.agenda[3].next, blocked.agenda[3].next);
}

fn assert_delayed(blocked: &Delivery) {
    let b = &blocked.journey;
    assert_eq!(
        b.stop,
        Some(Stop {
            place: 4,
            at: 14,
            seconds: 6
        })
    );
    assert_eq!((b.counter_wait, b.absence), (0, 28));
    assert_eq!(
        b.meeting,
        Meeting {
            seller: 5,
            place: 11,
            start: 26,
            end: 29
        }
    );
    assert_eq!(
        blocked.agenda.each_ref().map(|t| t.clock.now),
        [26, 29, 31, 38]
    );
    assert_eq!((b.inbound.departure, b.inbound.arrival), (31, 38));
    assert_eq!(b.payment, blocked.ledger.offer().closes);
}

impl Run<'_> {
    fn book(&self, village: &AuthoredVillage<'_>, place: u32) -> Ledger {
        let offer = Offer {
            id: 40,
            revision: 3,
            place,
            price: 2,
            opens: 22,
            closes: 30,
            stock: 1,
            seller: 5,
        };
        let accounts: Vec<_> = village
            .initial()
            .people
            .iter()
            .map(|person| Account {
                actor: person.account.id,
                cash: person.account.cash,
                hunger: Need {
                    points: 8000,
                    remainder: 17,
                },
            })
            .collect();
        let book = Ledger::open(self.0, offer, &accounts, self.1).unwrap();
        book.advance(self.0, 10, &[], self.1).unwrap()
    }

    fn compare(&self, village: &AuthoredVillage<'_>, v: Visit<'_>) -> Delivery {
        let shown = village.visit(self.0, v, self.1).unwrap();
        let hidden = village
            .visit(self.0, Visit { shown: false, ..v }, self.1)
            .unwrap();
        assert!(shown.delivery == hidden.delivery);
        assert_delivery(&shown.delivery);
        let view = shown.display;
        assert_eq!(
            (view.actor, view.point, view.exit, view.counter),
            (7, 3, 10, Some(11))
        );
        assert!(village.map().places().contains(&view.point));
        assert_eq!(
            hidden.display,
            Passage {
                counter: None,
                ..view
            }
        );
        assert_eq!(view.back, shown.delivery.ledger.at());
        shown.delivery
    }

    fn refuse(&self, village: &AuthoredVillage<'_>, v: Visit<'_>, reason: Refusal) {
        let reply = village.visit(self.0, v, self.1);
        assert_eq!(reply.err(), Some(SocietyError::Refused(reason)));
    }

    fn paid_return(&self, village: &AuthoredVillage<'_>, v: Visit<'_>, free: &Delivery) {
        let closure = Closure {
            route: 3,
            from: 27,
            through: 30,
        };
        let blocked = self.compare(
            village,
            Visit {
                closure: Some(closure),
                ..v
            },
        );
        let j = &blocked.journey;
        assert_eq!(j.payment, 26);
        assert_eq!(j.inbound.departure, 27);
        assert_eq!(
            j.stop,
            Some(Stop {
                place: 11,
                at: 27,
                seconds: 4
            })
        );
        assert_eq!(j.inbound.arrival, 38);
        assert_eq!(blocked.agenda[..3], free.agenda[..3]);
        assert_eq!(blocked.agenda[3].next, free.agenda[3].next);
        assert_eq!(blocked.custody, free.custody);
        assert_eq!(blocked.ledger.receipts(), free.ledger.receipts());
        assert_eq!(blocked.ledger.lot(), free.ledger.lot());
    }

    fn market(&self, village: &AuthoredVillage<'_>, v: Visit<'_>) {
        let before = v.ledger.save();
        let free = self.compare(village, v);
        let blocked = self.compare(
            village,
            Visit {
                closure: Some(CLOSED),
                ..v
            },
        );
        assert_market(&free, &blocked);
        self.paid_return(village, v, &free);
        let duplicate = Visit {
            clock: &blocked.agenda[3].clock,
            ledger: &blocked.ledger,
            ..v
        };
        self.refuse(village, duplicate, Refusal::Duplicate);
        self.refuse(village, Visit { access: false, ..v }, Refusal::Denied);
        self.refuse(&map::village(false), v, Refusal::Missing);
        let later = Closure {
            through: 20,
            ..CLOSED
        };
        self.refuse(
            village,
            Visit {
                closure: Some(later),
                ..v
            },
            Refusal::Time,
        );
        self.refuse(village, Visit { post: 21, ..v }, Refusal::Conflict);
        assert_eq!(v.ledger.save(), before);
    }

    fn workshop(&self, village: &AuthoredVillage<'_>, clock: &Clock) {
        let book = self.book(village, 12);
        let v = Visit {
            post: 21,
            ..request(clock, &book)
        };
        let visit = village.visit(self.0, v, self.1).unwrap();
        assert_delivery(&visit.delivery);
        let j = &visit.delivery.journey;
        assert_eq!(j.distance_cm, [600, 600]);
        assert_eq!(j.outbound.routes, [1, 4]);
        assert_eq!(j.inbound.routes, [5]);
        assert_eq!(
            j.meeting,
            Meeting {
                seller: 5,
                place: 12,
                start: 22,
                end: 25
            }
        );
        assert_eq!((j.outbound.arrival, j.inbound.arrival), (22, 36));
    }

    fn isolated(&self) {
        let sample = vec![
            7, 5, 5, 1, 2, 3, 11, 11, 10, 22, 30, 3, 2, 1, 1, 100, 1, 1, 0, 0, 0, 0, 2, 3, 11, 10,
            0, 0, 5, 0, 3, 11, 3, 7, 5, 0, 0, 0,
        ];
        let mut rows = vec![sample; 5];
        rows[1].pop();
        rows[2][13] = 0;
        rows[3][15] = u32::MAX;
        let reply = self.0.society(Program::Services, &rows, self.1).unwrap();
        let good = Ok(vec![
            7, 5, 3, 11, 10, 20, 22, 25, 26, 27, 34, 0, 2, 24, 2, 500, 500, 0, 0, 1, 11,
        ]);
        assert_eq!(
            reply,
            [
                good.clone(),
                Err(Refusal::Invalid),
                Err(Refusal::Denied),
                Err(Refusal::Range),
                good
            ]
        );
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    let village = map::village(true);
    let clock = Clock {
        now: 10,
        seed: 91,
        cursor: 0,
        events: vec![],
    };
    for width in [64, 128, 256] {
        let run = Run(&gpu, width);
        let ledger = run.book(&village, 11);
        run.market(&village, request(&clock, &ledger));
        run.workshop(&village, &clock);
        run.isolated();
        println!("service width={width} market=34 workshop=36 reverse=required access=checked");
        println!("closure width={width} wait=6 return=38 cost=2 inventory=1 duplicate=refused");
        println!("paid width={width} stopped=27 wait=4 back=38 receipts=equal");
        println!("visibility width={width} same=3 crossings=home meetings=equal bad_rows=3");
    }
}
