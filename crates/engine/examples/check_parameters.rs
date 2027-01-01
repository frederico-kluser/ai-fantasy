//! CAL-01. Run the three authoring checks only under the supervised Metal plan.
use hermeneutic_core::{
    LocalGpu, Refusal,
    parameters::*,
    resident::Need,
    society::{Program, SocietyError},
    world_map::{
        Readiness,
        authored::{AuthoredVillage, Home, SettlementError},
    },
};
#[path = "check_parameters/map.rs"]
mod map;
use map::village;

const BASE: Design = Design {
    seed: 0x5a17_0000_0000_005b,
    workshop: 9,
    settings: Settings::Assisted(Food::Enough, Pace::Standard),
};
const EXACT: Values = Values {
    portions: 120,
    materials: 48,
    cash: 28800,
    seconds_per_portion: 600,
    inputs_per_portion: 2,
    wage_per_second: 1,
    vacancies: 4,
    tools: 20,
};

fn explicit(values: Values) -> Design {
    Design {
        settings: Settings::Explicit(values),
        ..BASE
    }
}

fn refused(reason: Refusal) -> Error {
    Error::Device(SocietyError::Refused(reason))
}

struct Proof<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Proof<'_> {
    fn assess(&self, design: Design) -> Result<Forecast, Error> {
        design.assess(self.gpu, &village(100, false, false), self.width)
    }

    fn bounds(&self) {
        let c = Catalog::load(self.gpu, self.width).unwrap();
        assert_eq!((c.people, c.window), (100, 3600));
        assert_eq!(
            (c.hunger_per_hour, c.wear_per_hour, c.threshold),
            (250, 2000, 1000)
        );
        assert_eq!(
            (c.meal_seconds, c.repair_seconds, c.relief),
            (60, 300, 1200)
        );
        assert_eq!(
            c.limits,
            Values::from([
                0..=300,
                0..=4096,
                0..=1000000,
                60..=3600,
                1..=16,
                1..=8,
                1..=8,
                0..=100
            ])
        );
    }

    fn forecast(&self) {
        self.bounds();
        let regular = self.assess(BASE).unwrap();
        assert_eq!(regular, self.assess(explicit(EXACT)).unwrap());
        assert_eq!(regular.values, EXACT);
        assert_eq!(
            (regular.by_time, regular.by_material, regular.by_cash),
            (24, 24, 48)
        );
        assert_eq!((regular.potential, regular.payroll), (24, 14400));
        let fast = Design {
            settings: Settings::Assisted(Food::Enough, Pace::Fast),
            ..BASE
        };
        let faster = self.assess(fast).unwrap();
        assert_eq!((faster.by_time, faster.potential), (48, 24));
        let stocked = Values {
            materials: 96,
            ..faster.values
        };
        assert_eq!(self.assess(explicit(stocked)).unwrap().potential, 48);
        let limited = self
            .assess(explicit(Values {
                cash: 900,
                ..stocked
            }))
            .unwrap();
        assert_eq!((limited.potential, limited.payroll), (3, 900));
        self.reject();
        let width = self.width;
        println!(
            "parameters width={width} equivalent=true cycles=24,24,48,3 rejected=7 zero_site=refused"
        );
    }

    fn reject(&self) {
        let zero = Values {
            seconds_per_portion: 0,
            ..EXACT
        };
        let excess = Values {
            tools: 101,
            ..EXACT
        };
        let market = Design {
            workshop: 2,
            ..BASE
        };
        let short = Values {
            portions: 60,
            ..EXACT
        };
        assert_eq!(self.assess(explicit(zero)), Err(refused(Refusal::Range)));
        assert_eq!(self.assess(explicit(excess)), Err(refused(Refusal::Range)));
        assert_eq!(self.assess(market), Err(refused(Refusal::Denied)));
        let unguarded = BASE.assess(self.gpu, &map::zero_site(), self.width);
        assert_eq!(unguarded, Err(refused(Refusal::Conflict)));
        assert_eq!(
            self.assess(explicit(short)),
            Err(refused(Refusal::Conflict))
        );
        let assess = |n, crisis| BASE.assess(self.gpu, &village(n, crisis, false), self.width);
        assert_eq!(assess(100, true), Err(refused(Refusal::Conflict)));
        assert_eq!(assess(99, false), Err(refused(Refusal::Range)));
    }

    fn needs(&self) {
        let trial = Trial {
            hunger: Need::default(),
            wear: Need::default(),
            elapsed: 21600,
            in_use: 3600,
            window: 300,
            outcome: Outcome::Observe,
        };
        let run = |window, outcome| {
            Trial {
                window,
                outcome,
                ..trial
            }
            .preview(self.gpu, self.width)
        };
        let wait = run(59, Outcome::Observe).unwrap();
        assert_eq!((wait.choice, wait.duration), (Choice::Wait, 0));
        let meal = run(60, Outcome::Observe).unwrap();
        assert_eq!((meal.choice, meal.duration), (Choice::Meal, 60));
        let repair = run(300, Outcome::Observe).unwrap();
        assert_eq!((repair.choice, repair.duration), (Choice::Repair, 300));
        assert_eq!((repair.hunger.points, repair.wear.points), (1500, 2000));
        for outcome in [Outcome::Search, Outcome::Paid, Outcome::Missed] {
            assert_eq!(run(300, outcome), Ok(repair));
        }
        let eaten = run(60, Outcome::Ate).unwrap();
        assert_eq!((eaten.hunger.points, eaten.wear.points), (300, 2000));
        let fixed = run(300, Outcome::Repaired).unwrap();
        assert_eq!((fixed.hunger.points, fixed.wear.points), (1500, 0));
        self.reject_trial(trial);
        let width = self.width;
        println!("needs width={width} wait=59 meal=60 repair=300 unchanged=3 hunger=300 wear=0");
    }

    fn reject_trial(&self, trial: Trial) {
        let run = |t: Trial| t.preview(self.gpu, self.width);
        let excess = Trial {
            in_use: 21601,
            ..trial
        };
        let meal = Trial {
            outcome: Outcome::Ate,
            ..trial
        };
        let repair = Trial {
            window: 60,
            outcome: Outcome::Repaired,
            ..trial
        };
        let invalid = Trial {
            wear: Need {
                points: 10000,
                remainder: 1,
            },
            ..trial
        };
        assert_eq!(run(excess), Err(refused(Refusal::Time)));
        assert_eq!(run(meal), Err(refused(Refusal::Conflict)));
        assert_eq!(run(repair), Err(refused(Refusal::Conflict)));
        assert_eq!(run(invalid), Err(refused(Refusal::Range)));
    }

    fn form(
        &self,
        design: Design,
        map: &AuthoredVillage<'static>,
    ) -> Result<Foundation<'static>, Error> {
        design.form(self.gpu, map, self.width)
    }

    fn village(&self) {
        let regular = village(100, false, false);
        let first = self.form(BASE, &regular).unwrap();
        check(&first);
        assert_eq!(self.form(BASE, &regular).unwrap(), first);
        assert_eq!(self.form(explicit(EXACT), &regular).unwrap(), first);
        let changed = Design {
            seed: BASE.seed ^ (1 << 48),
            ..BASE
        };
        let alternate = self.form(changed, &regular).unwrap();
        assert_eq!(alternate.settlement, first.settlement);
        assert_ne!(alternate.profiles[2].draw, first.profiles[2].draw);
        let shortage = Design {
            settings: Settings::Assisted(Food::Shortage, Pace::Standard),
            ..BASE
        };
        let poor = self.form(shortage, &village(100, true, false)).unwrap();
        assert_eq!(poor.settlement.readiness, Readiness::Crisis);
        assert_eq!(
            (poor.settlement.shortage, poor.settlement.distributed),
            (40, 60)
        );
        assert_eq!(poor.station.food.portions, 0);
        assert!(poor.profiles == first.profiles);
        let extra = explicit(Values { tools: 99, ..EXACT });
        assert_eq!(self.form(extra, &regular), Err(refused(Refusal::Capacity)));
        let housing = SettlementError::Incompatible(Readiness::Housing { missing: 1 });
        assert_eq!(
            self.form(BASE, &village(100, false, true)),
            Err(Error::Settlement(housing))
        );
        self.malformed();
        let width = self.width;
        println!(
            "village width={width} people=100 fixed=2 plot=38 tools=20 openings=4 hires=0 shortage=40 replay=equal"
        );
    }

    fn malformed(&self) {
        let mut duplicate = vec![2, 91, 0, 100, 0, 9, 4, 20];
        duplicate.resize(108, 0);
        let rows = [vec![0], vec![3], vec![3, 0, 0, 0, 0, 0, 0, 0, 4], duplicate];
        let batch = self
            .gpu
            .society(Program::Parameters, &rows, self.width)
            .unwrap();
        assert_eq!(batch.len(), 4);
        assert_eq!(batch[0].as_ref().unwrap().len(), 24);
        assert_eq!(batch[1], Err(Refusal::Invalid));
        assert_eq!(batch[2], Err(Refusal::Conflict));
        assert_eq!(batch[3], Err(Refusal::Duplicate));
    }
}

fn check(state: &Foundation<'_>) {
    let people = &state.settlement.people;
    assert_eq!(state.settlement.initial, map::initial());
    assert_eq!(state.settlement.readiness, Readiness::Ready);
    assert_eq!((people.len(), state.profiles.len()), (100, 100));
    assert_eq!(people[0].account, map::initial().people[0].account);
    assert_eq!(people[1].home, Home::Existing(7));
    assert!(people[62..].iter().all(|p| p.home == Home::Plot(7)));
    assert_eq!(
        (
            state.station.food.portions,
            state.station.inputs,
            state.station.cash
        ),
        (20, 48, 28800)
    );
    assert_eq!(
        state.profiles.iter().filter(|p| p.tool.is_some()).count(),
        20
    );
    assert!(state.profiles[..2].iter().all(|p| p.tool.is_none()));
    assert_eq!(state.openings.len(), 4);
    assert!(state.settlement.holders.is_empty());
    assert_eq!(
        state.openings[3],
        Opening {
            building: 9,
            index: 3,
            from: 10800,
            until: 14400
        }
    );
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let proof = Proof { gpu, width };
        proof.forecast();
        proof.needs();
        proof.village();
    }
}
