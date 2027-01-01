//! UNI-01 public API. Run only through the supervised Metal plan.
use hermeneutic_core::{
    LocalGpu, Refusal,
    production::Worker,
    society::Program,
    world_map::{FoodSupply, Readiness, Route, Scenario, authored::*},
};
use std::num::NonZeroU32;

const FIXED: Premise = Premise {
    id: 7,
    place: 42,
    capacity: Some(2),
    usage: Use::Home { fill: false },
};
const HOMES: [Premise; 4] = [
    FIXED,
    Premise {
        id: 2,
        place: 0,
        capacity: Some(200),
        usage: Use::Market,
    },
    Premise {
        id: 9,
        place: 0,
        capacity: Some(200),
        usage: Use::Workshop,
    },
    Premise {
        id: 8,
        place: 0,
        capacity: Some(70),
        usage: Use::Home { fill: true },
    },
];
const LOT: Plot = Plot {
    id: 7,
    place: 0,
    capacity: Some(28),
};
const START: Scenario = Scenario {
    population: 100,
    crisis: true,
};

fn source() -> Layout<'static> {
    Layout {
        centimetres_per_unit: NonZeroU32::new(100).unwrap(),
        sites: &[
            Site {
                id: 42,
                x: -7,
                y: 99,
            },
            Site { id: 0, x: 4, y: 3 },
        ],
        premises: &HOMES,
        plots: &[LOT],
        routes: &[
            Route {
                id: 41,
                from: 0,
                to: 42,
                seconds: 45,
            },
            Route {
                id: 5,
                from: 42,
                to: 0,
                seconds: 4_294_967_300,
            },
        ],
    }
}

