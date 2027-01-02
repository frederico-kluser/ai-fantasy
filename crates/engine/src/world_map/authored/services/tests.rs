//! Recorded transport controls, with frozen quiet and already-paid lots.
use super::super::{Founder, Initial, Layout, NonZeroU32, Post, Route, Scenario, Site, Worker};
use super::*;
use crate::{clock::Clock, pickup, society::SocietyError, world_map::Itinerary};

const BLOCKED: Closure = Closure {
    route: 2,
    from: 13,
    through: 19,
};
const INPUT: [u32; 46] = [
    7,
    5,
    5,
    1,
    2,
    3,
    11,
    11,
    10,
    22,
    60,
    3,
    2,
    1,
    1,
    100,
    2,
    1,
    1,
    2,
    13,
    19,
    1,
    3,
    4,
    4,
    (-2i32) as u32,
    0,
    0,
    0,
    2,
    4,
    11,
    6,
    0,
    0,
    3,
    0,
    3,
    11,
    3,
    7,
    3,
    0,
    (-2i32) as u32,
    0,
];
const REPLY: [u32; 21] = [
    7, 5, 3, 11, 10, 26, 26, 29, 30, 31, 38, 6, 0, 28, 2, 500, 500, 4, 14, 1, 11,
];

fn pair() -> [Itinerary; 2] {
    [
        Itinerary {
            from: 3,
            to: 11,
            departure: 10,
            arrival: 20,
            routes: vec![1, 2],
        },
        Itinerary {
            from: 11,
            to: 3,
            departure: 0,
            arrival: 7,
            routes: vec![3],
        },
    ]
}

#[test]
fn given_an_interruption_when_accepting_then_bind_home_encounter_and_cost() {
    let (r, display) = read(&INPUT, &REPLY, pair()).unwrap();
    assert_eq!(r.outbound.arrival, 26);
    assert_eq!(r.inbound.departure, 31);
    assert_eq!(r.inbound.arrival, 38);
    assert_eq!(r.distance_cm, [500, 500]);
    assert_eq!((r.absence, r.expense, r.counter_wait), (28, 2, 0));
    assert_eq!(
        r.stop,
        Some(Stop {
            place: 4,
            at: 14,
            seconds: 6
        })
    );
    assert_eq!(
        r.meeting,
        Meeting {
            seller: 5,
            place: 11,
            start: 26,
            end: 29
        }
    );
    assert_eq!(display.counter, Some(11));
    assert_eq!((display.point, display.exit, display.back), (3, 10, 38));
}

#[test]
fn given_an_invisible_business_when_projected_then_only_the_home_crossings_remain() {
    let mut input = INPUT;
    input[14] = 0;
    let mut response = REPLY;
    assert_eq!(read(&input, &response, pair()), Err(SocietyError::Reply));
    response[19] = 0;
    assert_eq!(read(&input, &response, pair()), Err(SocietyError::Reply));
    response[20] = 0;
    let (_, display) = read(&input, &response, pair()).unwrap();
    assert_eq!(display.counter, None);
    assert_eq!((display.point, display.exit, display.back), (3, 10, 38));
}

fn corrupted(column: usize) {
    let mut reply = REPLY;
    reply[column] ^= 1;
    assert_eq!(read(&INPUT, &reply, pair()), Err(SocietyError::Reply));
}

#[test]
fn given_a_foreign_person_price_or_site_when_decoding_then_refuse_the_batch() {
    corrupted(0);
    corrupted(1);
    corrupted(2);
    corrupted(3);
    corrupted(14);
    corrupted(17);
    corrupted(20);
    assert_eq!(read(&INPUT, &REPLY[..20], pair()), Err(SocietyError::Reply));
}

#[test]
fn given_changed_deadlines_when_decoding_then_no_commitment_is_published() {
    corrupted(4);
    corrupted(5);
    corrupted(6);
    corrupted(7);
    corrupted(8);
    corrupted(9);
    corrupted(10);
    corrupted(11);
    corrupted(12);
    corrupted(13);
    corrupted(18);
}

