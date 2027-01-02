//! OFC-02. The coordinator never selects an actor or names a transaction.
use hermeneutic_core::{
    LocalGpu, Refusal,
    households::{Day, Market, Response, Terms},
    repair::{Counter, Decision, Guild, Policy, Round},
    society::Program,
    world_map::authored::Home,
};

#[path = "check_households/map.rs"]
mod map;

const WORK: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: false,
};

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn payment(day: &Day, guild: &Guild, round: &Round) {
    day.audit().unwrap();
    let schedule = guild.market().schedule();
    assert_eq!(day.after.cash, schedule.station().cash);
    assert_eq!(day.after.food, schedule.station().food);
    let before = day.receipts.iter().map(|r| u64::from(r.cash)).sum::<u64>();
    let after = schedule
        .people()
        .iter()
        .map(|p| u64::from(p.account.cash))
        .sum::<u64>();
    assert_eq!(before, after);
    let extra = if day.start == 0 {
        2
    } else {
        round.deliveries.len() as u32
    };
    assert_eq!(day.after.inputs, schedule.station().inputs + extra);
    assert_eq!(day.after.revision + extra, schedule.station().revision);
    for d in &round.deliveries {
        let source = day
            .receipts
            .iter()
            .find(|r| r.book.actor == d.customer)
            .unwrap();
        let tool = guild
            .market()
            .books()
            .iter()
            .find(|b| b.actor == d.customer)
            .unwrap();
        assert!(source.book.wear == Some(d.wear_before));
        assert!(d.wear_before.points >= 1000 && tool.wear == Some(Default::default()));
        assert!(d.receipt.correct && d.end - d.start == 300 && d.price > 0);
        assert_eq!(d.place, schedule.station().food.place);
    }
}

fn compare(mono: &Round, private: &Round, public: &Round) {
    assert!(mono.deliveries == private.deliveries);
    assert!(mono.offers[0] == private.offers[0]);
    assert_eq!(private.offers[1].decision, Decision::Offered);
    assert!(!private.offers[1].announced);
    assert_eq!(
        (private.offers[1].clients, private.offers[1].idle),
        (0, 600)
    );
    assert!(mono.usage == private.usage && mono.usage == public.usage);
    assert_eq!((mono.offers[0].clients, mono.offers[0].seconds), (2, 600));
    assert_eq!(mono.offers[0].income, 20);
    assert!(public.offers.iter().all(|o| o.announced && o.clients == 1));
    assert!(public.offers.iter().all(|o| o.idle == 300 && o.income == 7));
    assert_eq!(mono.deliveries[1].wait, 600);
    assert_eq!(public.deliveries[1].wait, 300);
    assert_eq!(
        (mono.deliveries[0].price, public.deliveries[0].price),
        (10, 7)
    );
}

fn customers(day: &Day, round: &Round) {
    assert_eq!(round.demand, 2);
    assert_eq!(round.deliveries.len(), 2);
    let buyer = |index: usize| {
        let customer = round.deliveries[index].customer;
        let row = day
            .receipts
            .iter()
            .find(|r| r.book.actor == customer)
            .unwrap();
        assert!(row.quote.worked > 0);
        row.quote.resident.home
    };
    assert!(buyer(0) != buyer(1));
    let mut used = round
        .usage
        .iter()
        .filter(|s| s.requested)
        .map(|s| s.seconds)
        .collect::<Vec<_>>();
    used.sort_unstable();
    assert_eq!(used, [1920, 3840]);
}

