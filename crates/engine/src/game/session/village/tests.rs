//! Wire and receipt checks only. Choices, movement and settlement require the device.
use super::*;
use crate::{
    game::session::{Cause, Kind, Notice, Route},
    households::{Market, Terms},
};
const WALK: &str = "WALK 1 1 1 1 0 42 14360 14400 7";
const REPLY: &str = "REPORT 1 1 1 arrived 14400";
const EVENT: &str = "EVENT 1 1 1 2 arrived 1 42 14400";

pub(super) fn unavailable() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

fn origin() -> Month {
    Month::open(
        Market::repair_samples().0,
        Terms {
            hours: 3,
            cycles: 16,
            calls: [200, 60, 60],
            minimum_skill: 0,
            learned: true,
        },
    )
    .unwrap()
}

fn start() -> Village {
    let bind = binding(START, HOME, Mode::Engine);
    let caps = bind
        .catalog(&SITES, false, &[1, 0, 0, 0, 0, 1, 0, 0, 4, 0, 1, 2, 42])
        .unwrap();
    Village::initial(origin(), caps)
}

fn issued() -> Village {
    let mut world = start();
    let quote = Market::repair_samples().1.quotes()[1];
    let trip = Trip {
        ticket: quote.ticket.unwrap(),
        path: Itinerary {
            from: 0,
            to: 42,
            departure: 14360,
            arrival: 14400,
            routes: vec![7],
        },
    };
    let key = ActionKey {
        branch: 1,
        revision: 1,
        id: 1,
    };
    let bind = binding(key, HOME, Mode::Delegated);
    world.caps = bind
        .catalog(&SITES, true, &[2, 0, 0, 0, 0, 0, 1, 0, 4, 0, 1, 2, 42])
        .unwrap();
    let notice = Notice {
        actor: 1,
        at: 14360,
        place: 0,
        kind: Kind::Departure,
        cause: None,
        route: Some(Route {
            destination: 42,
            duration: 40,
            deadline: 14400,
            edges: vec![7],
        }),
    };
    world.visits.push(Visit::issue(key, trip, notice).unwrap());
    world.revision = 1;
    world
}

fn query(world: &mut Village, line: &str, expected: &str) {
    let saved = world.clone();
    assert_eq!(
        world.apply(&unavailable(), line, 17),
        Ok((expected.to_owned(), false))
    );
    assert_eq!(*world, saved);
}

fn refused(world: &mut Village, line: &str) {
    let saved = world.clone();
    assert!(world.apply(&unavailable(), line, 17).is_err(), "{line}");
    assert_eq!(*world, saved);
}

#[test]
fn given_no_device_when_opening_or_mutating_then_keep_the_private_cut_intact() {
    assert!(Village::open(&unavailable(), origin(), 17).is_err());
    let mut world = start();
    assert_eq!(format!("{world:?}"), "Village { .. }");
    assert_eq!(world.month(), &origin());
    refused(&mut world, "LOCATE 2 0");
    refused(&mut world, "LOCATE 1 none");
    refused(&mut world, "DAY");
    refused(&mut world, "WAIT");
    assert!(world.fork(2).is_err());
}

#[test]
fn given_an_authorized_cut_when_querying_then_keep_the_focus_and_omit_financial_data() {
    let mut world = start();
    let status = "STATUS branch=1 day=0 now=0 player=0 active=none pending=0";
    query(&mut world, "STATUS", status);
    query(&mut world, "LOCATE 0 none", status);
    query(
        &mut world,
        "CAPS",
        "CAPS places=0,1,2,42 advance=1 report=0 service=0",
    );
    refused(&mut world, REPLY);
    refused(&mut world, "NEXT 1 1 1 0");
    world.focus.active = Some(0);
    query(
        &mut world,
        "LOCATE 0 0",
        "STATUS branch=1 day=0 now=0 player=0 active=0 pending=0",
    );
}

