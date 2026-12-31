//! Physical NPC-01 acceptance. The event clock supplies every target second.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    clock::Clock,
    resident::{
        Activity, Body, Need, Perception, Resident, ResidentError, Signal, Tension, Traits,
    },
};

#[path = "check_resident/affect.rs"]
mod affect;
#[path = "check_resident/batch.rs"]
mod batch;
#[path = "check_resident/memory.rs"]
mod memory;

const START: u64 = u32::MAX as u64;
const ONE: u64 = 4_294_967_296;
const SIX_HOURS: u64 = 4_294_988_895;

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Probe<'_> {
    fn cut(&self, from: &Clock, until: u64) -> Clock {
        let tick = self.gpu.advance_clock(from, until, self.width).unwrap();
        assert_eq!(tick.clock.now, until);
        assert_eq!(tick.clock.cursor, from.cursor);
        tick.clock
    }

    fn advance(
        &self,
        people: &[Resident],
        activity: Activity,
        cut: &Clock,
        inputs: &[Perception],
    ) -> Result<Vec<Resident>, ResidentError> {
        let rows: Vec<_> = people.iter().map(|p| p.during(activity)).collect();
        self.gpu.advance_residents(&rows, cut, inputs, self.width)
    }

    fn wait(&self, people: &[Resident], cut: &Clock) -> Vec<Resident> {
        self.advance(people, Activity::Wait, cut, &[]).unwrap()
    }

    fn fasting(&self, start: &Clock, one: &Clock, end: &Clock) -> Vec<Resident> {
        let opening = [Resident::new(8, START, Traits::default())];
        let first = self.wait(&opening, one);
        assert_eq!(
            first[0].body(),
            Body {
                fatigue: need(0, 300),
                hunger: need(0, 250),
                thirst: need(0, 360),
                hygiene: need(0, 125),
            }
        );
        assert_eq!(self.wait(&first, one), first);
        let direct = self.wait(&opening, end);
        assert_eq!(self.wait(&first, end), direct);
        assert_eq!(direct[0].at(), SIX_HOURS);
        assert_eq!(
            direct[0].body(),
            Body {
                fatigue: need(1800, 0),
                hunger: need(1500, 0),
                thirst: need(2160, 0),
                hygiene: need(750, 0),
            }
        );
        self.saturation(start, &opening);
        println!(
            "T1 width={} remainder=250 hunger=1500 capped=10000 resumed=1",
            self.width
        );
        direct
    }

    fn saturation(&self, start: &Clock, opening: &[Resident]) {
        let last = self.cut(start, u64::MAX);
        let capped = self.wait(opening, &last);
        assert_eq!(capped[0].at(), u64::MAX);
        assert_eq!(
            capped[0].body(),
            Body {
                fatigue: need(10000, 0),
                hunger: need(10000, 0),
                thirst: need(10000, 0),
                hygiene: need(10000, 0),
            }
        );
    }

    fn check(&self) -> Vec<Resident> {
        let start = Clock {
            now: START,
            cursor: 7,
            seed: 11,
            events: vec![],
        };
        let one = self.cut(&start, ONE);
        assert_eq!(self.cut(&one, ONE), one);
        let end = self.cut(&start, SIX_HOURS);
        assert_eq!(self.cut(&one, SIX_HOURS), end);
        let mut verified = self.fasting(&start, &one, &end);
        let affect = affect::check(self, &one);
        let memories = memory::check(self, &start, &one, &end, &verified[0]);
        batch::check(self, &end);
        verified.extend(affect);
        verified.extend(memories);
        verified
    }
}

fn need(points: u32, remainder: u32) -> Need {
    Need { points, remainder }
}

fn receipt(recipient: u32, signal: Signal, id: u64) -> Perception {
    Perception {
        id,
        recipient,
        source: None,
        subject: 91,
        signal,
        importance: 8000,
        fidelity: 7500,
        at: ONE,
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let state = Probe { gpu: &gpu, width }.check();
        assert_eq!(reference.get_or_insert_with(|| state.clone()), &state);
    }
}