fn layout() -> Layout<'static> {
    Layout {
        centimetres_per_unit: NonZeroU32::new(100).unwrap(),
        sites: &[
            Site { id: 3, x: -2, y: 0 },
            Site { id: 4, x: 0, y: 0 },
            Site { id: 11, x: 3, y: 0 },
        ],
        premises: &[
            Premise {
                id: 9,
                place: 3,
                capacity: Some(2),
                usage: Use::Home { fill: false },
            },
            Premise {
                id: 8,
                place: 11,
                capacity: Some(2),
                usage: Use::Market,
            },
        ],
        routes: &ROUTES,
        plots: &[],
    }
}

const ROUTES: [Route; 3] = [
    Route {
        id: 1,
        from: 3,
        to: 4,
        seconds: 4,
    },
    Route {
        id: 2,
        from: 4,
        to: 11,
        seconds: 6,
    },
    Route {
        id: 3,
        from: 11,
        to: 3,
        seconds: 7,
    },
];

fn village() -> AuthoredVillage<'static> {
    let initial = Initial {
        people: &[
            Founder {
                account: Worker { id: 7, cash: 5 },
                home: 9,
            },
            Founder {
                account: Worker { id: 5, cash: 10 },
                home: 9,
            },
        ],
        posts: &[Post {
            id: 20,
            building: 8,
            role: 1,
            holder: Some(5),
        }],
        ..Initial::default()
    };
    AuthoredVillage::import(
        layout(),
        initial,
        Scenario {
            population: 2,
            crisis: false,
        },
    )
    .unwrap()
}

fn clock() -> Clock {
    Clock {
        now: 13,
        seed: 91,
        cursor: 1,
        events: vec![],
    }
}

fn visit<'a>(clock: &'a Clock, ledger: &'a pickup::Ledger) -> Visit<'a> {
    Visit {
        actor: 7,
        post: 20,
        order: 30,
        seconds: 3,
        access: true,
        shown: true,
        closure: Some(BLOCKED),
        clock,
        ledger,
    }
}

#[test]
fn given_the_paid_fixture_when_reusing_an_order_then_refuse_before_submission() {
    let book = pickup::paid();
    let time = clock();
    let request = Visit {
        order: 6,
        ..visit(&time, &book)
    };
    assert_eq!(
        village().bind(request),
        Err(SocietyError::Refused(crate::Refusal::Duplicate))
    );
}

#[test]
fn given_a_village_when_framed_then_keep_the_directed_edges_and_signed_units() {
    let book = pickup::stocked();
    let time = clock();
    let v = village();
    let request = visit(&time, &book);
    let link = v.bind(request).unwrap();
    let mut expected = INPUT;
    expected[8..11].copy_from_slice(&[13, 7, 150]);
    assert_eq!(v.frame(request, link, &pair()).unwrap(), expected);
}

#[test]
fn given_a_stale_clock_or_foreign_post_when_binding_then_fail_before_dispatch() {
    let book = pickup::stocked();
    let time = clock();
    let v = village();
    let req = visit(&time, &book);
    let early = Clock { now: 12, ..clock() };
    assert!(
        v.bind(Visit {
            clock: &early,
            ..req
        })
        .is_err()
    );
    assert!(v.bind(Visit { actor: 88, ..req }).is_err());
    assert!(v.bind(Visit { post: 99, ..req }).is_err());
    assert!(
        v.bind(Visit {
            order: u32::MAX,
            ..req
        })
        .is_err()
    );
    let other = Closure {
        route: 99,
        ..BLOCKED
    };
    assert!(
        v.bind(Visit {
            closure: Some(other),
            ..req
        })
        .is_err()
    );
}

#[test]
fn given_a_changed_route_when_packing_then_do_not_replace_the_missing_segment() {
    let book = pickup::stocked();
    let time = clock();
    let v = village();
    let request = visit(&time, &book);
    let link = v.bind(request).unwrap();
    let mut edges = pair();
    edges[0].routes[0] = 999;
    assert_eq!(v.frame(request, link, &edges), Err(SocietyError::Reply));
}

#[test]
fn given_a_return_closed_at_collection_when_confirming_then_shift_only_the_return() {
    let mut input = INPUT;
    input[19..22].copy_from_slice(&[3, 27, 30]);
    let response = [
        7, 5, 3, 11, 10, 20, 22, 25, 26, 27, 38, 4, 2, 28, 2, 500, 500, 11, 27, 1, 11,
    ];
    let (trip, _) = read(&input, &response, pair()).unwrap();
    assert_eq!(
        (
            trip.outbound.arrival,
            trip.inbound.departure,
            trip.inbound.arrival
        ),
        (20, 27, 38)
    );
    assert_eq!(
        trip.stop,
        Some(Stop {
            place: 11,
            at: 27,
            seconds: 4
        })
    );
}

