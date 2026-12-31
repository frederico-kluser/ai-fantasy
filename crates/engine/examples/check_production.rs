//! Physical food and wage settlement checks against actual occupation and clock replies.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::{Clock, Event, Resolution},
    production::{Production, ProductionError, Shift, Worker, Workshop},
    world_map::{Building, FoodSupply, Scenario, WorldMap},
};

#[path = "check_production/batch.rs"]
mod batch;

const LATE: u64 = (1 << 32) + 60;

fn event(id: u64, actor: u32, start: u64, due: u64) -> Event {
    Event {
        id,
        actor,
        start,
        due,
        resource: 42,
        priority: 1,
        phase: 1,
    }
}

fn terms(work: Resolution) -> Shift {
    Shift {
        revision: 3,
        worker: Worker { id: 7, cash: 10 },
        work,
        seconds_per_portion: 30,
        inputs_per_portion: 3,
        wage_per_second: 2,
    }
}

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

impl Probe<'_> {
    fn workshop(&self) -> Workshop {
        let homes = [Building {
            id: 0,
            place: 42,
            capacity: 100,
        }];
        let start = Scenario {
            population: 100,
            crisis: false,
        };
        let map = WorldMap::import(&[42], &homes, &[], start).unwrap();
        let food = FoodSupply {
            place: 42,
            portions: 105,
        };
        let village = self.gpu.occupy(map, food, self.width).unwrap();
        assert!(village.is_ready());
        assert_eq!((village.distributed, village.remaining), (100, 5));
        Workshop {
            revision: 3,
            closed_at: 80,
            food: FoodSupply {
                place: village.supply.place,
                portions: village.remaining,
            },
            inputs: 12,
            cash: 500,
        }
    }

    fn schedule(&self) -> [Resolution; 4] {
        let start = Clock {
            now: 80,
            seed: 0,
            cursor: 0,
            events: vec![
                event(10, 8, 100, 220),
                event(u64::MAX, 7, LATE - 120, LATE),
                event(11, 7, 220, 280),
                event(9, 7, 100, 220),
            ],
        };
        let cut = |clock: &Clock, at| self.gpu.advance_clock(clock, at, self.width).unwrap();
        let before = cut(&start, 219);
        assert!(before.resolved.is_empty());
        assert_eq!(before.active, [9, 10]);
        let first = cut(&before.clock, 220);
        let next = cut(&first.clock, 280);
        let last = cut(&next.clock, LATE);
        let [won, lost]: [Resolution; 2] = first.resolved.try_into().unwrap();
        let [later]: [Resolution; 1] = next.resolved.try_into().unwrap();
        let [high]: [Resolution; 1] = last.resolved.try_into().unwrap();
        assert!(won.granted && !lost.granted && later.granted && high.granted);
        [won, lost, later, high]
    }

    fn close(&self, shop: Workshop, shift: Shift) -> Result<Production, ProductionError> {
        self.gpu
            .produce(shop, shift, shift.work.event.due, self.width)
    }

    fn shortage(&self, shop: Workshop, shift: Shift) {
        let short = Workshop { inputs: 11, ..shop };
        let poor = Workshop { cash: 239, ..shop };
        assert_eq!(
            self.close(short, shift),
            Err(ProductionError::Refused(Refusal::Missing))
        );
        assert_eq!(
            self.close(poor, shift),
            Err(ProductionError::Refused(Refusal::Funds))
        );
    }

    fn settle(&self, shop: Workshop, shift: Shift) -> Production {
        let done = self.close(shop, shift).unwrap();
        assert_eq!(
            done.workshop,
            Workshop {
                revision: 4,
                closed_at: 220,
                food: FoodSupply {
                    place: 42,
                    portions: 9
                },
                inputs: 0,
                cash: 260,
            }
        );
        assert_eq!(done.worker, Worker { id: 7, cash: 250 });
        assert_eq!(
            (
                done.event,
                done.seconds,
                done.produced,
                done.consumed,
                done.paid
            ),
            (9, 120, 4, 12, 240)
        );
        println!(
            "food width={} initial=5 produced=4 used=12 stock=9 inputs=0 paid=240 cash=260 worker=250",
            self.width
        );
        done
    }

    fn controls(&self, shop: Workshop, done: Production, shift: Shift, lost: Resolution) {
        let refused = |reason| Err(ProductionError::Refused(reason));
        assert_eq!(self.close(done.workshop, shift), refused(Refusal::Conflict));
        let replay = Shift {
            revision: 4,
            worker: done.worker,
            ..shift
        };
        assert_eq!(self.close(done.workshop, replay), refused(Refusal::Time));
        assert_eq!(
            self.gpu.produce(shop, shift, 219, self.width),
            refused(Refusal::Time)
        );
        let other = Worker { id: 8, cash: 10 };
        let denied = Shift {
            worker: other,
            work: lost,
            ..shift
        };
        assert_eq!(self.close(shop, denied), refused(Refusal::Denied));
        let wrong = Shift {
            worker: other,
            ..shift
        };
        assert_eq!(self.close(shop, wrong), refused(Refusal::Conflict));
        let partial = Shift {
            seconds_per_portion: 31,
            ..shift
        };
        assert_eq!(self.close(shop, partial), refused(Refusal::Time));
        println!(
            "refused width={} inputs=Missing cash=Funds stale=Conflict overlap=Time early=Time lost=Denied actor=Conflict partial=Time",
            self.width
        );
    }

    fn payroll(&self, shop: Workshop, shift: Shift, later: Resolution) -> [Production; 2] {
        let slow = Shift {
            seconds_per_portion: 60,
            ..shift
        };
        let first = self.close(shop, slow).unwrap();
        assert_eq!((first.produced, first.consumed, first.paid), (2, 6, 240));
        let next = Shift {
            revision: first.workshop.revision,
            worker: first.worker,
            work: later,
            ..shift
        };
        let second = self.close(first.workshop, next).unwrap();
        assert_eq!(
            (
                second.seconds,
                second.produced,
                second.consumed,
                second.paid
            ),
            (60, 2, 6, 120)
        );
        let end = second.workshop;
        assert_eq!((end.revision, end.closed_at, second.event), (5, 280, 11));
        assert_eq!((end.inputs, end.food.portions), (0, 9));
        assert_eq!((end.cash, second.worker.cash), (140, 370));
        println!(
            "payroll width={} slow=2 paid=240 next=2 paid_next=120 revision=5 cash=140 worker=370",
            self.width
        );
        [first, second]
    }

    fn limits(&self, shop: Workshop, work: Resolution) -> Production {
        let mut shift = terms(work);
        let result = self.close(shop, shift).unwrap();
        assert_eq!(result.event, u64::MAX);
        assert_eq!((result.workshop.closed_at, result.seconds), (LATE, 120));
        let full = Workshop {
            revision: u32::MAX,
            ..shop
        };
        shift.revision = u32::MAX;
        assert_eq!(
            self.close(full, shift),
            Err(ProductionError::Refused(Refusal::Range))
        );
        println!(
            "limits width={} event=max closed=4294967356 seconds=120 revision=Range",
            self.width
        );
        result
    }

    fn check(&self) -> [Production; 4] {
        let shop = self.workshop();
        let [first, lost, later, high] = self.schedule();
        let shift = terms(first);
        self.shortage(shop, shift);
        let done = self.settle(shop, shift);
        self.controls(shop, done, shift, lost);
        let [slow, next] = self.payroll(shop, shift, later);
        let last = self.limits(shop, high);
        batch::check(self.gpu, self.width);
        [done, slow, next, last]
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let result = Probe { gpu: &gpu, width }.check();
        assert_eq!(*reference.get_or_insert(result), result);
    }
}
