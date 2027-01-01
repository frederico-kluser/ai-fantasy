//! Close one matched negotiation using the goal, agenda and pickup APIs.
use super::{BREAD, Run};
use hermeneutic_core::{
    appraisal::Mind,
    clock::{Clock, Event, Resolution},
    goals::{Alternative, Evidence, Goal, Method, Observed, Outcome, Permit, Situation, View},
    pickup::{Account, Action, Ledger, Lot, Offer, Operation, Stage},
    prices::{Decision, Prices, Signal},
    resident::Need,
    trade::Terms,
    world_map::{Scenario, WorldMap},
};

pub(super) fn account(actor: u32, cash: u32) -> Account {
    Account {
        actor,
        cash,
        hunger: Need {
            points: 8000,
            remainder: 17,
        },
    }
}

fn service(s: Offer) -> Alternative {
    Alternative {
        id: s.id,
        revision: s.revision,
        method: Method::Buy,
        place: s.place,
        opens: s.opens,
        closes: s.closes,
        service: 1,
        price: s.price,
        benefit: 9500,
        commitment: 0,
        effort: 0,
        risk: 0,
        known_method: true,
        known_means: true,
        access: true,
        reservation: None,
    }
}

fn totals(ledger: &Ledger, actor: u32) -> [u32; 4] {
    let Lot {
        free,
        reserved,
        custody,
        carried,
        consumed,
    } = ledger.lot();
    let a = ledger.balance(actor).unwrap().account;
    let b = ledger.balance(9).unwrap().account;
    [
        a.cash + b.cash,
        free + reserved + custody + carried + consumed,
        consumed,
        a.hunger.points,
    ]
}

impl Run<'_> {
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

    fn finish(
        &self,
        plan: hermeneutic_core::goals::Plan,
        map: WorldMap<'_>,
        offer: Offer,
    ) -> Permit {
        let grant = self.grant(plan.event());
        let observed = Observed {
            offer: service(offer),
            reservation: None,
            available: true,
            access: true,
        };
        let facts = Evidence {
            map,
            interrupted: false,
            funds: 8,
            observed: Some(observed),
        };
        let Outcome::Authorized(permit) = plan.execute(self.0, grant, facts, self.1).unwrap()
        else {
            panic!("expected a meal permit")
        };
        permit
    }

    fn permit(&self, actor: u32, offer: Offer) -> Permit {
        let scenario = Scenario {
            population: 10,
            crisis: false,
        };
        let map = WorldMap::import(&[1], &[], &[], scenario).unwrap();
        let reaction = Mind::new(actor, [0; 10])
            .advance(self.0, 100, &[], self.1)
            .unwrap();
        let view = View {
            map,
            map_revision: 1,
            alternatives: &[service(offer)],
            reaction: &reaction,
            review_at: 750,
        };
        let goal = Goal::new(Situation {
            actor,
            objective: 101,
            at: 100,
            place: 1,
            funds: 8,
            hunger: account(actor, 8).hunger,
        });
        let plan = goal.plan(self.0, view, self.1).unwrap();
        self.finish(plan, map, offer)
    }

    fn act(&self, book: &Ledger, buyer: u32, id: u32, action: Action<'_>) -> Ledger {
        let op = Operation {
            actor: buyer,
            id,
            action,
            revision: book.offer().revision,
        };
        book.advance(self.0, 80 + id, &[op], self.1).unwrap()
    }

    pub(super) fn settle(&self, quote: &Prices) -> (Ledger, Ledger) {
        let offer = quote.agreement().unwrap();
        let actor = quote.key().actor;
        let permit = self.permit(actor, offer);
        let accounts = [account(actor, 8), account(9, 10)];
        let opening = Ledger::open(self.0, offer, &accounts, self.1).unwrap();
        let reserve = Action::Reserve {
            permit: &permit,
            until: 120,
            terms: Terms::Cash,
        };
        let held = self.act(&opening, actor, 30, reserve);
        assert_eq!(held.balance(actor).unwrap().frozen, offer.price);
        assert_eq!(totals(&held, actor), [18, 1, 0, 8000]);
        let paid = self.act(&held, actor, 31, Action::Pay(30));
        assert_eq!(paid.balance(actor).unwrap().account.cash, 8 - offer.price);
        assert_eq!(paid.lot().custody, 1);
        assert_eq!(totals(&paid, actor), [18, 1, 0, 8000]);
        (held, paid)
    }

    fn eat(&self, paid: &Ledger, actor: u32) -> Ledger {
        let claim = paid.receipt(30).unwrap().claim.unwrap();
        assert_eq!(claim.stage, Stage::Paid);
        let grant = self.grant(claim.pending.unwrap());
        let action = Action::Collect {
            order: 30,
            grant,
            place: 1,
            access: true,
        };
        let taken = self.act(paid, actor, 32, action);
        assert_eq!(totals(&taken, actor), [18, 1, 0, 8000]);
        assert_eq!(taken.lot().carried, 1);
        let eaten = self.act(&taken, actor, 33, Action::Eat(30));
        assert_eq!(totals(&eaten, actor), [18, 1, 1, 6800]);
        eaten
    }

    pub(super) fn measure(&self, offers: &[Prices; 2]) -> [u32; 5] {
        let mut refused = 0;
        let mut coins = 0;
        let mut portions = 0;
        let mut meals = 0;
        for offer in offers {
            let actor = offer.key().actor;
            let end = if offer.agreement().is_some() {
                let (_, paid) = self.settle(offer);
                let paid_signal = Signal::Payment {
                    ledger: &paid,
                    receipt: 31,
                };
                let record = self.step(offer, 111, paid_signal);
                assert_eq!(record.sale().unwrap().observation.price, paid.offer().price);
                self.eat(&paid, actor)
            } else {
                assert_eq!(offer.decision(), Decision::NoDeal);
                refused += 1;
                let people = [account(actor, 8), account(9, 10)];
                Ledger::open(self.0, BREAD.offer, &people, self.1).unwrap()
            };
            let [money, food, eaten, _] = totals(&end, actor);
            coins += money;
            portions += food;
            meals += eaten;
        }
        [
            refused,
            offers[0].bid().abs_diff(offers[1].bid()),
            meals,
            coins,
            portions,
        ]
    }
}
