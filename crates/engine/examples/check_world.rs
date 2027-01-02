//! EXE-01. One paid cut, two physical answers and two independent restarts.
use hermeneutic_core::{
    LocalGpu, Refusal,
    clock::{Clock, Resolution},
    delegation::{Control, Origin},
    futures::{Census, Choice, Market, Order, Policy, Recipe},
    game::{ActionKey, WalkOutcome, WalkReply, session::Cause},
    pickup::{Ledger, Stage, Status},
    prices::Prices,
    resident::Need,
    society::SocietyError,
    world::{self, Archive, World},
    world_map::WorldMap,
};
use std::{
    ffi::OsStr,
    io::{self, Write},
    process::{Command, Stdio},
};

#[path = "check_futures/door/purchase.rs"]
mod purchase;
#[path = "check_futures/social.rs"]
mod social;
#[path = "check_world/verify.rs"]
mod verify;

const PROFILE: u64 = 0x48435531_00000001;
const BASE: Recipe = Recipe {
    population: 100,
    seed: 91,
    fair: false,
};
const DAY: u32 = 15 * 86_400;
const PAY: u32 = DAY + 400;
const ARRIVE: u64 = (DAY + 408) as u64;
const HOLD: u32 = 15030;
const PAYMENT: u32 = 15031;
const KEY: ActionKey = ActionKey {
    branch: 2,
    revision: 15400,
    id: 15408,
};

struct Input {
    cash: u32,
    seller: u32,
    hunger: Need,
    price: u32,
}
struct Run<'a>(&'a LocalGpu, u32);
struct Purchase {
    ledger: Ledger,
    prices: Prices,
    map: WorldMap<'static>,
    clock: Clock,
    prefix: [Resolution; 2],
}

fn receipt(choice: Choice, s: &social::Social) -> Market {
    Market {
        choice,
        wage: s.wage,
        balances: [s.cash, s.creditor, s.payroll],
        debt: s.debt,
        refused: s.refused,
        quote: s.quote,
        judgment: s.judgment,
        tone: s.tone,
        listeners: s.listeners,
    }
}

impl Purchase {
    fn bound(&self, market: Market, s: social::Social) -> world::Purchase<'_> {
        let origin = Origin {
            key: KEY,
            order: HOLD,
            operation: 15040,
            objective: 15021,
            from: 3,
            map: self.map,
            pass: None,
            control: Control::Delegated,
            ledger: &self.ledger,
            clock: &self.clock,
        };
        world::Purchase {
            market,
            records: vec![s.day3, s.prefix, s.archive],
            grants: self.prefix,
            origin,
            prices: &self.prices,
        }
    }
}

impl Run<'_> {
    fn sale(&self, visit: &Census, price: u32) -> Purchase {
        let buyer = visit.day(7, 15).unwrap();
        self.purchase(&Input {
            cash: buyer.accounts()[0],
            seller: visit.day(9, 15).unwrap().accounts()[0],
            hunger: buyer.hunger(),
            price,
        })
    }

    fn story(&self, c: Choice) -> social::Social {
        social::play(self.0, self.1, c.kept(), c.report())
    }

    fn compare(&self, worker: &OsStr, cut: &[u8], expected: &[u8]) {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg(worker)
            .arg(self.1.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(cut).unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        assert!(result.stdout == expected);
    }

    fn parent(&self, worker: &OsStr) -> Vec<u8> {
        let root = Census::found(self.0, BASE, self.1).unwrap();
        let choice = root.propose(self.0, Policy::Retain, self.1).unwrap();
        let story = self.story(choice);
        let market = receipt(choice, &story);
        let visit = root
            .bind(market)
            .unwrap()
            .advance(self.0, 15, Order::Forward, self.1)
            .unwrap();
        let p = self.sale(&visit, story.quote);
        let mut world =
            World::start(self.0, PROFILE, visit, p.bound(market, story), self.1).unwrap();
        let cut = world.save().unwrap();
        self.reject(&cut);
        let (direct, closed) = self.branches(&mut world, Order::Forward);
        self.compare(worker, &cut, &direct);
        self.compare(worker, &closed, &closed);
        println!(
            "world width={} days=15 pending=1 restart=equal branches=3/4 isolated=1",
            self.1
        );
        println!(
            "continuation width={} days=30 replies=arrived/door consumed=1296409/1296411 replay=equal",
            self.1
        );
        direct
    }

    fn child(&self) {
        let archive = Archive::read(self.0, PROFILE, io::stdin().lock(), self.1).unwrap();
        let choice = archive.census().market().unwrap().choice;
        let story = self.story(choice);
        let p = self.sale(archive.census(), story.quote);
        let mut world = archive
            .resume(p.bound(receipt(choice, &story), story))
            .unwrap();
        let bytes = if world.month().is_some() {
            let before = world.save().unwrap();
            let report = world.walk().receipt().unwrap().report;
            assert_eq!(
                world.answer(report).unwrap().notice.cause,
                Some(Cause::Door)
            );
            assert!(before == world.save().unwrap());
            before
        } else {
            self.branches(&mut world, Order::Reverse).0
        };
        io::stdout().lock().write_all(&bytes).unwrap();
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    if let Some(arg) = args.next() {
        let width = arg.to_str().unwrap().parse().unwrap();
        assert!(matches!(width, 64 | 128 | 256) && args.next().is_none());
        return Run(&gpu, width).child();
    }
    let baseline = Run(&gpu, 64).parent(&worker);
    for width in [128, 256] {
        assert!(Run(&gpu, width).parent(&worker) == baseline);
    }
}
