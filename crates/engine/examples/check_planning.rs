//! Physical NPC-02 checks. The device resolves every cut, trip and intention.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    clock::Clock,
    planning::{Intent, MealContext, MealPlan},
    resident::{Activity, Emotion, Need, Perception, Resident, Signal, Traits},
    world_map::{Building, FoodSupply, Occupation, Route, RouteError, Scenario, WorldMap},
};

#[path = "check_planning/batch.rs"]
mod batch;
#[path = "check_planning/perspective.rs"]
mod perspective;

const START: u64 = 1 << 32;
const NOW: u64 = START + 6 * 3600;
const HOUSES: [Building; 2] = [
    Building {
        id: 8,
        place: 5,
        capacity: 8,
    },
    Building {
        id: 1,
        place: 5,
        capacity: 5,
    },
];
const SHORT: [Route; 3] = [road(1, 42, 5, 90), road(9, 42, 6, 10), road(0, 6, 5, 20)];
const LONG: [Route; 3] = [road(1, 42, 5, 2500), SHORT[1], road(0, 6, 5, 1490)];

const fn road(id: u32, from: u32, to: u32, seconds: u64) -> Route {
    Route {
        id,
        from,
        to,
        seconds,
    }
}

fn map(routes: &[Route], crisis: bool) -> WorldMap<'_> {
    let scenario = Scenario {
        population: 10,
        crisis,
    };
    WorldMap::import(&[42, 6, 5, 77], &HOUSES, routes, scenario).unwrap()
}

fn village(occupation: &Occupation) -> MealContext<'_> {
    MealContext {
        map: map(&SHORT, false),
        occupation,
        place: 42,
    }
}

fn founder(id: u32, sociability: i32) -> Resident {
    Resident::new(
        id,
        START,
        Traits {
            sociability,
            ..Traits::default()
        },
    )
}

struct Probe {
    gpu: LocalGpu,
    width: u32,
}

impl Probe {
    fn populate(&self, map: WorldMap<'_>, portions: u32) -> Occupation {
        let supply = FoodSupply { place: 5, portions };
        let result = self.gpu.occupy(map, supply, self.width).unwrap();
        assert!(result.is_ready());
        result
    }

    fn advance(&self, people: &[Resident], cut: &Clock, news: &[Perception]) -> Vec<Resident> {
        let rows: Vec<_> = people.iter().map(|p| p.during(Activity::Wait)).collect();
        self.gpu
            .advance_residents(&rows, cut, news, self.width)
            .unwrap()
    }

    fn choose(&self, person: &Resident, context: MealContext<'_>) -> MealPlan {
        self.gpu.plan_meal(person, context, self.width).unwrap()
    }

    fn check(&self) -> (MealPlan, MealPlan) {
        let original = self.populate(map(&SHORT, false), 10);
        let saved = original.clone();
        let context = village(&original);
        let start = Clock {
            now: START,
            cursor: 0,
            seed: 99,
            events: vec![],
        };
        let full = self.advance(&[founder(7, 0)], &start, &[]);
        assert_eq!(self.choose(&full[0], context).intent(), Intent::Wait);
        let now = self
            .gpu
            .advance_clock(&start, NOW, self.width)
            .unwrap()
            .clock;
        let people = [full[0].clone(), founder(8, 0), founder(10, 0)];
        let hungry = self.advance(&people, &now, &[]);
        let walk = self.choose(&hungry[0], context);
        assert_eq!(
            walk.hunger(),
            Need {
                points: 1500,
                remainder: 0
            }
        );
        assert_eq!((walk.actor(), walk.building(), walk.home()), (7, 8, 5));
        assert_eq!((walk.at(), walk.place()), (NOW, 42));
        assert!(walk.has_portion() && !walk.locked());
        let revised = self.travel(&walk, &now, &hungry, context);
        assert_eq!(original, saved);
        self.limits(context, &hungry);
        self.perspective(context, &now, &hungry[0]);
        batch::check(&self.gpu, self.width).unwrap();
        (walk, revised)
    }

    fn arrivals(&self, people: &[Resident], cut: &Clock) -> Vec<Resident> {
        let rows = [
            people[0].during(Activity::Work),
            people[1].during(Activity::Wait),
        ];
        self.gpu
            .advance_residents(&rows, cut, &[], self.width)
            .unwrap()
    }

    fn travel(
        &self,
        walk: &MealPlan,
        now: &Clock,
        hungry: &[Resident],
        ctx: MealContext<'_>,
    ) -> MealPlan {
        let width = self.width;
        assert_eq!(walk.intent(), Intent::WalkHome);
        let trip = walk.walk().unwrap();
        assert_eq!(trip.routes, [9, 0]);
        assert_eq!(trip.arrival, NOW + 30);
        let event = trip.event(12, walk.actor());
        let mut running = now.clone();
        running.events.push(event);
        let pause = self.gpu.advance_clock(&running, NOW + 29, width).unwrap();
        assert_eq!(pause.active, [12]);
        assert!(pause.resolved.is_empty());
        let end = self
            .gpu
            .advance_clock(&pause.clock, NOW + 30, width)
            .unwrap();
        assert_eq!(end.resolved.len(), 1);
        assert!(end.resolved[0].granted);
        assert_eq!(end.resolved[0].event, event);
        println!(
            "trip width={width} full=Wait hunger=1500 house=8 WalkHome=9,0 active=29 arrival=30"
        );
        let arrived = self.arrivals(hungry, &end.clock);
        assert_eq!(
            self.gpu.discover_locked(walk, &hungry[0], width),
            Err(RouteError::Refused(Refusal::Time))
        );
        self.door(walk, &arrived, ctx)
    }

    fn door(&self, walk: &MealPlan, arrived: &[Resident], ctx: MealContext<'_>) -> MealPlan {
        let width = self.width;
        let saved = walk.clone();
        let next = self.gpu.discover_locked(walk, &arrived[0], width).unwrap();
        assert_eq!(next.intent(), Intent::SeekFood);
        assert_eq!(next.place(), 5);
        assert_eq!(next.walk(), None);
        assert!(next.locked() && next.has_portion());
        assert_eq!(next.hunger(), arrived[0].body().hunger);
        assert_eq!(
            next.hunger(),
            Need {
                points: 1502,
                remainder: 300
            }
        );
        assert_eq!(
            self.gpu.discover_locked(&next, &arrived[0], width),
            Err(RouteError::Refused(Refusal::Conflict))
        );
        assert_eq!(
            self.gpu.discover_locked(walk, &arrived[1], width),
            Err(RouteError::Refused(Refusal::Denied))
        );
        let here = self.choose(&arrived[0], MealContext { place: 5, ..ctx });
        assert_eq!(here.intent(), Intent::EatAtHome);
        assert_eq!(here.hunger(), next.hunger());
        assert_eq!(
            self.gpu.discover_locked(&here, &arrived[0], width).unwrap(),
            next
        );
        assert_eq!(walk, &saved);
        println!(
            "door width={width} open=EatAtHome locked=SeekFood hunger=1502+300/3600 unchanged=true"
        );
        next
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut probe = Probe { gpu, width: 64 };
    let mut baseline = None;
    for width in [64, 128, 256] {
        probe.width = width;
        let result = probe.check();
        assert_eq!(baseline.get_or_insert_with(|| result.clone()), &result);
    }
}
