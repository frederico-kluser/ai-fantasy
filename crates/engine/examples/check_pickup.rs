//! One portion remains traceable until consumption or a full refund.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    appraisal::Mind,
    clock::{Clock, Event, Resolution},
    goals::Permit,
    goals::{Alternative, Evidence, Goal, Method, Observed, Outcome, Situation, View},
    pickup::{Account, Action, Claim, Entry, Ledger, Lot, Offer, Operation, Stage, Status},
    resident::Need,
    society::SocietyError,
    trade::Terms,
    world_map::{Scenario, WorldMap},
};

const SHOP: Offer = Offer {
    id: 10,
    revision: 3,
    place: 1,
    seller: 9,
    price: 2,
    opens: 10,
    closes: 700,
    stock: 1,
};

fn account(actor: u32, cash: u32) -> Account {
    Account {
        actor,
        cash,
        hunger: Need {
            points: 8000,
            remainder: 17,
        },
    }
}

fn reserve(id: u32, permit: &Permit) -> Operation<'_> {
    Operation {
        id,
        actor: permit.proposal().actor,
        revision: 3,
        action: Action::Reserve {
            permit,
            until: 120,
            terms: Terms::Cash,
        },
    }
}

fn shop() -> Alternative {
    Alternative {
        id: 10,
        revision: 3,
        method: Method::Buy,
        place: 1,
        opens: 10,
        closes: 700,
        service: 1,
        price: 2,
        benefit: 7000,
        commitment: 0,
        effort: 0,
        risk: 0,
        known_method: true,
        known_means: true,
        access: true,
        reservation: None,
    }
}

fn op(id: u32, action: Action<'static>) -> Operation<'static> {
    Operation {
        id,
        actor: 7,
        revision: 3,
        action,
    }
}

fn attempt(id: u32, grant: Resolution, access: bool) -> Operation<'static> {
    op(
        id,
        Action::Collect {
            order: 30,
            grant,
            place: 1,
            access,
        },
    )
}

fn cancel(id: u32, authorized: bool) -> Operation<'static> {
    op(
        id,
        Action::Cancel {
            order: 30,
            authorized,
        },
    )
}

fn claim(book: &Ledger) -> Claim {
    book.receipt(30).unwrap().claim.unwrap()
}

fn cash(book: &Ledger, id: u32) -> u32 {
    book.balance(id).unwrap().account.cash
}

fn audit(book: &Ledger, coins: [u32; 2], amounts: [u32; 5], points: u32) {
    let Lot {
        free,
        reserved,
        custody,
        carried,
        consumed,
    } = book.lot();
    assert_eq!([free, reserved, custody, carried, consumed], amounts);
    assert_eq!([cash(book, 7), cash(book, 9)], coins);
    let hunger = book.balance(7).unwrap().account.hunger;
    assert_eq!((hunger.points, hunger.remainder), (points, 17));
}

