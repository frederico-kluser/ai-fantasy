//! Play the market visit using only the public Rust library.
//! Pass the path of the supervised hc-guard worker.
use hermeneutic_core::{
    LocalGpu,
    chronicle::Chronicle,
    game::WalkOutcome,
    planning::{Intent, MealContext, MealPlan},
    world_map::{FoodSupply, Occupation},
};

#[path = "check_market/door.rs"]
mod door;
#[path = "check_market/market.rs"]
mod market;

const NOW: u64 = 15 * 86_400;
const BUYER: usize = 7;

// Recorded game input for both physical continuations. The village keeps
// its original supply. The game provides a refreshed total at the same site.
const DELIVERY: FoodSupply = FoodSupply {
    place: 42,
    portions: 8,
};

struct Game<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn saved(world: &Chronicle) -> Vec<u8> {
    let mut bytes = Vec::new();
    world.save(&mut bytes).unwrap();
    bytes
}

fn first_difference<T: Eq>(a: &[T], b: &[T]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or_else(|| (a.len() != b.len()).then_some(a.len().min(b.len())))
}

impl Game<'_> {
    fn visit(&self) -> Chronicle {
        let w = self.width;
        let direct = Chronicle::run(self.gpu, 91, 30, w).unwrap();
        let mut watched = Chronicle::run(self.gpu, 91, 15, w).unwrap();
        let origin = direct.fork(15).unwrap();
        assert_eq!(watched, origin);
        market::observe(&watched);
        assert_eq!(watched, origin);
        watched.advance(self.gpu, 30, w).unwrap();
        market::settled(&watched);
        assert_eq!(watched, direct);
        assert_eq!(saved(&watched), saved(&direct));
        assert_eq!(watched.population(), 100);
        let clock = &watched.journal().latest().clock;
        assert_eq!(
            (clock.cursor, clock.events.len(), clock.events[0].id),
            (7, 1, 31)
        );
        println!("month width={w} people=100 days=30 observed=equal cursor=7 pending=31");
        println!(
            "market width={w} buyer=7 listener=8 request=Ask answer=Refuse paid_day=20 private=true"
        );
        origin
    }

    fn plan(&self, world: &Chronicle, occupation: &Occupation) -> MealPlan {
        let context = MealContext {
            map: world.map().unwrap(),
            occupation,
            place: 42,
        };
        let person = &world.current().residents()[BUYER];
        self.gpu.plan_meal(person, context, self.width).unwrap()
    }

    fn refreshed(&self, world: &Chronicle, stock: FoodSupply) -> MealPlan {
        let occupation = self
            .gpu
            .occupy(world.map().unwrap(), stock, self.width)
            .unwrap();
        let original = world.occupation();
        assert!(occupation.is_ready());
        assert_eq!(
            (
                occupation.distributed,
                occupation.remaining,
                occupation.shortage
            ),
            (8, 0, 92)
        );
        assert_eq!(occupation.homes.len(), 1);
        let home = occupation.homes[0];
        assert_eq!(original.homes[0].portions, 1);
        assert_eq!(
            home,
            hermeneutic_core::world_map::Residence {
                portions: 8,
                ..original.homes[0]
            }
        );
        let plan = self.plan(world, &occupation);
        assert_eq!(plan.intent(), Intent::WalkHome);
        assert_eq!(
            (plan.actor(), plan.place(), plan.home(), plan.at()),
            (7, 42, 77, NOW)
        );
        assert_eq!(plan.walk().unwrap().routes, [1]);
        plan
    }

    fn play(&self) -> [Vec<u8>; 2] {
        let world = self.visit();
        let unchanged = world.clone();
        let before = self.plan(&world, world.occupation());
        assert_eq!(before.intent(), Intent::SeekFood);
        assert!(!before.has_portion());
        let at = NOW + 30;
        let open = self.attempt(&world, 1, WalkOutcome::Arrived { at });
        let locked = self.attempt(&world, 2, WalkOutcome::DoorLocked { at });
        let result = door::compare(open, locked);
        assert_eq!(world, unchanged);
        assert_eq!(world.occupation().distributed, 1);
        let w = self.width;
        println!("supply width={w} before=SeekFood portions=8 after=WalkHome home=77");
        println!("door width={w} first={at} open=EatAtHome locked=SeekFood hunger=10000");
        println!(
            "replay width={w} pause=1296010 action=32 revision=18 cursor=6 duplicate=equal conflict=rejected origin=unchanged"
        );
        result
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let game = Game { gpu: &gpu, width };
        let files = game.play();
        assert!(reference.get_or_insert_with(|| files.clone()) == &files);
    }
}

#[test]
fn given_identical_reports_when_comparing_then_there_is_no_difference() {
    let same = [("departure", 10), ("door", 30)];
    assert_eq!(first_difference(&same, &same), None);
}

#[test]
fn given_a_changed_door_when_comparing_then_report_it_before_the_plan() {
    let open = [("departure", 10), ("door", 30), ("home", 30)];
    let shut = [("departure", 10), ("locked", 30), ("search", 30)];
    assert_eq!(first_difference(&open, &shut), Some(1));
}

#[test]
fn given_a_missing_reply_when_comparing_then_report_the_end_of_the_prefix() {
    assert_eq!(first_difference(&[1, 2], &[1, 2, 3]), Some(2));
}
