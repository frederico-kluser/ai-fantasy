//! MVP-01. Two bounded runs of the same external consumer, same installed
//! server and same held-out colony. Never link this coordinator into hc-game.
use hermeneutic_core::{
    LocalGpu,
    households::Market,
    package::{Origin, Session},
};
use observations::Record;
use std::path::PathBuf;

#[path = "check_society/autonomy.rs"]
pub mod autonomy;
#[path = "check_package/client.rs"]
mod client;
#[path = "check_society/continuation.rs"]
mod continuation;
#[path = "check_society/focus.rs"]
mod focus;
#[path = "check_society/game.rs"]
mod game;
#[path = "check_package/installation.rs"]
mod installation;
#[path = "check_households/map.rs"]
pub mod map;
#[path = "check_society/observations.rs"]
mod observations;

use installation::Installations;

fn routine(gpu: &mut LocalGpu, width: u32, image: &[u8]) -> (Vec<u8>, String) {
    let start = Origin::read(image).unwrap();
    let mut session = Session::open(gpu, width, image).unwrap();
    let mut first = None;
    for day in 1..=30 {
        let reply = session.apply(gpu, "DAY").unwrap();
        assert_eq!(reply, (format!("DAY {day} {}", day * 86400), true));
        if day == 1 {
            first = Some(session.private().month().clone());
        }
    }
    let end = session.private().month();
    assert_eq!(end.days().len(), 30);
    let summary = autonomy::prove(gpu, width, start.market(), &first.unwrap(), end);
    (session.save().unwrap(), summary)
}

fn compare(pair: &Installations, width: u32, image: &[u8], plan: &str) {
    let guard = pair.server_a().with_file_name("hc-guard");
    let mut gpu = LocalGpu::open(guard, "").unwrap();
    let mut record = Record::new(width);
    if plan == "autonomy" {
        let (expected, summary) = routine(&mut gpu, width, image);
        game::autonomous(pair, width, &mut record, &expected);
        let sizes = game::visit(pair, width, &mut record, image, &expected);
        record.finish(&(summary + &sizes));
        println!(
            "autonomy width={width} seed=98713 days=30 balances=30 news=confirmed focus=exact"
        );
    } else {
        let cases = continuation::prove(&mut gpu, width, image);
        game::restore(pair, width, &mut record, &cases);
        record.finish(&cases.measures);
        println!(
            "continuation width={width} seed=98713 days=30 branches=2 pending=exact replay=exact"
        );
    }
    pair.verify().unwrap();
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("creator worker");
    let play = PathBuf::from(args.next().expect("restricted worker"));
    let server = PathBuf::from(args.next().expect("server"));
    let plan = args.next().unwrap().into_string().unwrap();
    assert!(matches!(plan.as_str(), "autonomy" | "continuation") && args.next().is_none());
    let creator = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let market = map::seeded(&creator, width, 98713);
        let image = Origin::seal(&market).unwrap();
        assert!(Origin::read(&image).unwrap().market() == &market);
        let pair = Installations::new(&play, &server, &image, width).unwrap();
        compare(&pair, width, &image, &plan);
    }
}
