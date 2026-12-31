//! Physical acceptance of a paused, saved and resumed walk home.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::{Clock, Event},
    game::{ActionKey, WalkError, WalkOutcome, WalkReply},
    journal::Journal,
    planning::{Intent, MealContext, MealPlan},
    resident::{Activity, Need, Resident, Traits},
    walk::{Pause, WalkFailure, WalkOrigin, WalkSession},
    world_map::{Building, FoodSupply, Route, RouteError, Scenario, WorldMap},
};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

#[path = "check_walk/batch.rs"]
mod batch;
#[path = "check_walk/resume.rs"]
mod resume;

const START: u64 = 1 << 32;
const NOW: u64 = START + 6 * 3600;
const KEY: ActionKey = ActionKey {
    branch: 5,
    revision: 1,
    id: (1 << 32) + 3,
};
const TRIP: [Route; 2] = [
    Route {
        id: 9,
        from: 42,
        to: 6,
        seconds: 10,
    },
    Route {
        id: 0,
        from: 6,
        to: 5,
        seconds: 20,
    },
];
const OTHER: Event = Event {
    id: 42,
    actor: 0,
    phase: 0,
    resource: 0,
    priority: 0,
    start: NOW + 45,
    due: NOW + 60,
};

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
    dir: &'a Path,
}

fn need(points: u32, remainder: u32) -> Need {
    Need { points, remainder }
}

fn report(key: ActionKey, outcome: WalkOutcome) -> WalkReply {
    WalkReply { key, outcome }
}

fn refused(reason: Refusal) -> WalkFailure {
    WalkFailure::Decision(RouteError::Refused(reason))
}

fn bytes(s: &WalkSession) -> Vec<u8> {
    let mut data = vec![];
    s.save(&mut data).unwrap();
    data
}

impl Probe<'_> {
    fn plan(&self, person: &Resident, routes: &[Route]) -> MealPlan {
        let houses = [Building {
            id: 8,
            place: 5,
            capacity: 8,
        }];
        let scenario = Scenario {
            population: 8,
            crisis: false,
        };
        let map = WorldMap::import(&[42, 6, 5], &houses, routes, scenario).unwrap();
        let supply = FoodSupply {
            place: 5,
            portions: 8,
        };
        let occupation = self.gpu.occupy(map, supply, self.width).unwrap();
        let context = MealContext {
            map,
            occupation: &occupation,
            place: 42,
        };
        self.gpu.plan_meal(person, context, self.width).unwrap()
    }

    fn run(&self) -> Vec<u8> {
        let init = Clock {
            now: START,
            cursor: 7,
            seed: 119,
            events: vec![OTHER],
        };
        let journal = Journal::start(self.gpu, init, NOW, self.width).unwrap();
        let start = Resident::new(7, START, Traits::default());
        let interval = start.during(Activity::Wait);
        let cut = &journal.latest().clock;
        let person = self
            .gpu
            .advance_residents(&[interval], cut, &[], self.width)
            .unwrap()
            .pop()
            .unwrap();
        let plan = self.plan(&person, &TRIP);
        let source = WalkOrigin {
            key: KEY,
            journal: &journal,
            person: &person,
            plan: &plan,
        };
        let pending = self.pause(source);
        let restored = self.read_pending(source, &pending);
        let final_file = self.finish(restored);
        let end = self.read_resolved(source, &final_file);
        self.obstacles(source);
        batch::check(self.gpu, self.width).unwrap();
        assert_eq!(journal.revision(), 1);
        assert_eq!(person.body().hunger, need(1500, 0));
        assert!(plan.has_portion());
        end
    }

    fn pause(&self, origin: WalkOrigin<'_>) -> PathBuf {
        let w = self.width;
        let mut s = WalkSession::issue(origin).unwrap();
        let req = s.request();
        assert_eq!(req.key(), KEY);
        assert_eq!(
            (req.actor(), req.destination(), req.departure()),
            (7, 5, NOW)
        );
        assert_eq!(req.expected_duration(), 30);
        assert_eq!(s.plan().walk().unwrap().routes, [9, 0]);
        assert_eq!(
            s.advance(self.gpu, NOW + 90, NOW + 10, w),
            Ok(Pause::Condition)
        );
        assert_eq!(s.journal().latest().clock.now, NOW + 10);
        assert_eq!(s.journal().latest().clock.events, [OTHER]);
        assert_eq!(s.journal().latest().next, origin.journal.latest().next);
        assert_eq!(s.person().body().fatigue, need(1800, 3000));
        assert_eq!(s.person().body().hunger, need(1500, 2500));
        assert_eq!(s.outcome(), None);
        let saved = bytes(&s);
        assert_eq!(
            s.advance(self.gpu, NOW + 90, NOW + 10, w),
            Ok(Pause::Condition)
        );
        assert_eq!(
            s.advance(self.gpu, NOW + 9, NOW + 10, w),
            Err(refused(Refusal::Time))
        );
        self.invalid(&mut s);
        assert_eq!(bytes(&s), saved);
        let file = self.dir.join(format!("pending-{w}.hcw"));
        s.publish(&file).unwrap();
        println!("pause width={w} actor=7 destination=5 stop=10 estimate=30 revision=2 cursor=7");
        file
    }

    fn invalid(&self, s: &mut WalkSession) {
        let early = WalkOutcome::Arrived { at: NOW + 29 };
        let old = WalkOutcome::Blocked { at: NOW + 9 };
        let mut submit = |key, fact| {
            s.confirm(self.gpu, report(key, fact), self.width)
                .unwrap_err()
        };
        assert_eq!(submit(KEY, early), refused(Refusal::Time));
        assert_eq!(submit(KEY, old), refused(Refusal::Time));
        let branch = ActionKey { branch: 7, ..KEY };
        let revision = ActionKey { revision: 2, ..KEY };
        let other = ActionKey { id: 9, ..KEY };
        assert_eq!(
            submit(branch, early),
            WalkFailure::Action(WalkError::WrongBranch)
        );
        assert_eq!(
            submit(revision, early),
            WalkFailure::Action(WalkError::WrongRevision)
        );
        assert_eq!(
            submit(other, early),
            WalkFailure::Action(WalkError::WrongAction)
        );
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let parent = std::env::var_os("HC_WALK_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = parent.join(format!("hc-walk-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut baseline = None;
    for width in [64, 128, 256] {
        let end = Probe {
            gpu: &gpu,
            width,
            dir: &dir,
        }
        .run();
        assert_eq!(baseline.get_or_insert_with(|| end.clone()), &end);
    }
}