#[test]
fn given_a_payment_deadline_when_collecting_later_then_only_payment_must_fit() {
    let mut input = INPUT;
    input[10] = 30;
    let (trip, _) = read(&input, &REPLY, pair()).unwrap();
    assert_eq!((trip.payment, trip.inbound.departure), (30, 31));
    input[10] = 29;
    assert_eq!(read(&input, &REPLY, pair()), Err(SocietyError::Reply));
}

#[test]
fn given_a_disconnected_receipt_when_confirming_then_reject_the_wrong_endpoint() {
    let mut paths = pair();
    paths[1].to = 7;
    assert_eq!(read(&INPUT, &REPLY, paths), Err(SocietyError::Reply));
}

#[test]
fn given_an_unreported_pickup_when_departing_then_do_not_skip_its_deadline() {
    let book = pickup::paid();
    let time = clock();
    let request = visit(&time, &book);
    assert_eq!(
        village().bind(request),
        Err(SocietyError::Refused(Refusal::Conflict))
    );
}

#[test]
fn given_a_missing_header_when_confirming_then_refuse_before_accessing_a_column() {
    assert_eq!(read(&[], &REPLY, pair()), Err(SocietyError::Reply));
}

fn recorded_clock() -> Tick {
    let event = pair()[0].event(30, 7);
    let resolved = crate::clock::Resolution {
        event,
        granted: true,
        draw: 150,
    };
    Tick {
        clock: Clock {
            now: 20,
            cursor: 2,
            ..clock()
        },
        resolved: vec![resolved],
        active: vec![],
        next: [1, 2, 3, 4],
    }
}

#[test]
fn given_one_grant_when_attaching_then_require_its_draw_event_and_cursor() {
    let mut tick = recorded_clock();
    let event = tick.resolved[0].event;
    assert_eq!(
        purchase::check(&clock(), event, &tick, Some([150; 4])),
        Ok(())
    );
    assert_eq!(
        purchase::check(&clock(), event, &tick, Some([151; 4])),
        Err(BAD)
    );
    tick.clock.cursor = 1;
    assert_eq!(purchase::check(&clock(), event, &tick, None), Err(BAD));
    tick.clock.cursor = 2;
    tick.resolved[0].granted = false;
    assert_eq!(purchase::check(&clock(), event, &tick, None), Err(BAD));
    tick.resolved.clear();
    assert_eq!(purchase::check(&clock(), event, &tick, None), Err(BAD));
}

#[test]
fn given_an_invalid_width_when_visiting_then_no_worker_or_ledger_effect() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = crate::LocalGpu::open("/missing-test-worker", root).unwrap();
    let book = pickup::stocked();
    let before = book.save();
    let time = clock();
    let request = visit(&time, &book);
    assert!(village().visit(&gpu, request, 1).is_err());
    assert_eq!(book.save(), before);
}

#[test]
fn given_no_interruption_when_projected_then_preserve_an_ordinary_return() {
    let mut input = INPUT;
    input[18..22].fill(0);
    let mut reply = [
        7, 5, 3, 11, 10, 20, 22, 25, 26, 27, 34, 0, 2, 24, 2, 500, 500, 0, 0, 1, 11,
    ];
    let (journey, display) = read(&input, &reply, pair()).unwrap();
    assert_eq!(journey.stop, None);
    assert_eq!(display.exit, 10);
    assert_eq!(display.back, 34);
    reply[17] = 3;
    assert_eq!(read(&input, &reply, pair()), Err(BAD));
}

#[test]
fn given_missing_or_substituted_edges_when_matching_then_reject_the_binding() {
    let mut wrong = INPUT;
    wrong[22] = 99;
    assert_eq!(read(&wrong, &REPLY, pair()), Err(BAD));
    assert_eq!(read(&INPUT[..45], &REPLY, pair()), Err(BAD));
    let mut paths = pair();
    paths[0].routes.pop();
    assert_eq!(read(&INPUT, &REPLY, paths), Err(BAD));
}
