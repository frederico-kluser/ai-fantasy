//! OFC-03. A conversation can change a later paid repair in another home.
use hermeneutic_core::{
    LocalGpu, Refusal,
    households::{Day, Market, Response, Terms},
    repair::{
        Counter, Guild, Round,
        quality::{Bid, Choice, Conditions, Failure, Inspection, Reason, Work},
    },
    society::Program,
    world_map::authored::Home,
};
#[path = "check_quality/choice.rs"]
mod choice;
#[path = "check_quality/cuts.rs"]
mod cuts;
#[path = "check_quality/histories.rs"]
mod histories;
#[path = "check_quality/indicators.rs"]
mod indicators;
#[path = "check_households/map.rs"]
mod map;
#[path = "check_quality/news.rs"]
mod news;

use cuts::Cut;
use indicators::Indicators;

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let requested = indicators::requested(args).expect("hc-guard [--indicators]");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    let mut extra = Vec::new();
    for width in [64, 128, 256] {
        let trial = Trial { gpu, width };
        let mut data = Indicators::new(width);
        let first = trial.histories(&mut data);
        trial.news(&first, &mut data);
        trial.guards();
        println!(
            "choice width={width} informed=trust silent=price capped=budget delayed=wait empty=refused"
        );
        println!(
            "quality width={width} training=isolated material=isolated histories=3 rework=paid seconds=300"
        );
        println!(
            "news width={width} source=one correction=linked unrelated=unchanged directions=2 unserved=no_fact"
        );
        assert_eq!(data.rows.len(), 9);
        if requested {
            extra.extend(data.rows);
        }
    }
    for row in extra {
        println!("{row}");
    }
}
