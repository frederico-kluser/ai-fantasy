//! The player only deals with the line protocol. The trusted test coordinator
//! handles the filesystem, observes costs and compares complete histories.
use super::{
    client::{Client, directory},
    continuation::{Futures, Pathway},
    focus,
    installation::Installations,
    observations::Record,
};
use hermeneutic_core::package::transactions;
use std::{fmt::Write, fs, path::Path};

const CLOSED: &str = "CAPS places=0,1,2,42 advance=0 report=0 service=0";
const PAUSED: &str = "CAPS places=0,1,2,42 advance=0 report=1 service=0";

fn day(c: &mut Client, n: u32) {
    assert_eq!(c.ask("DAY"), format!("DAY {n} {}", n * 86400));
}

fn finish(mut c: Client) -> Vec<u8> {
    let end = c.live();
    assert_eq!(c.ask("CAPS"), CLOSED);
    assert_eq!(c.ask("DAY"), "ERR");
    assert_eq!(c.ask("WAIT"), "ERR");
    assert!(c.live() == end);
    c.finish();
    end
}

pub(super) fn autonomous(pair: &Installations, width: u32, r: &mut Record, expected: &[u8]) {
    let dir = directory("autonomous");
    let mut c = r.time("start", || Client::start(&pair.server_a(), width, dir, &[]));
    r.time("month", || {
        for n in 1..=30 {
            day(&mut c, n);
        }
    });
    let end = finish(c);
    assert!(end == expected);
    r.cut("autonomy", &end);
    pair.transfer().unwrap();
}

fn locate(c: &mut Client, r: &mut Record, n: u32, site: &str, branch: u32) {
    let line = format!("LOCATE 0 {site}");
    let status = r.time("locate", || c.ask(&line));
    let now = n * 86400;
    assert_eq!(
        status,
        format!("STATUS branch={branch} day={n} now={now} player=0 active={site} pending=0")
    );
    assert_eq!(c.ask(&line), status);
}

fn snapshot(c: &mut Client, r: &mut Record, slot: u8) -> Vec<u8> {
    let line = format!("SAVE {slot}");
    assert_eq!(r.time("save", || c.ask(&line)), format!("SAVED {slot}"));
    assert_eq!(c.ask(&line), "ERR");
    c.saved(slot)
}

fn normal_trip(c: &mut Client, r: &mut Record) {
    let walk = r.time("pause", || c.ask("WAIT"));
    assert_eq!(c.ask("CAPS"), PAUSED);
    assert_eq!(c.ask("WAIT"), walk);
    let pending = snapshot(c, r, 1);
    r.cut("pending", &pending);
    let fields: Vec<_> = walk.split(' ').collect();
    let ["WALK", "1", revision, id, actor, _, "42", _, at, _] = fields.as_slice() else {
        panic!("no delegable trip at the day fifteen checkpoint");
    };
    let report = format!("REPORT 1 {revision} {id} arrived {at}");
    let event = r.time("report", || c.ask(&report));
    assert_eq!(
        event,
        format!("EVENT 1 {revision} {id} 2 arrived {actor} 42 {at}")
    );
    assert_eq!(c.ask(&report), event);
}

fn query(c: &mut Client, r: &mut Record, n: u32) {
    let before = c.live();
    let status = r.time("status", || c.ask("STATUS"));
    let expected = format!("STATUS branch=1 day={n} now={} player=0 ", n * 86400);
    assert!(status.starts_with(&expected) && status.ends_with(" pending=0"));
    assert_eq!(r.time("status", || c.ask("STATUS")), status);
    assert!(before == c.live());
}