#[test]
fn given_invalid_frames_when_parsing_then_never_normalize_or_advance() {
    let mut world = start();
    refused(&mut world, "");
    refused(&mut world, "DAY\n");
    refused(&mut world, " STATUS");
    refused(&mut world, "STATUS ");
    refused(&mut world, "LOCATE  0 none");
    refused(&mut world, "LOCATE 01 none");
    refused(&mut world, "LOCATE +1 none");
    refused(&mut world, "LOCATE 4294967296 none");
    refused(&mut world, "LOCATE 2 nône");
    refused(&mut world, "REPORT 1 1 1 door 14400");
    refused(&mut world, "REPORT 1 1 1 blocked -1");
    refused(&mut world, "NEXT 1 1 1 18446744073709551616");
    refused(&mut world, &"A".repeat(257));
    refused(&mut world, "EDIT 1");
}

#[test]
fn given_a_departure_when_paused_then_only_the_issued_cursor_and_deadline_are_valid() {
    let mut world = issued();
    query(&mut world, "WAIT", WALK);
    query(&mut world, "NEXT 1 1 1 0", WALK);
    query(&mut world, "NEXT 1 1 1 1", "END");
    query(
        &mut world,
        "CAPS",
        "CAPS places=0,1,2,42 advance=0 report=1 service=0",
    );
    query(
        &mut world,
        "STATUS",
        "STATUS branch=1 day=0 now=14360 player=0 active=none pending=1",
    );
    refused(&mut world, "NEXT 1 1 1 2");
    refused(&mut world, "NEXT 1 1 2 0");
    refused(&mut world, "NEXT 2 1 1 0");
    refused(&mut world, "DAY");
    refused(&mut world, "REPORT 1 1 1 blocked 14359");
    refused(&mut world, "REPORT 1 1 1 blocked 14399");
    refused(&mut world, "REPORT 1 1 1 arrived 14401");
    refused(&mut world, "REPORT 2 1 1 blocked 14400");
    refused(&mut world, "REPORT 1 2 1 arrived 14400");
    refused(&mut world, REPLY);
}

#[test]
fn given_a_child_when_reopening_then_reissue_only_its_own_pending_walk() {
    let parent = issued();
    let mut world = parent.clone();
    assert!(world.fork(0).is_err());
    assert!(world.fork(1).is_err());
    assert_eq!(parent, world);
    world.fork(4).unwrap();
    assert_eq!(world.branch(), 4);
    assert_eq!(world.pending().unwrap().key().revision, 2);
    query(
        &mut world,
        "NEXT 4 2 1 0",
        "WALK 4 2 1 1 0 42 14360 14400 7",
    );
    refused(&mut world, "NEXT 1 1 1 0");
    refused(&mut world, REPLY);
    assert_eq!(world.month(), parent.month());
    assert!(world.fork(1).is_err());
}

fn closed() -> Village {
    let mut world = issued();
    let visit = &mut world.visits[0];
    let reply = WalkReply {
        key: visit.walk.key(),
        outcome: WalkOutcome::Arrived { at: 14400 },
    };
    visit.record(
        reply,
        Notice {
            actor: 1,
            at: 14400,
            place: 42,
            kind: Kind::Arrival,
            cause: Some(Cause::Collected),
            route: None,
        },
    );
    world.caps = start().caps;
    world.revision = 2;
    world
}

#[test]
fn given_a_receipt_when_resubmitting_then_serve_the_original_projection_without_authority() {
    let mut world = closed();
    assert_eq!(world.pending(), None);
    query(&mut world, REPLY, EVENT);
    query(&mut world, "NEXT 1 1 1 1", EVENT);
    query(&mut world, "NEXT 1 1 1 2", "END");
    refused(&mut world, "NEXT 1 1 1 3");
    refused(&mut world, "REPORT 1 1 1 blocked 14400");
    refused(&mut world, "REPORT 1 1 1 arrived 14401");
    assert!(world.fork(2).is_err());
}

#[test]
fn given_wrong_totals_when_matching_a_receipt_then_require_the_original_paid_ticket() {
    let (_, pending, _, mut day) = Market::repair_samples();
    let ticket = pending.quotes()[1].ticket.unwrap();
    assert_eq!(verify(&day, ticket, Response::Arrived), Ok(()));
    day.receipts[1].payment -= 1;
    assert!(verify(&day, ticket, Response::Arrived).is_err());
    day.receipts[1].payment += 1;
    let blocked = Response::Blocked(ticket);
    assert!(verify(&day, ticket, blocked).is_err());
    day.response = blocked;
    day.receipts[1].delivered = false;
    assert!(verify(&day, ticket, blocked).is_err());
    day.receipts[1].book.custody = Some(Custody {
        day: 0,
        seller: 0,
        price: 5,
    });
    assert_eq!(verify(&day, ticket, blocked), Ok(()));
    day.receipts[1].quote.ticket = None;
    assert!(verify(&day, ticket, blocked).is_err());
}

