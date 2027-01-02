//! Reopen both markets in fresh processes under the same physical supervisor.
use hermeneutic_core::{
    LocalGpu,
    futures::{Census, Choice, Market, Order, Policy, Recipe},
};
use std::{
    ffi::OsStr,
    io::{self, Read, Write},
    process::{Command, Stdio},
};
#[path = "check_futures/compare.rs"]
mod compare;
#[path = "check_futures/door.rs"]
mod door;
#[path = "check_futures/handoff.rs"]
mod handoff;
#[path = "check_futures/social.rs"]
mod social;
#[path = "check_futures/trials.rs"]
mod trials;

const BASE: Recipe = Recipe {
    population: 100,
    seed: 91,
    fair: false,
};

// The external measurement build wraps these same calls. No time enters a command.
pub(crate) fn sample<T>(_name: &str, f: impl FnOnce() -> T) -> T {
    f()
}

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
    worker: &'a OsStr,
}

struct Path {
    social: social::Social,
    visit: Census,
    month: Census,
}

fn receipt(choice: Choice, story: &social::Social) -> Market {
    Market {
        choice,
        wage: story.wage,
        balances: [story.cash, story.creditor, story.payroll],
        debt: story.debt,
        refused: story.refused,
        quote: story.quote,
        judgment: story.judgment,
        tone: story.tone,
        listeners: story.listeners,
    }
}

fn bundle(world: &Census, s: &social::Social) -> Vec<u8> {
    let mut file = Vec::new();
    for blob in [&world.save(), &s.day3, &s.prefix, &s.archive] {
        file.extend(u32::try_from(blob.len()).unwrap().to_le_bytes());
        file.extend(blob);
    }
    file
}

fn same(left: &[u8], right: &[u8]) {
    assert_eq!(left.len(), right.len());
    assert_eq!(left.iter().zip(right).position(|(a, b)| a != b), None);
}

impl Trial<'_> {
    fn speak(&self, c: Choice) -> social::Social {
        social::play(self.gpu, self.width, c.kept(), c.report())
    }

    fn child(&self) {
        let mut file = Vec::new();
        io::stdin().lock().read_to_end(&mut file).unwrap();
        let (bytes, body) = file.split_first_chunk::<4>().unwrap();
        let n = u32::from_le_bytes(*bytes) as usize;
        let visit = Census::reopen(self.gpu, &body[..n], self.width).unwrap();
        let market = visit.market().unwrap();
        let story = self.speak(market.choice);
        assert_eq!(market, receipt(market.choice, &story));
        same(&bundle(&visit, &story), &file);
        let month = visit
            .advance(self.gpu, 30, Order::Reverse, self.width)
            .unwrap();
        io::stdout()
            .lock()
            .write_all(&bundle(&month, &story))
            .unwrap();
    }

    fn transfer(&self, bytes: &[u8], mode: Option<&str>) -> Vec<u8> {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg(self.worker)
            .args(mode)
            .arg(self.width.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        result.stdout
    }

    fn controlled(&self, root: &Census, policy: Policy) -> Path {
        let c = root.propose(self.gpu, policy, self.width).unwrap();
        let story = self.speak(c);
        let branch = root.bind(receipt(c, &story)).unwrap();
        let month = branch
            .advance(self.gpu, 30, Order::Forward, self.width)
            .unwrap();
        let visit = branch
            .advance(self.gpu, 15, Order::Reverse, self.width)
            .unwrap();
        let bytes = bundle(&visit, &story);
        compare::observe(&visit, &story);
        same(&bytes, &bundle(&visit, &story));
        let resumed = sample("restore", || {
            Census::reopen(self.gpu, &visit.save(), self.width)
        })
        .unwrap();
        assert_eq!(visit, resumed);
        let split = sample("advance", || {
            resumed.advance(self.gpu, 30, Order::Forward, self.width)
        })
        .unwrap();
        same(&month.save(), &split.save());
        let replay = sample("restart", || self.transfer(&bytes, None));
        same(&replay, &bundle(&month, &story));
        Path {
            social: story,
            visit,
            month,
        }
    }

    fn trial(&self) -> Vec<Vec<u8>> {
        let root = Census::found(self.gpu, BASE, self.width).unwrap();
        let common = root.save();
        let a = self.controlled(&root, Policy::Scheduled);
        let reopened = Census::reopen(self.gpu, &common, self.width).unwrap();
        let b = self.controlled(&reopened, Policy::Retain);
        same(&common, &root.save());
        compare::branches(&a, &b, self.width);
        compare::foreign(self, &root, &b);
        let mut reports = vec![bundle(&a.month, &a.social), bundle(&b.month, &b.social)];
        reports.extend(self.door(&b));
        reports.extend(self.autonomy());
        reports.extend(self.scales(&b));
        reports
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1).peekable();
    let worker = args.next().expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    let run = |width| Trial {
        gpu: &gpu,
        width,
        worker: &worker,
    };
    let pickup = args.next_if(|mode| mode == "pickup").is_some();
    if let Some(width) = args.next() {
        let child = run(width.to_str().unwrap().parse().unwrap());
        if pickup {
            return child.reopen_pickup();
        }
        return child.child();
    }
    let reports = |w| {
        if pickup {
            run(w).pickup()
        } else {
            run(w).trial()
        }
    };
    let first = reports(64);
    for width in [128, 256] {
        let next = reports(width);
        assert_eq!(first.len(), next.len());
        for (a, b) in first.iter().zip(&next) {
            same(a, b)
        }
    }
}