fn observe(c: &mut Client, r: &mut Record) -> String {
    let mut sizes = format!("history day0={}", c.live().len());
    for n in 1..=30 {
        if n == 16 {
            normal_trip(c, r);
        } else {
            r.time("day", || day(c, n));
        }
        match n {
            5 => locate(c, r, n, "1", 1),
            10 | 20 => locate(c, r, n, "none", 1),
            15 => {
                locate(c, r, n, "42", 1);
                let cut = snapshot(c, r, 0);
                r.cut("midnight", &cut);
            }
            _ => {}
        }
        query(c, r, n);
        if n % 5 == 0 {
            write!(&mut sizes, " day{n}={}", c.live().len()).unwrap();
        }
    }
    sizes.push('\n');
    sizes
}

pub(super) fn visit(
    pair: &Installations,
    width: u32,
    r: &mut Record,
    image: &[u8],
    expected: &[u8],
) -> String {
    assert!(!pair.server_a().exists());
    let dir = directory("observed");
    let mut c = r.time("start", || Client::start(&pair.server_b(), width, dir, &[]));
    let sizes = observe(&mut c, r);
    let end = finish(c);
    let original = transactions(image, expected).unwrap();
    let seen = transactions(image, &end).unwrap();
    assert!(focus::same(&original, &seen));
    r.cut("arrival", &end);
    sizes
}

fn resume(server: &Path, width: u32, r: &mut Record, path: &Pathway) -> Client {
    let dir = directory("resume");
    r.time("copy", || {
        fs::write(dir.join("save.hcu"), &path.cut).unwrap()
    });
    let mut c = r.time("resume", || {
        Client::start(server, width, dir, &["--resume"])
    });
    assert_eq!(c.ask("CAPS"), PAUSED);
    assert!(c.live() == path.cut && c.save() == path.cut);
    assert_eq!(c.ask("WAIT"), path.walk);
    assert_eq!(c.ask("DAY"), "ERR");
    c
}

fn answer(c: &mut Client, r: &mut Record, path: &Pathway, other: &Pathway) {
    let key = path
        .walk
        .split(' ')
        .skip(1)
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let next = |pos| format!("NEXT {key} {pos}");
    assert_eq!(c.ask(&next(0)), path.walk);
    assert_eq!(c.ask(&next(1)), "END");
    assert_eq!(c.ask(&other.report), "ERR");
    assert!(c.live() == path.cut);
    let reply = r.time("report", || c.ask(&path.report));
    assert_eq!(reply, path.event);
    assert_eq!(c.ask(&next(1)), path.event);
    assert_eq!(c.ask(&next(2)), "END");
    assert_eq!(r.time("retry", || c.ask(&path.report)), path.event);
    let opposite = other.report.split(' ').nth(4).unwrap();
    let conflict = path
        .report
        .replace(path.report.split(' ').nth(4).unwrap(), opposite);
    assert_ne!(conflict, path.report);
    assert_eq!(c.ask(&conflict), "ERR");
    assert!(c.live() == path.paid);
}

fn advance(mut c: Client, r: &mut Record, path: &Pathway, branch: u32) {
    for n in 17..=30 {
        r.time("day", || day(&mut c, n));
        if n == 20 {
            locate(&mut c, r, n, "none", branch);
        }
    }
    assert_eq!(c.ask(&path.report), path.event);
    assert!(finish(c) == path.end);
}

pub(super) fn restore(pair: &Installations, width: u32, r: &mut Record, cases: &Futures) {
    r.cut("midnight", &cases.midnight);
    r.cut("pending", &cases.pending);
    assert!(cases.pending == cases.arrival.cut && cases.pending != cases.blocked.cut);
    let mut a = resume(&pair.server_a(), width, r, &cases.arrival);
    answer(&mut a, r, &cases.arrival, &cases.blocked);
    advance(a, r, &cases.arrival, 1);
    r.cut("arrival", &cases.arrival.end);
    pair.transfer().unwrap();
    assert!(!pair.server_a().exists());
    let mut b = resume(&pair.server_b(), width, r, &cases.blocked);
    answer(&mut b, r, &cases.blocked, &cases.arrival);
    advance(b, r, &cases.blocked, 2);
    r.cut("blocked", &cases.blocked.end);
}
