//! Frozen HCS1 rows and cursor bindings. No host implementation of a trip.
use super::*;

const KEY: ActionKey = ActionKey {
    branch: 5,
    revision: 80,
    id: 400,
};
const FOCUS: Focus = Focus {
    player: 3,
    active: Some(1),
};
const ISSUED: [u32; 11] = [0, 7, 111, 3, 0, 1, 1, 8, 119, 1, 3];
const END: [u32; 10] = [1, 7, 119, 1, 1, 0, 0, 0, 0, 0];
const PUBLIC: [u32; 10] = [0, 7, 111, 3, 0, 0, 0, 0, 0, 0];

fn access(viewer: Viewer) -> Binding {
    Binding {
        key: KEY,
        viewer,
        mode: Mode::Engine,
        focus: FOCUS,
    }
}

fn route() -> Itinerary {
    Itinerary {
        from: 3,
        to: 1,
        departure: 111,
        arrival: 119,
        routes: vec![3],
    }
}

fn notice(phase: Phase, packet: &[u32]) -> Result<Option<Notice>> {
    let path = route();
    let event = Fact {
        path: &path,
        phase,
        actor: 7,
        shown: true,
    };
    event.read(access(Viewer::Presenter), packet)
}

#[test]
fn given_an_issued_attempt_when_projecting_then_keep_the_directed_route() {
    let notice = notice(Phase::Departure, &ISSUED).unwrap().unwrap();
    assert_eq!((notice.actor, notice.at, notice.place), (7, 111, 3));
    assert_eq!(notice.kind, Kind::Departure);
    assert_eq!(
        notice.route,
        Some(Route {
            destination: 1,
            duration: 8,
            deadline: 119,
            edges: vec![3]
        })
    );
}

#[test]
fn given_a_witness_when_an_itinerary_is_injected_then_reject_the_whole_projection() {
    let path = route();
    let fact = Fact {
        path: &path,
        phase: Phase::Departure,
        actor: 7,
        shown: true,
    };
    let witness = access(Viewer::Witness(5));
    assert_eq!(fact.read(witness, &ISSUED), Err(BAD));
    assert_eq!(fact.read(witness, &PUBLIC).unwrap().unwrap().route, None);
}

#[test]
fn given_a_collection_when_decoding_then_only_the_authorized_cause_is_returned() {
    let n = notice(Phase::Outcome(Finding::Collected, 119), &END)
        .unwrap()
        .unwrap();
    assert_eq!(n.kind, Kind::Arrival);
    assert_eq!(n.cause, Some(Cause::Collected));
}

#[test]
fn given_a_reconnect_when_the_branch_changes_then_reject_the_old_cursor() {
    let mut journal = Journal::new(KEY, Viewer::Presenter);
    journal.push(notice(Phase::Departure, &ISSUED).unwrap());
    let first = journal.since(None).unwrap().unwrap();
    let cursor = first.cursor;
    assert_eq!(journal.since(Some(cursor)), Ok(None));
    let child = Journal::new(ActionKey { branch: 8, ..KEY }, Viewer::Presenter);
    assert_eq!(child.since(Some(cursor)), Err(CONFLICT));
}

const SITES: [u32; 2] = [3, 1];
const CAPS: [u32; 11] = [1, 0, 3, 1, 1, 1, 0, 0, 2, 3, 1];

#[test]
fn given_a_stale_position_when_cataloging_then_reject_sites_outside_the_map() {
    let mut b = access(Viewer::Presenter);
    b.focus.player = 99;
    let mut p = CAPS;
    p[2] = 99;
    assert_eq!(b.catalog(&SITES, false, &p), Err(BAD));
}

#[test]
fn given_an_unknown_active_area_when_cataloging_then_do_not_publish_it() {
    let mut b = access(Viewer::Presenter);
    b.focus.active = Some(99);
    let mut p = CAPS;
    p[4] = 99;
    assert_eq!(b.catalog(&SITES, false, &p), Err(BAD));
}

#[test]
fn given_a_corrupt_timeline_when_reading_then_reject_arrival_before_the_deadline() {
    let mut r = END;
    r[2] = 113;
    assert_eq!(
        notice(Phase::Outcome(Finding::Collected, 113), &r),
        Err(BAD)
    );
}

