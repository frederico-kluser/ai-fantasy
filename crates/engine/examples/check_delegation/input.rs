//! Prepare the shared paid cut on the device.
use super::*;

const FOOD: Need = Need {
    points: 8000,
    remainder: 17,
};
const SHOP: Offer = Offer {
    id: 10,
    revision: 3,
    place: 1,
    seller: 9,
    price: 2,
    opens: 10,
    closes: 700,
    stock: 2,
};

fn map() -> WorldMap<'static> {
    const ROADS: [Route; 1] = [Route {
        id: 3,
        from: 3,
        to: 1,
        seconds: 8,
    }];
    WorldMap::import(
        &[3, 1],
        &[],
        &ROADS,
        Scenario {
            population: 10,
            crisis: false,
        },
    )
    .unwrap()
}

pub(super) fn event(id: u64, actor: u32, due: u64) -> Event {
    Event {
        id,
        actor,
        phase: 0,
        resource: 0,
        priority: 0,
        start: 111,
        due,
    }
}

pub(super) fn agenda() -> Clock {
    Clock {
        now: 111,
        cursor: 9,
        seed: 91,
        events: vec![event(102, 5, 124), event(101, 5, 115), event(103, 7, 170)],
    }
}

pub(super) fn origin<'a>(ledger: &'a Ledger, clock: &'a Clock) -> Origin<'a> {
    let pass = Reservation {
        id: 10,
        actor: 7,
        offer: 10,
        until: 123,
    };
    Origin {
        key: KEY,
        order: 30,
        operation: 40,
        objective: 601,
        from: 3,
        map: map(),
        pass: Some(pass),
        control: Control::Delegated,
        ledger,
        clock,
    }
}

fn reserve(id: u32, p: &Permit) -> Operation<'_> {
    Operation {
        id,
        actor: p.proposal().actor,
        revision: 3,
        action: Action::Reserve {
            permit: p,
            until: 120,
            terms: Terms::Cash,
        },
    }
}

fn proposal() -> Alternative {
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

impl Probe<'_> {
    fn permit(&self, actor: u32, at: u32) -> Permit {
        let reaction = Mind::new(actor, [0; 10])
            .advance(self.0, at, &[], self.1)
            .unwrap();
        let situation = Situation {
            actor,
            objective: actor,
            at,
            place: 1,
            funds: 5,
            hunger: FOOD,
        };
        let view = View {
            map: map(),
            map_revision: 1,
            alternatives: &[proposal()],
            reaction: &reaction,
            review_at: 750,
        };
        let plan = Goal::new(situation).plan(self.0, view, self.1).unwrap();
        let clock = Clock {
            now: at.into(),
            cursor: 0,
            seed: 91,
            events: vec![plan.event()],
        };
        let cut = self
            .0
            .advance_pages(&clock, plan.event().due, &[], self.1)
            .unwrap();
        let resolution = cut.tick.resolved[0];
        self.authorize(plan, resolution)
    }

    fn authorize(
        &self,
        plan: hermeneutic_core::goals::Plan,
        grant: hermeneutic_core::clock::Resolution,
    ) -> Permit {
        let observed = Observed {
            offer: proposal(),
            reservation: None,
            available: true,
            access: true,
        };
        let evidence = Evidence {
            map: map(),
            interrupted: false,
            funds: 5,
            observed: Some(observed),
        };
        let Outcome::Authorized(p) = plan.execute(self.0, grant, evidence, self.1).unwrap() else {
            panic!("permit")
        };
        p
    }

    pub(super) fn paid(&self) -> Ledger {
        let a = self.permit(7, 100);
        let b = self.permit(8, 102);
        let account = |actor, cash| Account {
            actor,
            cash,
            hunger: FOOD,
        };
        let people = [account(7, 5), account(8, 5), account(9, 10)];
        let start = Ledger::open(self.0, SHOP, &people, self.1).unwrap();
        let held = start
            .advance(self.0, 110, &[reserve(30, &a), reserve(31, &b)], self.1)
            .unwrap();
        let payment = Operation {
            id: 32,
            actor: 7,
            revision: 3,
            action: Action::Pay(30),
        };
        held.advance(self.0, 111, &[payment], self.1).unwrap()
    }
}
