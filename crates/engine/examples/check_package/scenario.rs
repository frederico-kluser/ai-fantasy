//! A and B run without the source checkout as a working directory. Restore
//! the exact pending command and separately the committed-but-unacknowledged cut.
use super::{
    client::{Client, directory},
    installation::Installations,
    reference::{Cases, Pathway},
};
use std::{fs, path::Path};

const READY: &str = "CAPS places=0,1,2,42 advance=1 report=0 service=0";
const PAUSED: &str = "CAPS places=0,1,2,42 advance=0 report=1 service=0";

fn closed_api(c: &mut Client) {
    let before = c.live();
    for line in [
        "GENERATE 98713",
        "SET cash 300",
        "FORMULA 0",
        "CALIBRATE",
        "EXPORT actor 3",
        "EXPORT module",
        "EXPORT recipe",
        "SAVE ../0",
        "OPEN world.hcu",
        "@4",
        "NEXT 1 1 1 0",
        "REPORT 1 2 1 arrived 14400",
        "DAY primary",
    ] {
        assert_eq!(c.ask(line), "ERR");
    }
    assert_eq!(c.ask(&"x".repeat(257)), "ERR");
    assert!(c.live() == before);
}

fn paused(c: &mut Client, path: &Pathway, other: &Pathway) {
    assert_eq!(c.ask("CAPS"), PAUSED);
    assert_eq!(c.ask("WAIT"), path.walk);
    let key = path
        .walk
        .split_whitespace()
        .skip(1)
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(c.ask(&format!("NEXT {key} 0")), path.walk);
    assert_eq!(c.ask(&format!("NEXT {key} 1")), "END");
    let before = c.live();
    assert_eq!(c.ask("DAY"), "ERR");
    assert_eq!(c.ask(&other.report), "ERR");
    assert_eq!(c.ask(&path.report.replace("14400", "14401")), "ERR");
    assert!(before == c.live());
    assert_eq!(c.ask(&path.report), path.event);
    assert_eq!(c.ask(&format!("NEXT {key} 1")), path.event);
    assert_eq!(c.ask(&format!("NEXT {key} 2")), "END");
    assert!(c.live() == path.paid);
}

fn conclude(mut c: Client, path: &Pathway) {
    let opposite = if path.report.contains("blocked") {
        path.report.replace("blocked", "arrived")
    } else {
        path.report.replace("arrived", "blocked")
    };
    assert_eq!(c.ask("CAPS"), READY);
    assert_eq!(c.ask(&path.report), path.event);
    assert_eq!(c.ask(&opposite), "ERR");
    assert!(c.live() == path.paid);
    assert_eq!(c.ask("DAY"), "DAY 2 172800");
    assert_eq!(c.ask("DAY"), "DAY 3 259200");
    assert_eq!(c.ask(&path.report), path.event);
    assert!(c.live() == path.end);
    c.finish()
}

fn restored(server: &Path, width: u32, cut: &[u8], child: bool) -> Client {
    let work = directory("restore");
    fs::write(work.join("save.hcu"), cut).unwrap();
    let options = if child {
        &["--resume", "--fork", "2"][..]
    } else {
        &["--resume"][..]
    };
    Client::start(server, width, work, options)
}

fn first(server: &Path, width: u32, cases: &Cases) -> (Vec<u8>, Vec<u8>) {
    let mut a = Client::start(server, width, directory("first"), &[]);
    assert_eq!(a.ask("CAPS"), READY);
    assert_eq!(
        a.ask("STATUS"),
        "STATUS branch=1 day=0 now=0 player=0 active=none pending=0"
    );
    closed_api(&mut a);
    assert_eq!(
        a.ask("LOCATE 0 42"),
        "STATUS branch=1 day=0 now=0 player=0 active=42 pending=0"
    );
    assert_eq!(a.ask("WAIT"), cases.walk);
    let cut = a.save();
    assert!(cut == cases.wait);
    paused(&mut a, &cases.arrival, &cases.blocked);
    conclude(a, &cases.arrival);
    let mut branch = restored(server, width, &cut, true);
    paused(&mut branch, &cases.blocked, &cases.arrival);
    let paid = branch.save();
    conclude(branch, &cases.blocked);
    (cut, paid)
}

pub(super) fn exercise(pair: &Installations, width: u32, cases: &Cases) {
    let (cut, paid) = first(&pair.server_a(), width, cases);
    pair.transfer().unwrap();
    assert!(!pair.server_a().exists());
    let server = pair.server_b();
    let mut b = restored(&server, width, &cut, false);
    assert!(b.live() == cut);
    paused(&mut b, &cases.arrival, &cases.blocked);
    conclude(b, &cases.arrival);
    let mut branch = restored(&server, width, &cut, true);
    paused(&mut branch, &cases.blocked, &cases.arrival);
    conclude(branch, &cases.blocked);
    let work = directory("continue");
    fs::write(work.join("live.hcu"), paid).unwrap();
    let after = Client::start(&server, width, work, &["--continue"]);
    conclude(after, &cases.blocked);
    pair.verify().unwrap();
}
