//! Two direct futures of the same supervised, paused village. Only the
//! trusted test coordinator receives their private records.
use hermeneutic_core::{
    LocalGpu,
    game::PendingWalk,
    households::{Custody, Day, Decision, Issue, Receipt, Response, Ticket},
    package::{Session, transactions},
    repair::month::Month,
    world::Error,
};
use std::fmt::Write;

#[path = "continuation/audit.rs"]
mod audit;
#[path = "continuation/checks.rs"]
mod checks;
#[path = "continuation/measure.rs"]
mod measure;

const CUT: usize = 15;
const DAY: u32 = 86_400;

pub(super) struct Futures {
    pub(super) midnight: Vec<u8>,
    pub(super) pending: Vec<u8>,
    pub(super) arrival: Pathway,
    pub(super) blocked: Pathway,
    pub(super) measures: String,
}

pub(super) struct Pathway {
    pub(super) cut: Vec<u8>,
    pub(super) walk: String,
    pub(super) report: String,
    pub(super) event: String,
    pub(super) paid: Vec<u8>,
    pub(super) end: Vec<u8>,
}

fn close(gpu: &mut LocalGpu, game: &mut Session, n: usize) {
    let (reply, changed) = game.apply(gpu, "DAY").unwrap();
    let now = n * DAY as usize;
    assert_eq!(reply, format!("DAY {n} {now}"));
    assert!(changed && game.private().pending().is_none());
    assert_eq!(game.private().month().days().len(), n);
    let site = match n {
        5 => "1",
        10 | 20 => "none",
        15 => "42",
        _ => return,
    };
    let before = game.private().month().clone();
    let branch = game.private().branch();
    let line = format!("LOCATE 0 {site}");
    let status =
        format!("STATUS branch={branch} day={n} now={now} player=0 active={site} pending=0");
    assert_eq!(game.apply(gpu, &line).unwrap(), (status, true));
    assert!(game.private().month() == &before);
}

fn request(gpu: &mut LocalGpu, game: &mut Session) -> String {
    let (walk, changed) = game.apply(gpu, "WAIT").unwrap();
    assert!(
        changed && game.private().pending().is_some(),
        "no paid journey after day 15"
    );
    let key = game.private().pending().unwrap().key();
    let id = format!("{} {} {}", key.branch, key.revision, key.id);
    assert_eq!(
        game.apply(gpu, &format!("NEXT {id} 0")).unwrap(),
        (walk.clone(), false)
    );
    assert!(matches!(game.apply(gpu, "DAY"), Err(Error::Format)));
    walk
}

fn reply(gpu: &mut LocalGpu, game: &mut Session, blocked: bool) -> checks::Messages {
    let trip = game.private().pending().unwrap();
    let schedule = game.private().month().guild().market().schedule();
    let who = schedule
        .people()
        .iter()
        .find(|p| p.account.id == trip.actor())
        .unwrap();
    let expected = checks::journey(trip, who.place, blocked).unwrap();
    assert_eq!(
        game.apply(gpu, "WAIT").unwrap(),
        (expected.walk.clone(), false)
    );
    // Even the same outcome from the other branch is foreign.
    let foreign = if blocked { "1 19" } else { "2 20" };
    let wrong = format!("REPORT {foreign} 16 arrived {}", checks::arrival());
    assert!(matches!(game.apply(gpu, &wrong), Err(Error::Format)));
    assert_eq!(
        game.apply(gpu, &expected.report).unwrap(),
        (expected.event.clone(), true)
    );
    assert!(game.private().pending().is_none());
    expected
}

fn replay(gpu: &mut LocalGpu, game: &mut Session, m: &checks::Messages, bytes: &[u8]) {
    assert_eq!(
        game.apply(gpu, &m.report).unwrap(),
        (m.event.clone(), false)
    );
    let opposite = if m.report.contains("blocked") {
        m.report.replace("blocked", "arrived")
    } else {
        m.report.replace("arrived", "blocked")
    };
    assert!(matches!(game.apply(gpu, &opposite), Err(Error::Format)));
    assert!(game.save().unwrap() == bytes);
}

fn advance(gpu: &mut LocalGpu, game: &mut Session, blocked: bool) -> Pathway {
    let cut = game.save().unwrap();
    let messages = reply(gpu, game, blocked);
    let paid = game.save().unwrap();
    replay(gpu, game, &messages, &paid);
    for n in CUT + 2..=30 {
        close(gpu, game, n);
    }
    let end = game.save().unwrap();
    replay(gpu, game, &messages, &end);
    assert!(matches!(game.apply(gpu, "DAY"), Err(Error::Format)));
    Pathway {
        cut,
        walk: messages.walk,
        report: messages.report,
        event: messages.event,
        paid,
        end,
    }
}

pub(super) fn prove(gpu: &mut LocalGpu, width: u32, image: &[u8]) -> Futures {
    let mut a = Session::open(gpu, width, image).unwrap();
    for n in 1..=CUT {
        close(gpu, &mut a, n);
    }
    let midnight = a.save().unwrap();
    let origin = a.private().month().clone();
    let walk = request(gpu, &mut a);
    assert!(a.private().month() == &origin);
    let pending = a.save().unwrap();
    let trip = a.private().pending().unwrap();
    let mut b = a.clone();
    let arrival = advance(gpu, &mut a, false);
    assert!(arrival.cut == pending && arrival.walk == walk);
    assert!(b.save().unwrap() == pending);
    b.fork(2).unwrap();
    assert!(b.private().month() == &origin);
    let blocked = advance(gpu, &mut b, true);
    assert!(blocked.cut != pending && blocked.paid != arrival.paid && blocked.end != arrival.end);
    let control = a.private().month();
    let other = b.private().month();
    let ticket = audit::compare(control, other, trip);
    let mut measures = measure::journey(trip, ticket, midnight.len(), pending.len());
    measure::path(&mut measures, image, control, &arrival, ticket.buyer);
    measure::path(&mut measures, image, other, &blocked, ticket.buyer);
    Futures {
        midnight,
        pending,
        arrival,
        blocked,
        measures,
    }
}
