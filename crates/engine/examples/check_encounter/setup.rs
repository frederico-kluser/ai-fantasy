//! A shortage leaves every cast member with a food goal. Only 17 knows a helper.
use super::*;

const PEOPLE: [u32; 7] = [17, 0, 9, 8, 7, 21, 99];

fn history() -> [Perception; 2] {
    let gain = Perception {
        id: 60,
        recipient: 17,
        source: Some(0),
        subject: 3,
        signal: Signal::Gain,
        importance: 6000,
        fidelity: 10000,
        at: NOW - 1,
    };
    [
        gain,
        Perception {
            id: 61,
            recipient: 9,
            source: None,
            signal: Signal::Threat,
            importance: 7000,
            ..gain
        },
    ]
}

impl Probe<'_> {
    pub(super) fn advance(
        &self,
        people: &[Resident],
        clock: &Clock,
        incoming: &[Perception],
    ) -> Vec<Resident> {
        let rows: Vec<_> = people.iter().map(|p| p.during(Activity::Wait)).collect();
        self.gpu
            .advance_residents(&rows, clock, incoming, self.width)
            .unwrap()
    }

    pub(super) fn next(&self, clock: &Clock, events: Vec<Event>) -> Tick {
        let branch = Clock {
            events,
            ..clock.clone()
        };
        self.gpu.advance_clock(&branch, NOW, self.width).unwrap()
    }

    pub(super) fn open(&self) -> (Tick, Vec<Resident>) {
        let origin = Clock {
            now: START,
            seed: 0,
            cursor: 0,
            events: vec![],
        };
        let before = self
            .gpu
            .advance_clock(&origin, NOW - 1, self.width)
            .unwrap();
        let mut start = PEOPLE.map(|id| Resident::new(id, START, Traits::default()));
        start[3] = Resident::new(
            8,
            START,
            Traits {
                trust: -5000,
                ..Traits::default()
            },
        );
        let mut waiting = self.advance(&start, &before.clock, &history());
        // Independent snapshots for a branch without the contact and one without hunger.
        waiting.push(Resident::new(17, START, Traits::default()));
        waiting.push(Resident::new(17, NOW, Traits::default()));
        let bids = vec![bid(65, 0, 1), bid(BID, 17, 2), bid(67, 99, u32::MAX)];
        let tick = self.next(&before.clock, bids);
        let present = self.advance(&waiting, &tick.clock, &[]);
        (tick, present)
    }

    pub(super) fn plans(&self, people: &[Resident]) -> Vec<MealPlan> {
        let homes = [Building {
            id: 4,
            place: 42,
            capacity: 100,
        }];
        let roads = [Route {
            id: 9,
            from: 77,
            to: 42,
            seconds: 30,
        }];
        let crisis = Scenario {
            population: 100,
            crisis: true,
        };
        let map = WorldMap::import(&[42, 77], &homes, &roads, crisis).unwrap();
        let supply = FoodSupply {
            place: 42,
            portions: 0,
        };
        let occupation = self.gpu.occupy(map, supply, self.width).unwrap();
        assert!(occupation.is_ready());
        let mut plans = Vec::new();
        for person in people {
            let place = if person.id() == 99 { 77 } else { 42 };
            let context = MealContext {
                map,
                occupation: &occupation,
                place,
            };
            plans.push(self.gpu.plan_meal(person, context, self.width).unwrap());
        }
        assert_eq!(plans[0].intent(), Intent::AskForFood { person: 0 });
        assert_eq!(plans[1].intent(), Intent::SeekFood);
        plans
    }
}