#[test]
fn given_a_bad_start_when_reading_then_a_block_cannot_predate_departure() {
    let r = [2, 7, 109, 3, 2, 0, 0, 0, 0, 0];
    assert_eq!(notice(Phase::Outcome(Finding::Obstacle, 109), &r), Err(BAD));
}

#[test]
fn given_an_open_catalog_when_reading_then_require_the_original_order_and_mode() {
    let b = access(Viewer::Presenter);
    let available = b.catalog(&SITES, false, &CAPS).unwrap();
    assert_eq!(available.places, SITES);
    assert!(available.advance);
    assert!(!available.report);
    assert_eq!(available.service, None);
    assert_eq!(b.catalog(&SITES, true, &CAPS), Err(BAD));
    assert_eq!(b.catalog(&[1, 3], false, &CAPS), Err(BAD));
    assert_eq!(b.catalog(&SITES, false, &CAPS[..7]), Err(BAD));
    assert_eq!(
        b.frame(0, &[0; 17], false),
        Err(SocietyError::Refused(Refusal::Capacity))
    );
}

#[test]
fn given_an_observer_when_receiving_an_authority_bit_then_refuse_the_catalog() {
    let b = access(Viewer::Witness(7));
    let mut reply = CAPS;
    reply[1] = 1;
    assert_eq!(b.catalog(&SITES, false, &reply), Err(BAD));
    reply[5] = 0;
    assert!(!b.catalog(&SITES, false, &reply).unwrap().advance);
    let delegated = Binding {
        mode: Mode::Delegated,
        ..b
    };
    reply[0] = 2;
    assert_eq!(delegated.catalog(&SITES, false, &reply), Err(BAD));
}

#[test]
fn given_a_resolved_delegation_when_reconnecting_then_only_replay_is_left() {
    let b = Binding {
        mode: Mode::Delegated,
        ..access(Viewer::Presenter)
    };
    let reply = [2, 0, 3, 1, 1, 0, 1, 0, 2, 3, 1];
    let c = b.catalog(&SITES, true, &reply).unwrap();
    assert!(c.report);
    assert!(!c.advance);
    assert_eq!(b.catalog(&SITES, false, &reply), Err(BAD));
}

#[test]
fn given_a_service_when_out_of_focus_then_do_not_expose_the_site() {
    let b = Binding {
        mode: Mode::Service,
        focus: Focus {
            player: 3,
            active: None,
        },
        ..access(Viewer::Presenter)
    };
    let reply = [3, 0, 3, 0, 0, 0, 0, 1, 2, 3, 1];
    assert_eq!(
        b.catalog(&SITES, false, &reply).unwrap().service,
        Some(MEAL)
    );
    assert_eq!(b.request([1, 1, 1], false, &[1, 1, 0]), Ok(false));
    assert_eq!(b.request([1, 1, 1], false, &[1, 1, 1]), Err(BAD));
    assert_eq!(b.request([1, 1, 1], true, &[1, 1, 0]), Err(BAD));
    assert_eq!(b.request([2, 1, 1], false, &[1, 1, 0]), Err(BAD));
}

#[test]
fn given_a_counter_when_in_focus_then_still_require_the_authorized_service() {
    let b = Binding {
        mode: Mode::Service,
        ..access(Viewer::Presenter)
    };
    assert_eq!(b.request([1, 1, 1], false, &[1, 1, 1]), Ok(true));
    assert_eq!(b.request([1, 1, 0], false, &[1, 1, 1]), Err(BAD));
    assert_eq!(b.request([1, 1, 1], false, &[1, 3, 1]), Err(BAD));
    assert_eq!(b.request([1, 1, 1], false, &[1]), Err(BAD));
    let mut bad = CAPS;
    bad[0] = 3;
    bad[7] = 2;
    assert_eq!(b.catalog(&SITES, false, &bad), Err(BAD));
}

#[test]
fn given_one_known_edge_when_packaged_then_bind_the_real_ids_and_departure() {
    let b = access(Viewer::Presenter);
    let mut row = b.frame(2, &SITES, false).unwrap();
    let path = route();
    let event = Fact {
        path: &path,
        actor: 7,
        shown: true,
        phase: Phase::Departure,
    };
    event.append(&mut row).unwrap();
    assert_eq!(
        row,
        [
            2, 1, 0, 3, 1, 1, 0, 2, 3, 1, 0, 7, 3, 1, 111, 119, 111, 3, 1, 1, 3
        ]
    );
    let empty = Itinerary {
        routes: vec![],
        ..route()
    };
    assert_eq!(
        Fact {
            path: &empty,
            ..event
        }
        .append(&mut row),
        Err(BAD)
    );
}

