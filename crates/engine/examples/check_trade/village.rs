//! Generate the actual work shift, individual intentions and competing bids.
use super::*;
use hermeneutic_core::{
    clock::{Event, Resolution},
    production::{Production, Shift, WORK_PHASE},
    resident::Traits,
    trade::sale_slot,
    world_map::{Building, FoodSupply, Scenario, WorldMap},
};

fn map() -> WorldMap<'static> {
    let scenario = Scenario {
        population: 100,
        crisis: true,
    };
    WorldMap::import(
        &[42],
        &[Building {
            id: 1,
            place: 42,
            capacity: 100,
        }],
        &[],
        scenario,
    )
    .unwrap()
}

fn work(id: u64, start: u64) -> Event {
    Event {
        id,
        actor: 7,
        phase: WORK_PHASE,
        resource: 42,
        priority: 1,
        start,
        due: start + 120,
    }
}

fn bid(id: u64, actor: u32) -> Event {
    let (phase, resource) = sale_slot(42);
    Event {
        id,
        actor,
        phase,
        resource,
        priority: 1,
        start: NOW,
        due: NOW,
    }
}

impl Probe<'_> {
    pub(super) fn advance(&self, clock: &Clock, until: u64) -> Clock {
        self.gpu
            .advance_clock(clock, until, self.width)
            .unwrap()
            .clock
    }

    pub(super) fn update(
        &self,
        people: &[Resident; 2],
        clock: &Clock,
        activity: Activity,
    ) -> [Resident; 2] {
        let rows = [people[0].during(activity), people[1].during(Activity::Wait)];
        self.gpu
            .advance_residents(&rows, clock, &[], self.width)
            .unwrap()
            .try_into()
            .unwrap()
    }

    pub(super) fn plans(&self, people: &[Resident; 2], o: &Occupation) -> [MealPlan; 2] {
        let context = MealContext {
            map: map(),
            occupation: o,
            place: 42,
        };
        people
            .each_ref()
            .map(|p| self.gpu.plan_meal(p, context, self.width).unwrap())
    }

    fn produce(&self, shop: Workshop, worker: Worker, work: Resolution) -> Production {
        let shift = Shift {
            revision: shop.revision,
            worker,
            work,
            seconds_per_portion: 120,
            inputs_per_portion: 3,
            wage_per_second: 2,
        };
        let done = self
            .gpu
            .produce(shop, shift, work.event.due, self.width)
            .unwrap();
        assert_eq!((done.produced, done.consumed, done.paid), (1, 3, 240));
        done
    }

    fn station(&self) -> (Occupation, Workshop) {
        let food = FoodSupply {
            place: 42,
            portions: 7,
        };
        let village = self.gpu.occupy(map(), food, self.width).unwrap();
        assert!(village.is_ready());
        assert_eq!(
            (village.distributed, village.remaining, village.shortage),
            (7, 0, 93)
        );
        let shop = Workshop {
            revision: 3,
            closed_at: 0,
            food: FoodSupply {
                portions: village.remaining,
                ..food
            },
            inputs: 6,
            cash: 500,
        };
        (village, shop)
    }

    pub(super) fn open(&self) -> Market {
        let (village, shop) = self.station();
        let clock = Clock {
            now: 0,
            seed: 91,
            cursor: 0,
            events: vec![work(11, NOW - 121)],
        };
        let start = self.advance(&clock, NOW - 121);
        let founders = [7, 8].map(|id| Resident::new(id, 0, Traits::default()));
        let rested = self.update(&founders, &start, Activity::Wait);
        let tick = self.gpu.advance_clock(&start, NOW - 1, self.width).unwrap();
        let worked = self.update(&rested, &tick.clock, Activity::Work);
        let done = self.produce(shop, Worker { id: 7, cash: 10 }, tick.resolved[0]);
        assert_eq!((done.workshop.food.portions, done.workshop.inputs), (1, 3));
        assert_eq!((done.workshop.cash, done.worker.cash), (260, 250));
        let clock = self.advance(&tick.clock, NOW);
        let people = self.update(&worked, &clock, Activity::Wait);
        let plans = self.plans(&people, &village);
        assert_eq!(plans.each_ref().map(|p| p.intent()), [Intent::SeekFood; 2]);
        assert_eq!(plans.each_ref().map(|p| p.hunger()), [need(1500, 0); 2]);
        Market {
            village,
            shop: done.workshop,
            buyer: done.worker,
            clock,
            people,
            plans,
        }
    }

    pub(super) fn contest(&self, clock: &Clock) -> (Clock, [Resolution; 2]) {
        let run = |events| {
            let bids = Clock {
                events,
                ..clock.clone()
            };
            self.gpu.advance_clock(&bids, NOW, self.width).unwrap()
        };
        let a = bid(12, 7);
        let b = bid(13, 8);
        let tick = run(vec![b, a]);
        assert_eq!(tick, run(vec![a, b]));
        let [won, lost]: [Resolution; 2] = tick.resolved.try_into().unwrap();
        assert!(won.granted && !lost.granted);
        assert_eq!((won.event, lost.event, tick.clock.cursor), (a, b, 3));
        (tick.clock, [won, lost])
    }

    pub(super) fn earn(&self, clock: Clock, people: &[Resident; 2], debt: Trade) -> (Clock, Trade) {
        let shift = Clock {
            events: vec![work(14, clock.now)],
            ..clock
        };
        let tick = self.gpu.advance_clock(&shift, DUE, self.width).unwrap();
        let worked = self.update(people, &tick.clock, Activity::Work);
        assert_eq!(worked[0].body().hunger, need(308, 1450));
        let done = self.produce(debt.workshop, debt.buyer, tick.resolved[0]);
        assert_eq!((done.workshop.cash, done.worker.cash), (20, 490));
        let now = self.advance(&tick.clock, DUE + 9);
        assert_eq!(now.cursor, 4);
        (
            now,
            Trade {
                workshop: done.workshop,
                buyer: done.worker,
                ..debt
            },
        )
    }
}