#[test]
fn given_a_stop_when_reading_after_focus_change_then_keep_the_original_origin() {
    let mut world = issued();
    refused(&mut world, "LOCATE 2 42");
    let visit = &mut world.visits[0];
    let key = visit.walk.key();
    let reply = WalkReply {
        key,
        outcome: WalkOutcome::Blocked { at: 14400 },
    };
    let (response, phase) = visit.outcome(reply).unwrap();
    assert!(response == Response::Blocked(visit.trip.ticket));
    assert!(matches!(phase, Phase::Outcome(Finding::Obstacle, 14400)));
    let b = binding(key, HOME, Mode::Delegated);
    assert!(
        visit
            .trip
            .project(device(&unavailable(), 17), b, phase)
            .is_err()
    );
    visit.record(
        reply,
        Notice {
            actor: 1,
            at: 14400,
            place: 0,
            kind: Kind::Stopped,
            cause: Some(Cause::Obstacle),
            route: None,
        },
    );
    world.focus.active = Some(42);
    world.caps = start().caps;
    world.revision = 3;
    let line = "EVENT 1 1 1 2 blocked 1 0 14400";
    query(&mut world, "REPORT 1 1 1 blocked 14400", line);
    query(&mut world, "NEXT 1 1 1 1", line);
    refused(&mut world, REPLY);
}

#[test]
fn given_a_terminal_catalog_when_reconnecting_then_replay_but_do_not_advance() {
    let mut world = closed();
    world.caps.advance = false;
    query(&mut world, REPLY, EVENT);
    query(
        &mut world,
        "CAPS",
        "CAPS places=0,1,2,42 advance=0 report=0 service=0",
    );
    refused(&mut world, "DAY");
    refused(&mut world, "WAIT");
}

#[test]
fn given_a_later_trip_when_resending_a_closed_reply_then_keep_the_pending_key() {
    let mut world = closed();
    let mut later = issued();
    let key = ActionKey {
        branch: 1,
        revision: 3,
        id: 2,
    };
    later.visits[0].reissue(key).unwrap();
    world.visits.extend(later.visits);
    world.caps = later.caps;
    world.revision = 3;
    query(&mut world, REPLY, EVENT);
    assert_eq!(world.pending().unwrap().key(), key);
    world.fork(3).unwrap();
    refused(&mut world, REPLY);
    refused(&mut world, "NEXT 1 1 1 1");
}

#[test]
fn given_an_exhausted_revision_when_forking_then_preserve_the_original_walk() {
    let mut world = issued();
    world.revision = u64::MAX;
    let saved = world.clone();
    assert!(world.fork(2).is_err());
    refused(&mut world, "LOCATE 1 2");
    assert_eq!(world, saved);
}

fn mismatch(change: impl FnOnce(&mut Day)) {
    let (_, pending, _, mut day) = Market::repair_samples();
    let t = pending.quotes()[1].ticket.unwrap();
    change(&mut day);
    assert!(verify(&day, t, day.response).is_err());
}

#[test]
fn given_an_unrelated_sale_when_finalizing_then_require_the_same_actor_day_and_custody() {
    mismatch(|d| d.start += 1);
    mismatch(|d| d.response = Response::Disputed(d.receipts[1].quote.ticket.unwrap()));
    mismatch(|d| d.receipts[1].book.actor += 1);
    mismatch(|d| {
        d.receipts[1].book.debt = Some(crate::households::Debt {
            day: 0,
            creditor: 0,
            price: 5,
            amount: 2,
        })
    });
    mismatch(|d| d.receipts[1].delivered = false);
    let (_, pending, _, day) = Market::repair_samples();
    let mut t = pending.quotes()[1].ticket.unwrap();
    t.reserved -= 1;
    assert!(verify(&day, t, day.response).is_err());
    t.price = 0;
    assert!(verify(&day, t, day.response).is_err());
}
