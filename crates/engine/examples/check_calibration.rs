//! CAL-02. One adjustment, two held-out villages and a paired crisis control.
use hermeneutic_core::{
    LocalGpu,
    households::{Day, Market, Terms},
    parameters::calibration::Approved,
    repair::month::Month,
};

#[path = "check_calibration/audit.rs"]
mod audit;
#[path = "check_calibration/contrast.rs"]
mod contrast;
#[path = "check_calibration/evidence.rs"]
mod evidence;
#[path = "check_calibration/indicators.rs"]
mod indicators;
#[path = "check_calibration/map.rs"]
pub mod map;

const TERMS: Terms = Terms {
    hours: 3,
    cycles: 16,
    calls: [200, 60, 60],
    minimum_skill: 0,
    learned: true,
};
const CRISIS: u64 = 98641;
const SEEDS: [u64; 3] = [98631, 98639, CRISIS];

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
    approval: Approved,
}

impl<'a> Trial<'a> {
    fn screen(gpu: &'a LocalGpu, width: u32) -> Self {
        let approval = map::calibrate(gpu, width);
        let cash = approval.values().cash;
        assert_eq!(cash, 1_000_000);
        println!(
            "budget width={width} cash=43200,1000000 attempts=2 payroll=720,16666 full=stock,stock accepted={cash} full_meals=exhausted"
        );
        Self {
            gpu,
            width,
            approval,
        }
    }

    fn advance(&self, start: Market, days: usize) -> Month {
        let mut month = Month::open(start, TERMS).unwrap();
        for _ in 0..days {
            month = month.advance(self.gpu, self.width).unwrap();
        }
        assert_eq!(month.days().len(), days);
        assert_eq!(month.accounts().len(), days);
        let guild = month.guild();
        assert_eq!(guild.history().len(), days);
        assert_eq!(guild.inspections().len(), days);
        assert_eq!(guild.conversations().len(), days);
        assert_eq!(guild.market().schedule().clock().now, days as u64 * 86400);
        month
    }

    fn paired(&self, crisis: &Market, month: &Month, report: &mut audit::Report) -> Month {
        let width = self.width;
        let normal = map::calibrated(self.gpu, width, self.approval, CRISIS, false);
        let shortage = contrast::formation(crisis, &normal);
        let control = self.advance(normal.clone(), 1);
        audit::balance(&normal, &control.days()[0], &control.accounts()[0]);
        let pair = contrast::compare(month, &control, shortage);
        report.contrast(width, pair);
        println!("contrast width={width} seed={CRISIS} day=1 missing={shortage} home=25");
        control
    }

    fn run(&self, report: &mut audit::Report) -> Vec<Month> {
        let width = self.width;
        let mut results = Vec::new();
        for seed in SEEDS {
            let crisis = seed == CRISIS;
            let start = map::calibrated(self.gpu, width, self.approval, seed, crisis);
            let month = self.advance(start.clone(), 30);
            report.read(width, seed, &start, &month);
            println!(
                "calibration width={width} seed={seed} days=30 shifts=90 balances=30 first=payment validation=passed"
            );
            results.push(month);
            if crisis {
                let control = self.paired(&start, results.last().unwrap(), report);
                results.push(control);
            }
        }
        results
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let export = indicators::requested(args).expect("optional --indicators");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    let mut report = audit::Report::default();
    let reference = Trial::screen(gpu, 64).run(&mut report);
    for width in [128, 256] {
        let repeat = Trial::screen(gpu, width).run(&mut report);
        assert_eq!(reference, repeat);
    }
    if export {
        report.print();
    }
}