fn observed(map: WorldMap<'_>) -> Evidence<'_> {
    let observed = Observed {
        offer: shop(),
        reservation: None,
        available: true,
        access: true,
    };
    Evidence {
        map,
        interrupted: false,
        funds: 5,
        observed: Some(observed),
    }
}

struct Run<'a>(&'a LocalGpu, u32);
impl Run<'_> {
    fn last(&self, a: &Permit, b: &Permit) {
        let people = [account(7, 5), account(8, 4), account(9, 10)];
        let open = Ledger::open(self.0, SHOP, &people, self.1).unwrap();
        let one = self.next(&open, 110, &[reserve(30, a)]);
        assert_eq!(one.balance(7).unwrap().frozen, 2);
        assert_eq!(one.receipt(30).unwrap().status, Status::Applied);
        let unknown = Operation {
            actor: 11,
            ..reserve(30, a)
        };
        assert_eq!(
            open.advance(self.0, 110, &[unknown], self.1),
            Err(SocietyError::Refused(Refusal::Missing))
        );
        let ops = [reserve(20, b), reserve(30, a)];
        let next = open.advance(self.0, 110, &ops, self.1).unwrap();
        assert_eq!(next.receipt(30).unwrap().status, Status::Applied);
        assert_eq!(next.receipt(20).unwrap().status, Status::Stock);
        assert_eq!(next.balance(7).unwrap().frozen, 2);
        assert_eq!(next.balance(8).unwrap().frozen, 0);
        assert_eq!([cash(&next, 7), cash(&next, 8), cash(&next, 9)], [5, 4, 10]);
        assert_eq!(
            next,
            open.advance(self.0, 110, &[ops[1], ops[0]], self.1)
                .unwrap()
        );
    }

    fn grant(&self, event: Event) -> Resolution {
        let clock = Clock {
            seed: 91,
            now: event.start,
            cursor: 0,
            events: vec![event],
        };
        let result = self
            .0
            .advance_pages(&clock, event.due, &[], self.1)
            .unwrap();
        assert_eq!(result.tick.clock.cursor, 1);
        result.tick.resolved[0]
    }

    fn permit(&self, actor: u32, objective: u32, at: u32) -> Permit {
        let scenario = Scenario {
            population: 10,
            crisis: false,
        };
        let map = WorldMap::import(&[1], &[], &[], scenario).unwrap();
        let reaction = Mind::new(actor, [0; 10])
            .advance(self.0, at, &[], self.1)
            .unwrap();
        let view = View {
            map,
            map_revision: 1,
            alternatives: &[shop()],
            reaction: &reaction,
            review_at: 750,
        };
        let goal = Goal::new(Situation {
            actor,
            objective,
            at,
            place: 1,
            funds: 5,
            hunger: account(actor, 5).hunger,
        });
        let plan = goal.plan(self.0, view, self.1).unwrap();
        let grant = self.grant(plan.event());
        let facts = observed(map);
        let Outcome::Authorized(permit) = plan.execute(self.0, grant, facts, self.1).unwrap()
        else {
            panic!("expected local service");
        };
        permit
    }

    fn next(&self, from: &Ledger, at: u32, ops: &[Operation<'_>]) -> Ledger {
        from.advance(self.0, at, ops, self.1).unwrap()
    }

    fn funds(&self, a: &Permit, c: &Permit) {
        let people = [account(7, 2), account(9, 10)];
        let open = Ledger::open(self.0, Offer { stock: 2, ..SHOP }, &people, self.1).unwrap();
        let held = self.next(&open, 110, &[reserve(31, c), reserve(30, a)]);
        assert_eq!(held.receipt(31).unwrap().status, Status::Funds);
        assert_eq!(held.balance(7).unwrap().frozen, 2);
        audit(&held, [2, 10], [1, 1, 0, 0, 0], 8000);
        let end = self.next(&held, 120, &[op(32, Action::Pay(30))]);
        audit(&end, [0, 12], [1, 0, 1, 0, 0], 8000);
        let expired = self.next(&held, 121, &[op(32, Action::Pay(30))]);
        assert_eq!(claim(&expired).stage, Stage::Expired);
        assert_eq!(expired.receipt(32).unwrap().status, Status::Closed);
        assert_eq!(expired.balance(7).unwrap().frozen, 0);
        audit(&expired, [2, 10], [2, 0, 0, 0, 0], 8000);
        println!(
            "hold width={} winner=7 cash=5/4/10 last=2 expired=121",
            self.1
        );
    }

    fn pay(&self, a: &Permit) -> Ledger {
        let people = [account(7, 5), account(9, 10)];
        let open = Ledger::open(self.0, SHOP, &people, self.1).unwrap();
        audit(&open, [5, 10], [1, 0, 0, 0, 0], 8000);
        let held = self.next(&open, 110, &[reserve(30, a)]);
        audit(&held, [5, 10], [0, 1, 0, 0, 0], 8000);
        let paid = self.next(&held, 111, &[op(31, Action::Pay(30))]);
        audit(&paid, [3, 12], [0, 0, 1, 0, 0], 8000);
        assert_eq!(claim(&paid).stage, Stage::Paid);
        assert_eq!(paid.balance(7).unwrap().frozen, 0);
        paid
    }

    fn door(&self, paid: &Ledger, first: Resolution) {
        let bytes = paid.save();
        let closed = attempt(32, first, false);
        let blocked = self.next(paid, 112, &[closed]);
        assert_eq!(claim(&blocked).stage, Stage::Blocked);
        assert_eq!(blocked.receipt(32).unwrap().status, Status::Obstructed);
        audit(&blocked, [3, 12], [0, 0, 1, 0, 0], 8000);
        let saved = Ledger::reopen(self.0, &bytes, self.1).unwrap();
        assert_eq!(saved, *paid);
        assert_eq!(self.next(&saved, 112, &[closed]), blocked);
        let back = Ledger::reopen(self.0, &blocked.save(), self.1).unwrap();
        let retry = self.next(&back, 114, &[op(33, Action::Retry(30))]);
        audit(&retry, [3, 12], [0, 0, 1, 0, 0], 8000);
        let stale = self.next(&retry, 115, &[attempt(34, first, true)]);
        assert_eq!(stale.receipt(34).unwrap().status, Status::Denied);
        let grant = self.grant(claim(&stale).pending.unwrap());
        let ok = attempt(35, grant, true);
        let taken = self.next(&stale, 116, &[ok]);
        assert_eq!(claim(&taken).stage, Stage::Taken);
        audit(&taken, [3, 12], [0, 0, 0, 1, 0], 8000);
        let replay = taken.advance(self.0, 117, &[ok], self.1);
        assert_eq!(replay, Err(SocietyError::Refused(Refusal::Duplicate)));
        let again = self.next(&taken, 117, &[attempt(36, grant, true)]);
        assert_eq!(again.receipt(36).unwrap().status, Status::Closed);
        let meal = self.next(&again, 118, &[op(37, Action::Eat(30))]);
        assert_eq!(claim(&meal).stage, Stage::Eaten);
        audit(&meal, [3, 12], [0, 0, 0, 0, 1], 6800);
        let repeat = self.next(&meal, 119, &[op(38, Action::Eat(30))]);
        assert_eq!(repeat.receipt(38).unwrap().status, Status::Closed);
        audit(&repeat, [3, 12], [0, 0, 0, 0, 1], 6800);
        println!(
            "door width={} paid=3/12 custody=1 taken=1 eaten=1 hunger=6800+17",
            self.1
        );
    }

    fn race(&self, paid: &Ledger, grant: Resolution) {
        let pickup = attempt(33, grant, true);
        let reversed = self.next(paid, 112, &[pickup, cancel(32, true)]);
        assert_eq!(claim(&reversed).stage, Stage::Cancelled);
        assert_eq!(reversed.receipt(33).unwrap().status, Status::Closed);
        audit(&reversed, [5, 10], [1, 0, 0, 0, 0], 8000);
        assert_eq!(reversed, self.next(paid, 112, &[cancel(32, true), pickup]));
        let taken = self.next(paid, 112, &[cancel(34, true), pickup]);
        assert_eq!(claim(&taken).stage, Stage::Taken);
        assert_eq!(taken.receipt(34).unwrap().status, Status::Closed);
        audit(&taken, [3, 12], [0, 0, 0, 1, 0], 8000);
        let refused = self.next(paid, 112, &[cancel(32, false)]);
        assert_eq!(refused.receipt(32).unwrap().status, Status::Denied);
        audit(&refused, [3, 12], [0, 0, 1, 0, 0], 8000);
        let eligible = self.next(paid, 112, &[cancel(32, false), pickup]);
        assert_eq!(claim(&eligible).stage, Stage::Taken);
        let spent = Operation {
            actor: 9,
            ..op(33, Action::Send { to: 7, amount: 12 })
        };
        let empty = self.next(&refused, 113, &[spent]);
        let wait = self.next(&empty, 114, &[cancel(34, true)]);
        assert_eq!(wait.receipt(34).unwrap().status, Status::RefundFunds);
        assert_eq!(claim(&wait), claim(paid));
        audit(&wait, [15, 0], [0, 0, 1, 0, 0], 8000);
        let restored = self.next(&wait, 115, &[op(35, Action::Send { to: 9, amount: 2 })]);
        let refund = self.next(&restored, 116, &[cancel(36, true)]);
        assert_eq!(claim(&refund).stage, Stage::Cancelled);
        audit(&refund, [15, 0], [1, 0, 0, 0, 0], 8000);
        println!("race width={} refund=5/10 pickup=3/12 pending=15/0", self.1);
    }

    fn credit(&self, a: &Permit) {
        let open = Ledger::open(self.0, SHOP, &[account(7, 5), account(9, 10)], self.1).unwrap();
        let terms = Terms::Credit { due: 300 };
        let order = Operation {
            action: Action::Reserve {
                permit: a,
                until: 120,
                terms,
            },
            ..reserve(30, a)
        };
        let held = self.next(&open, 110, &[order]);
        assert_eq!(held.balance(7).unwrap().frozen, 0);
        let paid = self.next(&held, 111, &[op(31, Action::Pay(30))]);
        let grant = self.grant(claim(&paid).pending.unwrap());
        let taken = self.next(&paid, 112, &[attempt(32, grant, true)]);
        audit(&taken, [5, 10], [0, 0, 0, 1, 0], 8000);
        let v = taken.voucher(30, 32).unwrap();
        assert_eq!(v.order().claim.unwrap().amount, 2);
        assert_eq!(v.collection().entry, Entry::Collect(30));
        assert_eq!(v.collection().at, 112);
        let repaid = self.next(&taken, 300, &[op(33, Action::Repay(30))]);
        assert_eq!(claim(&repaid).amount, 0);
        let again = self.next(&repaid, 301, &[op(34, Action::Repay(30))]);
        assert_eq!(again.receipt(34).unwrap().status, Status::Closed);
        audit(&again, [3, 12], [0, 0, 0, 1, 0], 8000);
        println!(
            "credit width={} principal=2 delivery=112 paid=300 outstanding=0",
            self.1
        );
    }

    fn limits(&self, a: &Permit, paid: &Ledger) {
        let people = [account(7, 5), account(9, 10)];
        let zero = Ledger::open(self.0, Offer { price: 0, ..SHOP }, &people, self.1);
        assert_eq!(zero, Err(SocietyError::Refused(Refusal::Range)));
        let old = Operation {
            revision: 2,
            ..cancel(33, true)
        };
        let other = Operation {
            actor: 9,
            ..cancel(34, true)
        };
        let wrong = self.next(
            paid,
            112,
            &[old, other, op(35, Action::Pay(30)), op(36, Action::Eat(30))],
        );
        assert_eq!(wrong.receipt(33).unwrap().status, Status::Stale);
        assert_eq!(wrong.receipt(34).unwrap().status, Status::Denied);
        assert_eq!(wrong.receipt(35).unwrap().status, Status::Closed);
        assert_eq!(wrong.receipt(36).unwrap().status, Status::Closed);
        audit(&wrong, [3, 12], [0, 0, 1, 0, 0], 8000);
        let dup = paid.advance(self.0, 112, &[reserve(32, a)], self.1);
        assert_eq!(dup, Err(SocietyError::Refused(Refusal::Duplicate)));
        let past = paid.advance(self.0, 111, &[cancel(32, true)], self.1);
        assert_eq!(past, Err(SocietyError::Refused(Refusal::Time)));
        let mut bytes = paid.save();
        bytes[30] ^= 1;
        assert_eq!(
            Ledger::reopen(self.0, &bytes, self.1),
            Err(SocietyError::Reply)
        );
        assert_eq!(paid.balance(1), None);
        assert_eq!(paid.voucher(30, 80), Err(Error::Shape.into()));
    }

    fn capacity(&self, a: &Permit) {
        let people = [account(7, 5), account(9, 10)];
        let open = Ledger::open(self.0, SHOP, &people, self.1).unwrap();
        let send = |i: usize| op(64 - i as u32, Action::Send { to: 9, amount: 1 });
        let batch: [Operation<'_>; 64] = std::array::from_fn(send);
        let full = self.next(&open, 500, &batch);
        assert_eq!(full.receipt(6).unwrap().status, Status::Funds);
        audit(&full, [0, 15], [1, 0, 0, 0, 0], 8000);
        let over = full.advance(self.0, 501, &[cancel(65, true)], self.1);
        assert_eq!(over, Err(SocietyError::Refused(Refusal::Capacity)));
        let wealthy = [account(7, 5), account(9, u32::MAX)];
        let high = Ledger::open(self.0, SHOP, &wealthy, self.1).unwrap();
        let held = self.next(&high, 110, &[reserve(30, a)]);
        let overflow = held.advance(self.0, 111, &[op(31, Action::Pay(30))], self.1);
        assert_eq!(overflow, Err(SocietyError::Refused(Refusal::Range)));
        audit(&held, [5, u32::MAX], [0, 1, 0, 0, 0], 8000);
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let run = Run(&gpu, width);
        let a = run.permit(7, 101, 100);
        let b = run.permit(8, 102, 101);
        let c = run.permit(7, 103, 102);
        run.last(&a, &b);
        run.funds(&a, &c);
        let paid = run.pay(&a);
        let grant = run.grant(claim(&paid).pending.unwrap());
        run.door(&paid, grant);
        run.race(&paid, grant);
        run.credit(&a);
        run.limits(&a, &paid);
        run.capacity(&a);
    }
}
