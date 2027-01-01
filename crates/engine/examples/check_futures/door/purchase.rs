//! A second lot. Prices sets the terms and only the ledger settles them.
use super::*;
use hermeneutic_core::{
    appraisal::Mind,
    goals::{
        Alternative, Evidence, Goal, Method, Observed, Outcome, Permit, Plan, Situation, View,
    },
    pickup::{Account, Action, Balance, Offer, Operation},
    prices::{Decision, Key, Listing, Order, Policy, Rules, Signal},
    trade::Terms,
    world_map::{Route, Scenario},
};

const ROADS: [Route; 2] = [
    Route {
        id: 1,
        from: 3,
        to: 1,
        seconds: 8,
    },
    Route {
        id: 2,
        from: 1,
        to: 3,
        seconds: 8,
    },
];
const LOAF: Listing = Listing {
    product: 42,
    offer: Offer {
        id: 15010,
        revision: 1,
        place: 1,
        seller: 9,
        price: 2,
        opens: DAY + 323,
        closes: DAY + 600,
        stock: 1,
    },
};

fn places() -> WorldMap<'static> {
    WorldMap::import(
        &[3, 1],
        &[],
        &ROADS,
        Scenario {
            population: 100,
            crisis: false,
        },
    )
    .unwrap()
}

fn pickup(offer: Offer) -> Alternative {
    Alternative {
        id: offer.id,
        revision: offer.revision,
        method: Method::Buy,
        place: offer.place,
        opens: offer.opens,
        closes: offer.closes,
        service: 1,
        price: offer.price,
        benefit: 1200,
        commitment: 0,
        effort: 0,
        risk: 0,
        known_method: true,
        known_means: true,
        access: true,
        reservation: None,
    }
}

fn op(id: u32, terms: Offer, action: Action<'_>) -> Operation<'_> {
    Operation {
        id,
        actor: 7,
        revision: terms.revision,
        action,
    }
}

impl Run<'_> {
    fn initial_price(&self, known: u32) -> Prices {
        let key = Key {
            actor: 7,
            product: LOAF.product,
            market: 1,
        };
        let rules = Rules {
            learning: 2500,
            minimum: 100,
        };
        let cents = known.checked_mul(100).unwrap();
        let origin = Signal::Origin {
            low: cents,
            high: cents,
        };
        let prior = Prices::new(key, rules)
            .advance(self.0, DAY + 323, origin, self.1)
            .unwrap();
        let seen = prior
            .advance(self.0, DAY + 324, Signal::Notice(LOAF), self.1)
            .unwrap();
        assert_eq!(seen.estimate(), Some(500));
        assert_eq!(seen.observation().unwrap().price, 2);
        seen
    }

    fn terms(&self, buyer: Account, known: u32) -> Prices {
        let seen = self.initial_price(known);
        let request = Order {
            listing: LOAF,
            buyer: Balance {
                account: buyer,
                frozen: 0,
            },
            limit: buyer.cash,
            urgency: 0,
            travel: u32::try_from(ROADS[0].seconds).unwrap(),
            cost: 1,
            policy: Policy::Adaptive,
        };
        let terms = seen
            .advance(self.0, DAY + 325, Signal::Bid(request), self.1)
            .unwrap();
        assert_eq!(terms.decision(), Decision::Agreed);
        assert_eq!((terms.bid(), terms.ask()), (4, 2));
        assert_eq!(terms.agreement().unwrap().price, 3);
        terms
    }

    fn plan(&self, map: WorldMap<'_>, buyer: Account, offer: Offer) -> Plan {
        let situation = Situation {
            objective: 15020,
            actor: buyer.actor,
            at: DAY + 326,
            place: 1,
            funds: buyer.cash,
            hunger: buyer.hunger,
        };
        let reaction = Mind::new(buyer.actor, [0; 10])
            .advance(self.0, situation.at, &[], self.1)
            .unwrap();
        let view = View {
            map,
            map_revision: 1,
            alternatives: &[pickup(offer)],
            reaction: &reaction,
            review_at: DAY + 601,
        };
        Goal::new(situation).plan(self.0, view, self.1).unwrap()
    }

    fn permission(
        &self,
        map: WorldMap<'_>,
        buyer: Account,
        offer: Offer,
    ) -> (Permit, Clock, Resolution) {
        let plan = self.plan(map, buyer, offer);
        let clock = Clock {
            now: plan.event().start,
            seed: 91,
            cursor: 0,
            events: vec![plan.event()],
        };
        let tick = self
            .0
            .advance_pages(&clock, (DAY + 327).into(), &[], self.1)
            .unwrap()
            .tick;
        let grant = tick.resolved[0];
        let observed = Observed {
            offer: pickup(offer),
            reservation: None,
            available: true,
            access: true,
        };
        let evidence = Evidence {
            map,
            observed: Some(observed),
            funds: buyer.cash,
            interrupted: false,
        };
        let Outcome::Authorized(permit) = plan.execute(self.0, grant, evidence, self.1).unwrap()
        else {
            panic!("missing service authorization")
        };
        (permit, tick.clock, grant)
    }

    fn reserve(&self, accounts: &[Account], offer: Offer, permit: &Permit) -> Ledger {
        let stock = Ledger::open(self.0, offer, accounts, self.1).unwrap();
        let action = Action::Reserve {
            permit,
            until: DAY + 450,
            terms: Terms::Cash,
        };
        let held = stock
            .advance(self.0, DAY + 328, &[op(HOLD, offer, action)], self.1)
            .unwrap();
        let buyer = held.balance(7).unwrap();
        assert_eq!((buyer.account.cash, buyer.frozen), (5, 3));
        assert_eq!(held.lot().reserved, 1);
        held
    }

    fn home(&self, map: WorldMap<'_>, mut clock: Clock) -> (Clock, Resolution) {
        let trip = self
            .0
            .route(map, [1, 3], (DAY + 392).into(), self.1)
            .unwrap();
        assert_eq!(trip.routes, [2]);
        assert_eq!(trip.arrival, u64::from(PAY));
        clock.events.push(trip.event(15392, 7));
        let tick = self
            .0
            .advance_pages(&clock, trip.arrival, &[], self.1)
            .unwrap()
            .tick;
        assert!(tick.resolved[0].granted);
        assert_eq!(tick.resolved[0].event, trip.event(15392, 7));
        (tick.clock, tick.resolved[0])
    }

    pub(super) fn purchase(&self, input: &Input) -> Purchase {
        let map = places();
        let buyer = Account {
            actor: 7,
            cash: input.cash,
            hunger: input.hunger,
        };
        let seller = Account {
            actor: 9,
            cash: input.seller,
            hunger: Need::default(),
        };
        let agreement = self.terms(buyer, input.price);
        let offer = agreement.agreement().unwrap();
        let (permit, clock, service) = self.permission(map, buyer, offer);
        let held = self.reserve(&[buyer, seller], offer, &permit);
        let (clock, trip) = self.home(map, clock);
        let pay = op(PAYMENT, offer, Action::Pay(HOLD));
        let ledger = held.advance(self.0, PAY, &[pay], self.1).unwrap();
        let signal = Signal::Payment {
            ledger: &ledger,
            receipt: PAYMENT,
        };
        let prices = agreement.advance(self.0, PAY, signal, self.1).unwrap();
        assert_eq!(prices.decision(), Decision::Realized);
        Purchase {
            ledger,
            prices,
            map,
            clock,
            prefix: [service, trip],
        }
    }
}