fn founders() -> Initial<'static> {
    Initial {
        people: &[
            Founder {
                account: Worker { id: 90, cash: 35 },
                home: 7,
            },
            Founder {
                account: Worker { id: 0, cash: 4 },
                home: 7,
            },
        ],
        posts: &[
            Post {
                id: 5,
                building: 9,
                role: 1,
                holder: Some(90),
            },
            Post {
                id: 8,
                building: 2,
                role: 2,
                holder: None,
            },
        ],
        bonds: &[Bond {
            id: 8,
            kind: 2,
            from: 0,
            to: 90,
        }],
        assets: &[Asset {
            id: 9,
            kind: 1,
            owner: 90,
            quantity: NonZeroU32::MIN,
        }],
    }
}

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Trial<'_> {
    fn run<'a>(
        &self,
        layout: Layout<'a>,
        scenario: Scenario,
        portions: u32,
    ) -> Result<Settlement<'a>, SettlementError> {
        let village = AuthoredVillage::import(layout, founders(), scenario).unwrap();
        let result = village.populate(self.gpu, FoodSupply { place: 0, portions }, self.width);
        assert_eq!(village.layout(), layout);
        assert_eq!(village.initial(), founders());
        assert_eq!(village.map().routes(), layout.routes);
        assert_eq!(village.map().scenario(), scenario);
        result
    }

    fn settlements(&self) {
        let crisis = self.run(source(), START, 60).unwrap();
        assert_eq!(crisis.readiness, Readiness::Crisis);
        assert_eq!(
            (crisis.distributed, crisis.remaining, crisis.shortage),
            (60, 0, 40)
        );
        check_people(&crisis);
        let normal = self
            .run(
                source(),
                Scenario {
                    crisis: false,
                    ..START
                },
                110,
            )
            .unwrap();
        assert_eq!(normal.readiness, Readiness::Ready);
        assert_eq!(
            (normal.distributed, normal.remaining, normal.shortage),
            (100, 10, 0)
        );
        assert!(normal.people.iter().all(|p| p.allocated));
        let mut reverse = HOMES;
        reverse.reverse();
        let other = Layout {
            premises: &reverse,
            ..source()
        };
        assert_eq!(self.run(other, START, 60).unwrap(), crisis);
    }

    fn bounds(&self) {
        let full = Layout {
            plots: &[Plot {
                capacity: Some(56),
                ..LOT
            }],
            ..source()
        };
        let result = self
            .run(
                full,
                Scenario {
                    population: 128,
                    ..START
                },
                0,
            )
            .unwrap();
        assert_eq!((result.people.len(), result.shortage), (128, 128));
        let fixed = self
            .run(
                source(),
                Scenario {
                    population: 2,
                    ..START
                },
                1,
            )
            .unwrap();
        assert_eq!(fixed.holders, [Some(90), None]);
    }

    fn housing(&self) {
        use SettlementError::Incompatible;
        let small = Layout {
            plots: &[Plot {
                capacity: Some(27),
                ..LOT
            }],
            ..source()
        };
        let shortage = Incompatible(Readiness::Housing { missing: 1 });
        assert_eq!(self.run(small, START, 60), Err(shortage));
        let isolated = Layout {
            routes: &source().routes[..1],
            ..source()
        };
        assert_eq!(
            self.run(isolated, START, 60),
            Err(Incompatible(Readiness::Access { missing: 2 }))
        );
        let mut jammed = HOMES;
        jammed[0].capacity = Some(1);
        let crowded = Layout {
            premises: &jammed,
            ..source()
        };
        assert_eq!(self.run(crowded, START, 60), Err(shortage));
    }

    fn refusals(&self) {
        use SettlementError::{ExcessFounders, Incompatible};
        let normal = Scenario {
            crisis: false,
            ..START
        };
        assert_eq!(
            self.run(source(), normal, 60),
            Err(Incompatible(Readiness::Food))
        );
        assert_eq!(
            self.run(source(), START, 100),
            Err(Incompatible(Readiness::NoCrisis))
        );
        let single = Scenario {
            population: 1,
            ..START
        };
        assert_eq!(self.run(source(), single, 1), Err(ExcessFounders(1)));
    }

    fn isolated_rows(&self) {
        // One resident, one house, one portion. The neighbors fail independently.
        let row = vec![1, 0, 1, 0, 1, 0, 1, 0, 0, 1, 7, 0, 1];
        let mut rows = vec![row; 7];
        rows[1].pop();
        rows[2][0] = 129;
        rows[3][11] = 1;
        rows[4][9] = 3;
        rows[5][6] = 2;
        rows[5].extend([0, 7, 0, 1]);
        let reply = self
            .gpu
            .society(Program::Authored, &rows, self.width)
            .unwrap();
        let first = Ok(vec![0, 0, 1, 0, 0, 0, 0, 0, 1]);
        assert_eq!(
            reply,
            [
                first.clone(),
                Err(Refusal::Invalid),
                Err(Refusal::Capacity),
                Err(Refusal::Missing),
                Err(Refusal::Invalid),
                Err(Refusal::Duplicate),
                first
            ]
        );
    }
}

fn check_people(result: &Settlement<'_>) {
    assert_eq!(result.initial, founders());
    assert_eq!(result.people.len(), 100);
    let mut ids: Vec<_> = result.people.iter().map(|p| p.account.id).collect();
    ids.sort_unstable();
    assert!(ids.into_iter().eq(0..100));
    assert_eq!(result.people[0].account, founders().people[0].account);
    assert_eq!(result.people[1].account, founders().people[1].account);
    assert!(
        result.people[..2]
            .iter()
            .all(|p| p.home == Home::Existing(7))
    );
    assert!(result.people[2..].iter().all(|p| p.account.cash == 0));
    assert!(
        result.people[2..72]
            .iter()
            .all(|p| p.home == Home::Existing(8))
    );
    assert!(result.people[72..].iter().all(|p| p.home == Home::Plot(7)));
    assert!(result.people[..60].iter().all(|p| p.allocated));
    assert!(result.people[60..].iter().all(|p| !p.allocated));
    assert_eq!(result.holders, [Some(90), Some(1)]);
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let trial = Trial { gpu: &gpu, width };
        trial.settlements();
        trial.bounds();
        trial.housing();
        trial.refusals();
        trial.isolated_rows();
        println!(
            "village width={width} people=100 fixed=2 generated=98 homes=72 plot=28 stock=60 deficit=40 surplus=10 cap=128"
        );
        println!(
            "refused width={width} beds=1 disconnected=2 overbooked=1 food=both excess=1 invalid_rows=5"
        );
    }
}
