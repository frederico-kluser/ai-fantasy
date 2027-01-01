//! Authorize the objective and collect the same loaf as agreed in speech.
use super::*;
use hermeneutic_core::{
    appraisal::Mind,
    goals::{Alternative, Evidence, Goal, Method, Observed, Outcome, Permit, Situation, View},
    loans::{Delivery, Opening},
    pickup::{Account, Action as Buy, Ledger, Offer, Operation},
    resident::Need,
    trade::Terms,
};
use proof::Purchase;

const OFFER: Offer = Offer {
    id: 10,
    revision: 3,
    price: 5,
    place: 1,
    seller: 9,
    opens: SALE + 10,
    closes: SALE + 700,
    stock: 1,
};
const NEED: Need = Need {
    points: 3600,
    remainder: 17,
};

fn meal() -> Alternative {
    Alternative {
        id: OFFER.id,
        revision: OFFER.revision,
        method: Method::Buy,
        place: OFFER.place,
        opens: OFFER.opens,
        closes: OFFER.closes,
        service: 1,
        price: OFFER.price,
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

fn op(id: u32, action: Buy<'_>) -> Operation<'_> {
    Operation {
        id,
        actor: 7,
        revision: OFFER.revision,
        action,
    }
}

// The ledger owns only Ana's purchase need. The other accounts supply cash,
// and have no consumption commands or transferable need state.
fn customers() -> [Account; 3] {
    let mut accounts = [(7, 5), (9, 10), (8, 5)].map(|(actor, cash)| Account {
        actor,
        cash,
        hunger: Need::default(),
    });
    accounts[0].hunger = NEED;
    accounts
}

impl Run<'_> {
    fn authorize(&self, buyer: Account, proof_log: &mut Purchase) -> Permit {
        let actor = Situation {
            objective: 101,
            actor: buyer.actor,
            place: 1,
            at: SALE + 40,
            funds: buyer.cash,
            hunger: buyer.hunger,
        };
        let reaction = Mind::new(7, [0; 10])
            .advance(self.gpu, actor.at, &[], self.width)
            .unwrap();
        let view = View {
            map: map(),
            map_revision: 1,
            alternatives: &[meal()],
            reaction: &reaction,
            review_at: SALE + 750,
        };
        let plan = Goal::new(actor).plan(self.gpu, view, self.width).unwrap();
        let observed = Observed {
            offer: meal(),
            reservation: None,
            available: true,
            access: true,
        };
        let proof = Evidence {
            map: map(),
            funds: buyer.cash,
            interrupted: false,
            observed: Some(observed),
        };
        let grant = proof_log.grant(self, plan.event());
        let Outcome::Authorized(permit) = plan.execute(self.gpu, grant, proof, self.width).unwrap()
        else {
            panic!("meal request did not reach service");
        };
        permit
    }

    fn pickup(&self, source: &Ledger, permit: &Permit, proof: &mut Purchase) -> Delivery {
        let hold = op(
            30,
            Buy::Reserve {
                permit,
                until: SALE + 120,
                terms: Terms::Credit { due: DUE.into() },
            },
        );
        let held = source
            .advance(self.gpu, SALE + 110, &[hold], self.width)
            .unwrap();
        let pay = op(31, Buy::Pay(30));
        let paid = held
            .advance(self.gpu, SALE + 111, &[pay], self.width)
            .unwrap();
        let event = paid.receipt(30).unwrap().claim.unwrap().pending.unwrap();
        let grant = proof.grant(self, event);
        let take = op(
            32,
            Buy::Collect {
                order: 30,
                grant,
                place: 1,
                access: true,
            },
        );
        let ledger = paid
            .advance(self.gpu, SALE + 112, &[take], self.width)
            .unwrap();
        assert_eq!(ledger.balance(7).unwrap().account.hunger, NEED);
        Delivery {
            ledger,
            order: 30,
            collection: 32,
        }
    }

    pub(super) fn purchase(&self) -> (Contract, Vec<u8>) {
        let mut proof = Purchase::start();
        let people = customers();
        let ledger = Ledger::open(self.gpu, OFFER, &people, self.width).unwrap();
        let permit = self.authorize(people[0], &mut proof);
        let agreement = self.agreement(&mut proof.archive);
        let opening = Opening {
            ledger: &ledger,
            employer: 8,
        };
        let mut loan = Contract::promise(self.gpu, agreement, opening, self.width).unwrap();
        let delivery = self.pickup(&ledger, &permit, &mut proof);
        let lot = delivery.ledger.lot();
        assert_eq!(
            (
                lot.free,
                lot.reserved,
                lot.custody,
                lot.carried,
                lot.consumed
            ),
            (0, 0, 0, 1, 0)
        );
        record(&mut proof.archive, &delivery.ledger.save());
        let state = loan.deliver(self.gpu, delivery, self.width).unwrap();
        assert_eq!(loan.acceptance(), agreement.acceptance());
        assert_eq!(loan.sale(), Some((30, 32)));
        assert_eq!(state.delivered_at, Some(SALE + 112));
        assert_eq!((state.debt, state.right, state.due), (5, 5, DUE));
        assert_eq!(
            (state.debtor_cash, state.payroll, state.creditor_cash),
            (5, 5, 10)
        );
        record(&mut proof.archive, &loan.save());
        (loan, proof.archive)
    }
}
