//! Clock-resolved speech, sale, occupancy and independent reader plans.
use super::*;
use hermeneutic_core::{
    clock::{Event, Tick},
    encounter::{Meeting, Outcome, Participant},
    planning::{Intent, MealContext},
    production::{Worker, Workshop},
    resident::{Activity, Perception, Traits},
    scene::dialogue::Hearing,
    trade::{Order, Terms, sale_slot},
    world_map::{Building, FoodSupply, Occupation, Route, Scenario, WorldMap},
};

const MEETING: Meeting = Meeting {
    origin: 0,
    fact: 91,
    place: 42,
    food: 3,
    speech_phase: 1,
    interrupt_phase: 8,
};

fn map() -> WorldMap<'static> {
    let scenario = Scenario {
        population: 100,
        crisis: true,
    };
    WorldMap::import(
        &[42, 77],
        &[Building {
            id: 4,
            place: 42,
            capacity: 100,
        }],
        &[
            Route {
                id: 9,
                from: 77,
                to: 42,
                seconds: 30,
            },
            Route {
                id: 10,
                from: 42,
                to: 77,
                seconds: 30,
            },
        ],
        scenario,
    )
    .unwrap()
}

fn agenda(actor: u32) -> Clock {
    let question = Event {
        id: 11,
        actor,
        phase: MEETING.speech_phase,
        resource: 0,
        priority: 1,
        start: NOW,
        due: NOW,
    };
    let (phase, resource) = sale_slot(42);
    let bid = Event {
        id: 12,
        actor: 7,
        phase,
        resource,
        ..question
    };
    Clock {
        now: 0,
        seed: 91,
        cursor: 0,
        events: vec![bid, question],
    }
}

fn verify(ask: &Encounter) {
    let Outcome::Spoken { event, speech } = ask.outcome() else {
        panic!("expected a public question")
    };
    assert_eq!(
        (event, ask.person(speech.author), speech.act),
        (11, Some(7), Act::Ask)
    );
    let channel = |id| ask.witness(id).unwrap().hearing;
    assert!(matches!(channel(8), Hearing::Direct { .. }));
    assert!(matches!(channel(9), Hearing::Fragment { .. }));
    assert_eq!(channel(10), Hearing::Absent);
}

impl Probe<'_> {
    pub(super) fn advance(
        &self,
        people: &[Resident],
        clock: &Clock,
        copies: &[Perception],
    ) -> Vec<Resident> {
        let rows: Vec<_> = people.iter().map(|p| p.during(Activity::Wait)).collect();
        self.gpu
            .advance_residents(&rows, clock, copies, self.width)
            .unwrap()
    }

    fn plan(&self, p: &Resident, village: &Occupation, place: u32) -> MealPlan {
        let context = MealContext {
            map: map(),
            occupation: village,
            place,
        };
        self.gpu.plan_meal(p, context, self.width).unwrap()
    }

    fn talk(&self, tick: &Tick, people: &[Resident], plans: &[MealPlan]) -> Encounter {
        let cast: Vec<_> = people
            .iter()
            .zip(plans)
            .zip([0, 1, 4, 5])
            .map(|((person, plan), position)| Participant {
                person,
                plan,
                position,
            })
            .collect();
        self.gpu
            .encounter(tick, MEETING, &cast, self.width)
            .unwrap()
    }

    fn sales(&self, tick: &Tick, plan: &MealPlan) -> (Trade, Sale) {
        assert_eq!(plan.intent(), Intent::SeekFood);
        let shop = Workshop {
            revision: 4,
            closed_at: NOW - 1,
            food: FoodSupply {
                place: 42,
                portions: 1,
            },
            inputs: 0,
            cash: 260,
        };
        let order = Order {
            revision: shop.revision,
            buyer: Worker { id: 7, cash: 250 },
            plan,
            bid: tick.resolved[1],
            price: 10,
            terms: Terms::Credit { due: DUE },
        };
        let credit = self.gpu.buy(shop, order, self.width).unwrap();
        let cash = Order {
            terms: Terms::Cash,
            ..order
        };
        let paid = self.gpu.buy(shop, cash, self.width).unwrap();
        (credit, paid.sale)
    }

    pub(super) fn open(&self) -> Market {
        let stock = FoodSupply {
            place: 42,
            portions: 0,
        };
        let village = self.gpu.occupy(map(), stock, self.width).unwrap();
        assert!(village.is_ready());
        let next = |clock: &Clock, at| self.gpu.advance_clock(clock, at, self.width).unwrap();
        let tick = next(&agenda(7), NOW);
        let founders = [7, 8, 9, 10].map(|id| Resident::new(id, 0, Traits::default()));
        let cast = self.advance(&founders, &tick.clock, &[]);
        let plan = |person: &Resident| self.plan(person, &village, 42);
        let initial: Vec<_> = cast.iter().map(plan).collect();
        let ask = self.talk(&tick, &cast, &initial);
        verify(&ask);
        let other = self.talk(&next(&agenda(9), NOW), &cast, &initial);
        let (credit, cash) = self.sales(&tick, &initial[0]);
        let deadline = next(&tick.clock, DUE).clock;
        let waiting = self.advance(&cast, &deadline, &[]);
        let due = plan(&waiting[1]);
        let clock = next(&deadline, DUE + 1).clock;
        let people = self.advance(&waiting, &clock, &[]);
        let plans = [1, 2, 3].map(|i| plan(&people[i]));
        let away = self.plan(&people[1], &village, 77);
        Market {
            credit,
            cash,
            ask,
            other,
            due,
            clock,
            people,
            plans,
            away,
        }
    }
}