impl Trial<'_> {
    fn reserve(&self, guild: &Guild, cycles: u32) -> Counter {
        guild
            .reserve(self.gpu, Terms { cycles, ..WORK }, self.width)
            .unwrap()
    }

    fn close(&self, counter: Counter, policy: Policy) -> (Guild, Day, Round) {
        let result = counter
            .close(self.gpu, Response::Arrived, policy, self.width)
            .unwrap();
        payment(&result.1, &result.0, &result.2);
        result
    }

    fn school(&self) -> Guild {
        let village = Guild::open(map::open(self.gpu, self.width)).unwrap();
        let (guild, day, round) = self.close(self.reserve(&village, 16), Policy::default());
        assert!(round.deliveries.is_empty());
        let (teacher, students) = guild.training().unwrap();
        for (student, drill) in students {
            let row = day
                .receipts
                .iter()
                .find(|r| r.book.actor == student)
                .unwrap();
            assert_ne!(teacher, student);
            assert_eq!((row.quote.worked, row.cash), (0, 0));
            assert!(drill.correct && drill.after > drill.before);
        }
        guild
    }

    fn alternative(&self, high: Counter) -> Day {
        let open = Policy::default();
        let (other, cut, rejected) = self.close(
            high,
            Policy {
                alternative: 20,
                ..open
            },
        );
        assert!(
            rejected
                .offers
                .iter()
                .all(|o| o.decision == Decision::Alternative)
        );
        assert!(rejected.deliveries.is_empty() && rejected.demand == 2);
        assert!(other.market().schedule().station() == cut.after);
        cut
    }

    fn appointments(&self, trained: &Guild) -> Guild {
        let open = Policy::default();
        let low = self.close(self.reserve(trained, 1), open).2;
        assert_eq!((low.demand, low.deliveries.len()), (1, 1));
        assert_eq!(low.offers.iter().map(|o| o.income).sum::<u32>(), 6);
        assert_eq!(low.offers.iter().map(|o| o.seconds).sum::<u32>(), 300);
        let high = self.reserve(trained, 16);
        let cut = self.alternative(high.clone());
        let mono = self
            .close(
                high.clone(),
                Policy {
                    stalls: 1,
                    published: 1,
                    ..open
                },
            )
            .2;
        let private = self
            .close(
                high.clone(),
                Policy {
                    published: 1,
                    ..open
                },
            )
            .2;
        let (next, day, trades) = self.close(high, open);
        assert!(day == cut);
        customers(&day, &trades);
        compare(&mono, &private, &trades);
        let width = self.width;
        println!("use width={width} requests=1,2 seconds=300,600 net=6,14 alternative=declined");
        println!("rivals width={width} price=10,7 wait=600,300 hidden=unchanged split=1,1");
        next
    }

    fn classify(&self, guild: &Guild) {
        let direct = self.close(self.reserve(guild, 16), Policy::default());
        let once = guild.classify(self.gpu, 0..2, 1, self.width).unwrap();
        let twice = guild.classify(self.gpu, 0..2, 2, self.width).unwrap();
        assert!(once.iter().all(|label| label.active && label.count == 1));
        assert!(twice.iter().all(|label| !label.active && label.count == 1));
        let repeated = self.close(self.reserve(guild, 16), Policy::default());
        assert!(direct == repeated);
        assert_eq!(direct.2.deliveries.len(), 1);
        let fourth = self.close(self.reserve(&direct.0, 16), Policy::default());
        assert_eq!(fourth.2.deliveries.len(), 2);
        assert_eq!(fourth.0.history().len(), 4);
        let width = self.width;
        println!("practice width={width} labels=2,0 next=equal days=4 deliveries=0,2,1,2");
    }

    fn reject(&self) {
        let mut malformed = vec![0; 1212];
        malformed[..12].copy_from_slice(&[1, 86400, 42, 2, 1, 2, 0, 1, 2, 3, 0, 0]);
        let rows = [malformed, vec![2, 4, 0], vec![1], vec![2, 4, 1, u32::MAX]];
        let result = self
            .gpu
            .society(Program::Repair, &rows, self.width)
            .unwrap();
        assert_eq!(
            result,
            vec![
                Err(Refusal::Range),
                Err(Refusal::Range),
                Err(Refusal::Invalid),
                Err(Refusal::Invalid)
            ]
        );
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let trial = Trial { gpu, width };
        let trained = trial.school();
        let trades = trial.appointments(&trained);
        trial.classify(&trades);
        trial.reject();
    }
}
