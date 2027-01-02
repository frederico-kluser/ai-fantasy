//! Meet the same seller in the same village, both inside and outside the active site.
use super::*;

fn service<'a>(
    village: &'a AuthoredVillage<'a>,
    clock: &'a Clock,
    ledger: &'a Ledger,
) -> Service<'a> {
    let visit = Visit {
        actor: 7,
        post: 20,
        order: 30,
        seconds: 3,
        access: true,
        shown: true,
        closure: None,
        clock,
        ledger,
    };
    Service {
        key: ActionKey {
            branch: 7,
            revision: 1,
            id: 30,
        },
        village,
        visit,
    }
}

fn passage(game: &mut Client<'_, '_>, visible: bool) {
    assert_eq!(game.capabilities().service, Some(MEAL));
    assert_eq!(game.since(None), Ok(None));
    assert_eq!(game.now(), 10);
    let confirmation = game.request(MEAL).unwrap().clone();
    assert_eq!(game.now(), 34);
    let first = game.since(None).unwrap().unwrap();
    assert_eq!(
        (first.notice.kind, first.notice.at, first.notice.place),
        (Kind::Departure, 10, 3)
    );
    let next = game.since(Some(first.cursor)).unwrap().unwrap();
    if visible {
        let travel = first.notice.route.as_ref().unwrap();
        assert_eq!(
            (travel.destination, travel.duration, travel.deadline),
            (11, 10, 20)
        );
        assert_eq!(travel.edges, [1, 2]);
        assert_eq!(
            (next.notice.kind, next.notice.place, next.notice.at),
            (Kind::Arrival, 11, 20)
        );
        assert_eq!(game.since(Some(next.cursor)), Ok(Some(&confirmation)));
    } else {
        assert!(first.notice.route.is_none());
        assert_eq!(next, &confirmation);
    }
    let n = &confirmation.notice;
    assert_eq!(
        (n.kind, n.at, n.place, n.cause),
        (Kind::Return, 34, 3, Some(Cause::Delivered))
    );
    assert_eq!(game.since(Some(confirmation.cursor)), Ok(None));
    assert_eq!(game.capabilities().service, None);
}

impl Probe<'_> {
    fn stock(&self) -> Ledger {
        let offer = Offer {
            id: 40,
            revision: 3,
            place: 11,
            price: 2,
            opens: 22,
            closes: 30,
            stock: 1,
            seller: 5,
        };
        let account = |actor, cash| Account {
            actor,
            cash,
            hunger: Need {
                points: 8000,
                remainder: 17,
            },
        };
        let initial =
            Ledger::open(self.0, offer, &[account(7, 5), account(5, 10)], self.1).unwrap();
        initial.advance(self.0, 10, &[], self.1).unwrap()
    }

    pub(super) fn service(&self) {
        let village = map::village(true);
        let clock = Clock {
            now: 10,
            seed: 91,
            cursor: 0,
            events: vec![],
        };
        let ledger = self.stock();
        let open = |active| {
            let scope = Audience {
                focus: Focus { player: 3, active },
                ..PRESENT
            };
            Session::market(self.0, service(&village, &clock, &ledger), scope, self.1).unwrap()
        };
        let mut hidden = open(None);
        let mut visible = open(Some(11));
        assert_eq!(
            hidden.connect().request(99),
            Err(SocietyError::Refused(Refusal::Unknown))
        );
        assert!(hidden.delivery().is_none());
        passage(&mut hidden.connect(), false);
        assert_eq!(
            hidden.connect().request(MEAL),
            Err(SocietyError::Refused(Refusal::Duplicate))
        );
        passage(&mut visible.connect(), true);
        assert!(hidden.delivery() == visible.delivery());
        let result = hidden.delivery().unwrap();
        assert_eq!(result.ledger.lot().carried, 1);
        assert_eq!(result.ledger.receipts().len(), 3);
        assert_eq!(result.ledger.balance(7).unwrap().account.cash, 3);
        assert_eq!(result.ledger.balance(5).unwrap().account.cash, 12);
        assert_eq!(ledger.lot().free, 1);
    }
}