#[test]
fn given_a_substituted_route_when_projected_then_reject_foreign_values() {
    let mut reply = ISSUED;
    reply[10] = 4;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
    reply = ISSUED;
    reply[7] = 9;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
    reply = ISSUED;
    reply[6] = 9;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
    assert_eq!(notice(Phase::Departure, &ISSUED[..9]), Err(BAD));
}

#[test]
fn given_an_obstruction_when_reported_then_keep_the_origin_and_only_the_public_cause() {
    let hit = Phase::Outcome(Finding::Obstacle, 117);
    let mut reply = [2, 7, 117, 3, 2, 0, 0, 0, 0, 0];
    let stopped = notice(hit, &reply).unwrap().unwrap();
    assert_eq!(
        (stopped.kind, stopped.cause),
        (Kind::Stopped, Some(Cause::Obstacle))
    );
    reply[3] = 1;
    assert_eq!(notice(hit, &reply), Err(BAD));
    reply[3] = 3;
    reply[4] = 1;
    assert_eq!(notice(hit, &reply), Err(BAD));
    assert_eq!(notice(hit, &END), Err(BAD));
}

#[test]
fn given_private_eligibility_when_refused_then_the_notice_cannot_identify_a_rival() {
    let packet = [2, 7, 119, 1, 4, 0, 0, 0, 0, 0];
    let expired = notice(Phase::Outcome(Finding::Expired, 119), &packet).unwrap();
    let rival = notice(Phase::Outcome(Finding::Contested, 119), &packet).unwrap();
    assert_eq!(expired, rival);
    assert_eq!(expired.unwrap().cause, Some(Cause::Unavailable));
    let door = notice(
        Phase::Outcome(Finding::Door, 119),
        &[2, 7, 119, 1, 3, 0, 0, 0, 0, 0],
    )
    .unwrap();
    assert_eq!(door.unwrap().cause, Some(Cause::Door));
}

#[test]
fn given_a_distant_witness_when_focusing_the_counter_then_suppress_the_observation() {
    let path = route();
    let fact = Fact {
        path: &path,
        actor: 7,
        shown: true,
        phase: Phase::Outcome(Finding::Collected, 119),
    };
    let mut b = access(Viewer::Witness(5));
    assert_eq!(fact.read(b, &[]), Ok(None));
    assert_eq!(fact.read(b, &END), Err(BAD));
    b.focus.player = 1;
    assert_eq!(fact.read(b, &END), Err(BAD));
    let mut seen = END;
    seen[4] = 0;
    assert_eq!(fact.read(b, &seen).unwrap().unwrap().cause, None);
}

#[test]
fn given_a_hidden_service_when_published_then_confirm_without_the_counter() {
    let b = Binding {
        mode: Mode::Service,
        ..access(Viewer::Presenter)
    };
    let path = route();
    let hidden = Fact {
        path: &path,
        actor: 7,
        shown: false,
        phase: Phase::Counter,
    };
    let counter = [1, 7, 119, 1, 0, 0, 0, 0, 0, 0];
    assert_eq!(hidden.read(b, &counter), Err(BAD));
    assert_eq!(hidden.read(b, &[]), Ok(None));
    let shown = Fact {
        shown: true,
        ..hidden
    };
    assert_eq!(
        shown.read(b, &counter).unwrap().unwrap().kind,
        Kind::Arrival
    );
    let back = Fact {
        phase: Phase::Return,
        ..hidden
    };
    let done = back
        .read(b, &[3, 7, 119, 1, 5, 0, 0, 0, 0, 0])
        .unwrap()
        .unwrap();
    assert_eq!(
        (done.kind, done.cause),
        (Kind::Return, Some(Cause::Delivered))
    );
}

#[test]
fn given_an_opaque_cursor_when_resuming_then_exclude_hidden_entries_and_foreign_audiences() {
    let mut j = Journal::new(KEY, Viewer::Presenter);
    j.push(notice(Phase::Departure, &ISSUED).unwrap());
    let first = j.since(None).unwrap().unwrap().cursor;
    j.push(None);
    j.push(notice(Phase::Outcome(Finding::Collected, 119), &END).unwrap());
    let last = j.since(Some(first)).unwrap().unwrap();
    assert_eq!(last.cursor.offset, 2);
    assert_eq!(j.since(Some(last.cursor)), Ok(None));
    let other = Journal::new(KEY, Viewer::Witness(7));
    assert_eq!(other.since(Some(first)), Err(CONFLICT));
    assert_eq!(j.since(Some(Cursor { offset: 3, ..first })), Err(CONFLICT));
    assert_eq!(format!("{first:?}"), "Cursor { offset: 1, .. }");
}

