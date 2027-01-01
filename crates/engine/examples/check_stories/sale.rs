//! A single loan established through authorization, bilateral acceptance and pickup.
use super::*;
use hermeneutic_core::{
    appraisal::Mind,
    clock::{Clock, Event, Resolution},
    goals::{
        Alternative, Evidence as Check, Goal, Method, Observed, Outcome, Permit, Situation, View,
    },
    loans::{Action, Command, Delivery, Opening},
    pickup::{Account, Action as Buy, Ledger, Offer, Operation},
    resident::Need,
    trade::Terms,
    turns::Will,
};

const ITEM: Offer = Offer {
    id: 10,
    revision: 3,
    price: 5,
    place: 1,
    seller: 9,
    opens: 10,
    closes: 700,
    stock: 1,
};
const HUNGER: Need = Need {
    points: 8000,
    remainder: 17,
};
fn lot() -> Alternative {
    Alternative {
        id: ITEM.id,
        revision: ITEM.revision,
        method: Method::Buy,
        place: ITEM.place,
        opens: ITEM.opens,
        closes: ITEM.closes,
        service: 1,
        price: ITEM.price,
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
fn buy(id: u32, action: Buy<'_>) -> Operation<'_> {
    Operation {
        id,
        actor: 7,
        revision: 3,
        action,
    }
}

impl Run<'_> {
    fn grant(&self, event: Event) -> Resolution {
        let clock = Clock {
            seed: 91,
            now: event.start,
            cursor: 0,
            events: vec![event],
        };
        self.0
            .advance_pages(&clock, event.due, &[], self.1)
            .unwrap()
            .tick
            .resolved[0]
    }
    fn approval(&self) -> Permit {
        let actor = Situation {
            objective: 101,
            actor: 7,
            place: 1,
            at: 40,
            funds: 5,
            hunger: HUNGER,
        };
        let reaction = Mind::new(7, [0; 10])
            .advance(self.0, 40, &[], self.1)
            .unwrap();
        let view = View {
            map: events::map(),
            map_revision: 1,
            alternatives: &[lot()],
            reaction: &reaction,
            review_at: 750,
        };
        let plan = Goal::new(actor).plan(self.0, view, self.1).unwrap();
        let observed = Observed {
            offer: lot(),
            reservation: None,
            available: true,
            access: true,
        };
        let facts = Check {
            map: events::map(),
            funds: 5,
            interrupted: false,
            observed: Some(observed),
        };
        let approval = plan
            .execute(self.0, self.grant(plan.event()), facts, self.1)
            .unwrap();
        let Outcome::Authorized(permit) = approval else {
            panic!("purchase not granted")
        };
        permit
    }
    fn order(&self, ledger: &Ledger, permit: &Permit) -> Delivery {
        let terms = Terms::Credit { due: 300 };
        let reserve = buy(
            30,
            Buy::Reserve {
                permit,
                until: 120,
                terms,
            },
        );
        let held = ledger.advance(self.0, 110, &[reserve], self.1).unwrap();
        let paid = held
            .advance(self.0, 111, &[buy(31, Buy::Pay(30))], self.1)
            .unwrap();
        let event = paid.receipt(30).unwrap().claim.unwrap().pending.unwrap();
        let grant = self.grant(event);
        let collect = buy(
            32,
            Buy::Collect {
                order: 30,
                grant,
                place: 1,
                access: true,
            },
        );
        let ledger = paid.advance(self.0, 112, &[collect], self.1).unwrap();
        Delivery {
            ledger,
            order: 30,
            collection: 32,
        }
    }
    pub(super) fn sale(&self) -> Contract {
        let people = [(7, 5), (9, 10), (8, 5)].map(|(actor, cash)| Account {
            actor,
            cash,
            hunger: HUNGER,
        });
        let ledger = Ledger::open(self.0, ITEM, &people, self.1).unwrap();
        let permit = self.approval();
        let (mut c, _) = self.ask(90, 300);
        let mut wills = [7, 9].map(Will::idle);
        wills[1].resources = 10;
        let line = c.advance(self.0, events::room(), &wills, self.1).unwrap();
        let agreement = line.agreement().unwrap();
        let open = Opening {
            ledger: &ledger,
            employer: 8,
        };
        let mut loan = Contract::promise(self.0, agreement, open, self.1).unwrap();
        loan.deliver(self.0, self.order(&ledger, &permit), self.1)
            .unwrap();
        let payment = |id, at, action| Command {
            id,
            at,
            revision: id,
            actor: 7,
            action,
        };
        loan.post(self.0, payment(1, 180, Action::Pay(2)), self.1)
            .unwrap();
        loan.post(self.0, payment(2, 301, Action::Review), self.1)
            .unwrap();
        loan.post(self.0, payment(3, 350, Action::Pay(3)), self.1)
            .unwrap();
        assert_eq!(loan.state().paid_at, Some(350));
        loan
    }
}
