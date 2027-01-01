//! Clock framing and immutable observer records. No host simulation.
use super::*;
use crate::{
    Error,
    clock::ClockError,
    encounter::tests::market_fixture,
    journal::{Record, tests::with_records},
    scene::dialogue::Hearing,
    world_map::{FoodSupply, Readiness, Scenario},
};

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/no-such-worker", root).unwrap()
}

// Only command envelopes are under test. The opaque sample ticks are never
// admitted for continuation or used to infer a world state.
fn envelopes() -> (Clock, Vec<Record>) {
    let mut origin = scenario::agenda(91);
    let tick = crate::journal::tests::fixture().latest().clone();
    let first = Record {
        command: Command {
            until: 86400,
            events: std::mem::take(&mut origin.events),
        },
        tick: tick.clone(),
    };
    let later = Record {
        command: Command {
            until: 172800,
            events: vec![],
        },
        tick,
    };
    (origin, vec![first, later])
}

fn snapshots() -> Chronicle {
    let (origin, records) = envelopes();
    let frame = frozen_frame();
    let quiet = Cut {
        frame: frame.clone(),
        log: DayLog::default(),
    };
    let market = Cut {
        frame,
        log: DayLog {
            talk: Some(market_fixture()),
            review: None,
        },
    };
    Chronicle {
        journal: with_records(origin, records),
        days: vec![Arc::new(quiet), Arc::new(market)],
    }
}

fn frozen_frame() -> Frame {
    let food = FoodSupply {
        place: 42,
        portions: 0,
    };
    Frame {
        occupation: Occupation {
            scenario: Scenario {
                population: 1,
                crisis: true,
            },
            supply: food,
            readiness: Readiness::Crisis,
            distributed: 0,
            remaining: 0,
            shortage: 1,
            homes: vec![],
        },
        people: vec![crate::resident::tests::walk_fixture()],
        workshop: Workshop {
            revision: 0,
            closed_at: 0,
            food,
            inputs: 3,
            cash: 100_000,
        },
        worker: Worker { id: 7, cash: 10 },
        sale: None,
        question: None,
    }
}

#[test]
fn given_the_opening_agenda_when_checking_commands_then_require_daily_boundaries() {
    let (origin, mut records) = envelopes();
    assert_eq!(
        validate(2, &origin, records.iter().map(|r| &r.command)),
        Ok(())
    );
    records[1].command.until -= 1;
    assert_eq!(
        validate(2, &origin, records.iter().map(|r| &r.command)),
        Err(ChronicleError::Mismatch)
    );
}

#[test]
fn given_an_extra_draw_when_validating_the_origin_then_reject_the_cursor() {
    let (mut origin, records) = envelopes();
    origin.cursor += 1;
    assert_eq!(
        validate(2, &origin, records.iter().map(|r| &r.command)),
        Err(ChronicleError::Mismatch)
    );
}

#[test]
fn given_a_missing_future_request_when_checking_the_opening_then_reject_the_agenda() {
    let (origin, mut records) = envelopes();
    records[0].command.events.pop();
    assert_eq!(
        validate(2, &origin, records.iter().map(|r| &r.command)),
        Err(ChronicleError::Mismatch)
    );
}

#[test]
fn given_two_days_when_forking_the_first_then_exclude_the_later_journal_and_turn() {
    let source = snapshots();
    let branch = source.fork(1).unwrap();
    assert_eq!(branch.journal().records(), &source.journal().records()[..1]);
    assert_eq!(branch.day(), 1);
    assert!(branch.current().encounter().is_none());
    assert!(branch.on(2).is_none());
    assert!(source.on(2).unwrap().encounter().is_some());
    assert_eq!(source.fork(3), Err(ChronicleError::Day));
    assert_eq!(source.fork(0), Err(ChronicleError::Day));
}

#[test]
fn given_a_market_turn_when_querying_then_require_all_three_keys() {
    let source = snapshots();
    assert_eq!(source.witness(2, 42, 8), market_fixture().witness(8));
    assert_eq!(source.witness(1, 42, 8), None);
    assert_eq!(source.witness(0, 42, 8), None);
    assert_eq!(source.witness(2, 77, 8), None);
    assert_eq!(source.witness(2, 42, 123), None);
    assert_eq!(source, snapshots());
}

#[test]
fn given_a_fragment_when_inspecting_the_archive_then_keep_private_content_hidden() {
    let source = snapshots();
    let copy = source.witness(2, 42, 99).unwrap();
    assert_eq!(copy.hearing, Hearing::Fragment { fact: 91, tick: 30 });
    assert_eq!(copy.perception, None);
    assert_eq!(format!("{source:?}"), "Chronicle { day: 2, .. }");
}

#[test]
fn given_a_private_cut_when_read_then_return_the_stored_accounts_and_people() {
    let source = snapshots();
    let frame = frozen_frame();
    let cut = source.on(1).unwrap();
    assert_eq!(source.population(), 1);
    assert_eq!(source.occupation(), &frame.occupation);
    assert_eq!(cut.accounts(), (frame.workshop, frame.worker));
    assert_eq!(cut.residents(), frame.people);
    assert_eq!(cut.sale(), None);
    assert_eq!(cut.credit(), None);
    assert_eq!(source.map().unwrap().places(), &[42, 77]);
}

#[test]
fn given_a_committed_cut_when_advancing_to_it_or_earlier_then_preserve_the_history() {
    let mut source = snapshots();
    let gpu = offline();
    assert_eq!(source.advance(&gpu, 2, 64), Ok(()));
    assert_eq!(source.advance(&gpu, 1, 64), Err(ChronicleError::Day));
    assert_eq!(source.advance(&gpu, 31, 64), Err(ChronicleError::Day));
    assert_eq!(source, snapshots());
}

const WORKER: ChronicleError =
    ChronicleError::Journal(JournalError::Clock(ClockError::Transport(Error::Worker)));

#[test]
fn given_no_worker_when_starting_then_never_publish_a_foundation() {
    let gpu = offline();
    assert_eq!(Chronicle::run(&gpu, 91, 0, 64), Err(ChronicleError::Day));
    assert_eq!(
        Chronicle::run(&gpu, 91, 1, 64),
        Err(ChronicleError::Route(RouteError::Transport(Error::Worker)))
    );
}

#[test]
fn given_no_worker_when_advancing_then_preserve_the_entire_original() {
    let mut source = snapshots();
    assert_eq!(source.advance(&offline(), 3, 64), Err(WORKER));
    assert_eq!(source, snapshots());
}

#[test]
fn given_no_worker_when_reopening_then_trust_no_stored_receipt() {
    let mut bytes = Vec::new();
    snapshots().save(&mut bytes).unwrap();
    assert_eq!(Chronicle::reopen(&offline(), &bytes[..], 64), Err(WORKER));
}

#[cfg(unix)]
#[test]
fn given_a_published_cut_when_a_copy_is_corrupted_then_preserve_the_original() {
    use std::{fs, io::ErrorKind};
    let path = std::env::temp_dir().join(format!("hc-chronicle-{}", std::process::id()));
    let source = snapshots();
    source.publish(&path).unwrap();
    let mut bytes = fs::read(&path).unwrap();
    let original = bytes.clone();
    bytes[12] ^= 1;
    assert_eq!(
        Chronicle::reopen(&offline(), &bytes[..], 64),
        Err(ChronicleError::Format)
    );
    let collision = source.fork(1).unwrap().publish(&path);
    assert_eq!(
        collision,
        Err(ChronicleError::Journal(JournalError::Io(
            ErrorKind::AlreadyExists
        )))
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::remove_file(path).unwrap();
}