#[path = "../../../examples/check_services/map.rs"]
mod map;

fn initial_clock() -> crate::clock::Clock {
    crate::clock::Clock {
        now: 13,
        seed: 91,
        cursor: 1,
        events: vec![],
    }
}

fn offline() -> LocalGpu {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    LocalGpu::open("/missing-test-worker", root).unwrap()
}

fn offer<'a>(
    village: &'a AuthoredVillage<'a>,
    clock: &'a crate::clock::Clock,
    ledger: &'a crate::pickup::Ledger,
) -> Service<'a> {
    let visit = Visit {
        actor: 7,
        post: 20,
        order: 30,
        seconds: 3,
        access: true,
        shown: true,
        closure: None,
        clock,
        ledger,
    };
    Service {
        key: KEY,
        village,
        visit,
    }
}

// A fixed open catalog with deliberately invalid GPU width for failure tests.
fn market<'a>(gpu: &'a LocalGpu, service: Service<'a>) -> Session<'a> {
    let sites = service.village.map().places();
    let device = Device {
        gpu,
        block: 1,
        sites,
    };
    let binding = Binding {
        mode: Mode::Service,
        focus: Focus {
            player: 3,
            active: None,
        },
        ..access(Viewer::Presenter)
    };
    let frame = [3, 0, 3, 0, 0, 0, 0, 1, 4, 3, 4, 11, 12];
    let catalog = binding.catalog(sites, false, &frame).unwrap();
    let journal = Journal::new(KEY, binding.viewer);
    Session {
        device,
        binding,
        catalog,
        journal,
        attempt: Attempt::Market(service, None),
    }
}

#[test]
fn given_an_unavailable_device_when_requesting_then_keep_the_connected_clock_and_catalog() {
    let gpu = offline();
    let village = map::village(true);
    let clock = initial_clock();
    let ledger = crate::pickup::stocked();
    let mut owner = market(&gpu, offer(&village, &clock, &ledger));
    let mut client = owner.connect();
    assert_eq!(client.now(), 13);
    assert_eq!(client.capabilities().service, Some(MEAL));
    assert!(client.request(MEAL).is_err());
    assert!(
        client
            .locate(Focus {
                player: 11,
                active: Some(11)
            })
            .is_err()
    );
    assert_eq!(
        client.focus(),
        Focus {
            player: 3,
            active: None
        }
    );
    assert_eq!(client.pending(), None);
    assert_eq!(client.advance(100, Condition::Resident), Err(DENIED));
    let reply = WalkReply {
        key: KEY,
        outcome: super::super::WalkOutcome::Blocked { at: 14 },
    };
    assert_eq!(client.report(reply), Err(DENIED));
    assert_eq!(owner.advance(100, Condition::Arrival), Err(DENIED));
    assert_eq!(owner.fork(8).err(), Some(DENIED));
    assert!(owner.delivery().is_none());
    assert!(owner.walk().is_none());
    assert_eq!(owner.connect().since(None), Ok(None));
    assert_eq!(owner.connect().now(), 13);
}

#[test]
fn given_an_invalid_geometry_when_opening_then_reject_both_origins_without_publication() {
    let gpu = offline();
    let village = map::village(true);
    let clock = initial_clock();
    let ledger = crate::pickup::stocked();
    let view = Audience {
        viewer: Viewer::Presenter,
        focus: Focus {
            player: 3,
            active: None,
        },
    };
    let service = offer(&village, &clock, &ledger);
    assert!(Session::market(&gpu, service, view, 1).is_err());
    let paid = crate::pickup::paid();
    let src = Origin {
        key: KEY,
        order: 6,
        operation: 8,
        objective: 50,
        from: 3,
        map: village.map(),
        pass: None,
        control: Control::Delegated,
        ledger: &paid,
        clock: &clock,
    };
    assert!(Session::pickup(&gpu, src, view, 1).is_err());
    assert_eq!(paid, crate::pickup::paid());
}

// Malformed block width guarantees transport refusal. These are independent
// packet fixtures for checking the archive boundary, never simulation results.
impl<'a> Session<'a> {
    pub(crate) fn recorded_open(gpu: &'a LocalGpu) -> Self {
        let session = delegation::Session::recorded_open();
        let key = session.pending().unwrap().key();
        let binding = Binding {
            key,
            mode: Mode::Delegated,
            ..access(Viewer::Presenter)
        };
        let mut journal = Journal::new(key, Viewer::Presenter);
        journal.push(notice(Phase::Departure, &ISSUED).unwrap());
        let catalog = Capabilities {
            places: vec![3, 1],
            advance: true,
            report: true,
            service: None,
        };
        let device = Device {
            gpu,
            block: 17,
            sites: &[3, 1],
        };
        let walk = Walk {
            session,
            path: route(),
            actor: 7,
        };
        Self {
            device,
            binding,
            catalog,
            journal,
            attempt: Attempt::Walk(Box::new(walk)),
        }
    }
}

#[test]
fn given_a_paid_walk_when_reconnecting_then_a_second_purchase_cannot_replace_it() {
    let gpu = offline();
    let mut session = Session::recorded_open(&gpu);
    let request = session.connect().pending().unwrap();
    let saved = session.walk().unwrap().save();
    assert_eq!(session.connect().request(MEAL), Err(DENIED));
    assert_eq!(session.connect().pending(), Some(request));
    assert!(session.walk().unwrap().save() == saved);
    assert_eq!(session.messages().len(), 1);
}

#[test]
fn given_a_reopened_walk_when_transport_fails_then_keep_the_departure_and_pending_request() {
    let gpu = offline();
    let mut session = Session::recorded_open(&gpu);
    let request = session.connect().pending().unwrap();
    let first = session.connect().since(None).unwrap().unwrap().clone();
    assert!(session.connect().advance(119, Condition::Arrival).is_err());
    assert_eq!(session.connect().pending(), Some(request));
    assert_eq!(session.messages(), &[first]);
}

#[test]
fn given_a_departure_when_replaying_another_actors_record_then_reject_the_notice() {
    let mut reply = ISSUED;
    reply[1] = 9;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
}

#[test]
fn given_a_paid_departure_when_the_itinerary_is_incomplete_then_reject_the_projection() {
    let mut reply = ISSUED;
    reply[5] = 0;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
    assert_eq!(notice(Phase::Departure, &ISSUED[..10]), Err(BAD));
}

#[test]
fn given_a_saved_departure_when_the_times_are_replaced_then_reject_the_projection() {
    let mut reply = ISSUED;
    reply[7] = 0;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
    reply = ISSUED;
    reply[8] += 1;
    assert_eq!(notice(Phase::Departure, &reply), Err(BAD));
}

#[test]
fn given_a_hidden_departure_when_reopening_then_even_the_presenter_gets_no_route() {
    let path = route();
    let fact = Fact {
        phase: Phase::Departure,
        path: &path,
        actor: 7,
        shown: false,
    };
    let viewer = access(Viewer::Presenter);
    assert_eq!(fact.read(viewer, &ISSUED), Err(BAD));
    assert_eq!(fact.read(viewer, &PUBLIC).unwrap().unwrap().route, None);
}

#[test]
fn given_a_saved_arrival_when_mislabeled_as_a_stop_then_reject_the_notice() {
    let mut reply = END;
    reply[0] = 2;
    assert_eq!(
        notice(Phase::Outcome(Finding::Collected, 119), &reply),
        Err(BAD)
    );
}

#[test]
fn given_a_reconnected_player_when_catalog_changes_scope_or_count_then_reject_it() {
    let owner = access(Viewer::Presenter);
    let mut reply = CAPS;
    reply[1] = 1;
    assert_eq!(owner.catalog(&SITES, false, &reply), Err(BAD));
    reply = CAPS;
    reply[8] += 1;
    assert_eq!(owner.catalog(&SITES, false, &reply), Err(BAD));
}

#[test]
fn given_a_reopened_service_request_when_replayed_under_another_role_then_refuse_it() {
    let visit = [MEAL, 1, 1];
    let walker = access(Viewer::Presenter);
    let witness = Binding {
        mode: Mode::Service,
        ..access(Viewer::Witness(7))
    };
    assert_eq!(walker.request(visit, false, &visit), Err(BAD));
    assert_eq!(witness.request(visit, false, &visit), Err(BAD));
}
