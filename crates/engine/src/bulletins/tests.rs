//! Recorded shapes and deliberately corrupted references, no host simulation.
use super::*;
use crate::{
    households::{Service, tests::bulletin_fixture},
    production::Worker,
    resident::Need,
};

fn service(m: &Market) -> Service {
    let mut workshop = m.schedule().station();
    workshop.closed_at = 21900;
    workshop.revision += 1;
    workshop.inputs -= 1;
    Service {
        workshop,
        started: 21600,
        customer: Worker { id: 0, cash: 600 },
        provider: Worker { id: 1, cash: 5 },
        wear: Need::default(),
    }
}

fn notice() -> RepairNotice {
    RepairNotice {
        day: 0,
        index: 1,
        customer: 0,
        provider: 1,
        place: 42,
        start: 21600,
        end: 21900,
        price: 5,
        observed: 6400,
        expected: 7200,
    }
}

fn two() -> (Market, Day, [RepairNotice; 2]) {
    let (m, d) = bulletin_fixture();
    let m = m.with_service(service(&m)).unwrap();
    let mut next = service(&m);
    next.started = 22500;
    next.workshop.closed_at = 22800;
    next.customer.cash = 595;
    next.provider.cash = 10;
    let m = m.with_service(next).unwrap();
    let both = [
        notice(),
        RepairNotice {
            index: 2,
            start: 22500,
            end: 22800,
            ..notice()
        },
    ];
    (m, d, both)
}
#[test]
fn given_two_imports_when_changing_the_price_split_then_reject_even_if_net_cash_matches() {
    let (m, d, mut both) = two();
    assert!(input::encode(&m, &d, Some(&both)).is_ok());
    both[0].price = 4;
    both[1].price = 6;
    assert!(matches!(
        input::encode(&m, &d, Some(&both)),
        Err(Error::Reference)
    ));
}

#[test]
fn given_two_imports_when_omitting_a_notice_then_reject_the_partial_list() {
    let (m, d, both) = two();
    assert!(input::encode(&m, &d, Some(&both[..1])).is_err());
    assert!(input::encode(&m, &d, None).is_err());
    assert!(input::encode(&m, &d, Some(&[notice(); 3])).is_err());
}

#[test]
fn given_two_imports_when_reordering_then_reject_even_renumbered_notices() {
    let (m, d, mut both) = two();
    both.swap(0, 1);
    assert!(input::encode(&m, &d, Some(&both)).is_err());
    both[0].index = 1;
    both[1].index = 2;
    assert!(input::encode(&m, &d, Some(&both)).is_err());
}

fn invalid_notice(change: impl FnOnce(&mut RepairNotice)) {
    let (m, d, mut both) = two();
    change(&mut both[0]);
    assert!(input::encode(&m, &d, Some(&both)).is_err());
}

#[test]
fn given_a_service_when_altering_the_source_then_reject_the_unmatched_observation() {
    invalid_notice(|n| n.day = DAY);
    invalid_notice(|n| n.customer += 1);
    invalid_notice(|n| n.provider = 2);
    invalid_notice(|n| n.place = 1);
    invalid_notice(|n| n.start = 21599);
    invalid_notice(|n| n.end = 28801);
    invalid_notice(|n| n.end += 1);
    invalid_notice(|n| n.price = 0);
    invalid_notice(|n| n.observed = 10001);
    invalid_notice(|n| n.expected = 10001);
}

fn invalid_day(change: impl FnOnce(&mut Day)) {
    let (m, mut d) = bulletin_fixture();
    change(&mut d);
    assert!(input::encode(&m, &d, None).is_err());
}

#[test]
fn given_a_market_when_the_diary_is_different_then_reject_foreign_people_and_times() {
    invalid_day(|d| d.start = u32::MAX);
    invalid_day(|d| d.start = 1);
    invalid_day(|d| d.start = DAY);
    invalid_day(|d| d.receipts.swap(0, 1));
    invalid_day(|d| d.receipts[0].quote.resident.calendar.free.from += 1);
    invalid_day(|d| d.receipts[0].quote.resident.calendar.free.until = u32::MAX);
    invalid_day(|d| d.receipts[0].book.wear = None);
    invalid_day(|d| d.after.revision += 1);
}

fn cohort() -> (Vec<u32>, Vec<u32>) {
    let mut q = vec![0; SIZE];
    q[..5].copy_from_slice(&[0, 0, 0, 42, 5]);
    let mut p = vec![0; SIZE];
    p[..16].copy_from_slice(&[
        1, 0, 0, 42, 5, 0, 1, 6, 14401, 5, 1, 5, 1, 8000, 15600, 17220,
    ]);
    for i in 0..100 {
        let k = HEAD + i * ROW;
        q[k] = i as u32;
        p[k] = i as u32;
        q[k + 2..k + 4].copy_from_slice(&[40, 51]);
    }
    q[HEAD + 6..HEAD + 11].copy_from_slice(&[5, 1, 6, 1, 4]);
    for (i, seat) in [1, 2, 3, 4, 6].into_iter().enumerate() {
        let k = HEAD + i * ROW;
        q[k + 5] = DAY;
        q[k + 13] = 6;
        p[k + 1..k + 5].copy_from_slice(&[seat, 15560, 15666, 5]);
        p[k + 11] = 5;
    }
    p[HEAD + 5..HEAD + 10].copy_from_slice(&[1, 1, 14401, 0, 10000]);
    (q, p)
}

fn initial() -> Circuit {
    let (q, p) = cohort();
    receipt::open(&q, p).unwrap()
}

fn report(c: &Circuit) -> Vec<u32> {
    let mut p = c.current().to_vec();
    p[5] = 1;
    p[16..27].copy_from_slice(&[1, 15602, 0, 1, 95, 1, 1, 1, 2, 0, 0]);
    p[HEAD + 12] = 1;
    for i in 1..=2 {
        let k = HEAD + i * ROW;
        p[k + 5..k + 13].copy_from_slice(&[2, 2, 15602, 1, 6400, (-1600i32) as u32, 1, 4]);
    }
    p[HEAD + 3 * ROW + 12] = 3;
    p[HEAD + 4 * ROW + 12] = 2;
    p
}
fn window() -> Window {
    Window {
        reach: 2,
        ..Window::default()
    }
}
fn reported() -> Circuit {
    let c = initial();
    receipt::advance(&c, window(), report(&c)).unwrap()
}

fn echo(c: &Circuit) -> Vec<u32> {
    let mut p = c.current().to_vec();
    p[5] = 2;
    p[16..27].copy_from_slice(&[2, 15607, 0, 2, 95, 1, 1, 1, 0, 2, 0]);
    p[HEAD + 12] = 5;
    p[HEAD + ROW + 12] = 1;
    p[HEAD + 2 * ROW + 12] = 5;
    p
}

fn relayed() -> Circuit {
    let c = reported();
    receipt::advance(&c, window(), echo(&c)).unwrap()
}

fn amendment(c: &Circuit) -> Vec<u32> {
    let mut p = c.current().to_vec();
    p[5] = 3;
    p[16..27].copy_from_slice(&[1, 15612, 0, 1, 95, 1, 1, 1, 2, 0, 0]);
    p[HEAD + 12] = 1;
    for i in 1..=2 {
        let k = HEAD + i * ROW;
        p[k + 5..k + 14].copy_from_slice(&[3, 3, 15612, 1, 6400, 0, 5, 4, 2]);
    }
    p
}

#[test]
fn given_an_audited_day_when_no_financed_sale_then_keep_empty_memories_and_no_origin() {
    let (m, d) = bulletin_fixture();
    let q = input::encode(&m, &d, None).unwrap();
    assert_eq!(q.len(), SIZE);
    assert_eq!(&q[HEAD + ROW + 6..HEAD + ROW + 11], &[5, 5, 1, 1, 0]);
    let mut p = vec![0; SIZE];
    p[..5].copy_from_slice(&[1, 0, 0, 42, 5]);
    p[14..16].copy_from_slice(&[15600, 17220]);
    p[HEAD + 4] = 5;
    p[HEAD + 11] = 5;
    for i in 0..100 {
        p[HEAD + i * ROW] = i as u32;
    }
    let c = receipt::open(&q, p).unwrap();
    assert!(c.origin().is_none());
    assert_eq!(c.read(0).unwrap().proposal.limit, 5);
    assert!(c.read(0).unwrap().memory.is_none());
    assert!(c.read(100).is_none());
    assert!(c.read_at(0, 1).is_none());
    assert!(c.turn(0).is_none());
    assert!(c.turn(1).is_none());
    assert!(c.journey(0).is_none());
}

#[test]
fn given_a_repair_when_reconciling_then_bind_the_selected_delivery() {
    let (m, d, both) = two();
    let q = input::encode(&m, &d, Some(&both)).unwrap();
    let mut p = vec![0; SIZE];
    p[..16].copy_from_slice(&[
        1, 1, 0, 42, 5, 0, 1, 2, 21900, 5, 6400, 7200, 1, 5400, 29400, 34500,
    ]);
    p[HEAD + 1..HEAD + 12].copy_from_slice(&[
        1,
        29360,
        29466,
        595,
        1,
        1,
        21900,
        0,
        10000,
        (-800i32) as u32,
        434,
    ]);
    p[HEAD + ROW + 4] = 10;
    p[HEAD + ROW + 11] = 7;
    for i in 0..100 {
        p[HEAD + i * ROW] = i as u32;
    }
    let c = receipt::open(&q, p.clone()).unwrap();
    assert!(c.origin().unwrap().repair);
    assert_eq!(c.read(0).unwrap().proposal.effect, -800);
    assert_eq!(c.read(0).unwrap().memory.unwrap().context, Some(7200));
    p[12] = 2;
    assert_eq!(receipt::open(&q, p.clone()), Err(BAD));
    p[12] = 3;
    assert_eq!(receipt::open(&q, p), Err(BAD));
}

#[test]
fn given_a_direct_witness_when_the_report_returns_then_group_the_echo_once() {
    let c = relayed();
    assert_eq!(format!("{c:?}"), "Circuit { .. }");
    assert_eq!(c.channel(0, 1), Some(Channel::Speaking));
    assert_eq!(c.channel(0, 2), Some(Channel::Echo));
    assert_eq!(c.channel(1, 2), Some(Channel::Speaking));
    assert_eq!(c.channel(2, 2), Some(Channel::Echo));
    assert_eq!(c.channel(3, 1), Some(Channel::Fragment));
    assert_eq!(c.channel(4, 1), Some(Channel::Outside));
    assert_eq!(c.channel(5, 1), Some(Channel::Absent));
    assert_eq!(c.channel(100, 1), None);
    assert!(c.read_at(0, 0) == c.read(0));
    assert!(c.read_at(2, 1) == c.read(2));
    assert!(c.read(3).unwrap().memory.is_none());
    assert_eq!(c.turn(2).unwrap().previous, Some(2));
    assert_eq!(c.journey(1).unwrap().seat, 2);
}

#[test]
fn given_a_correction_when_received_then_keep_old_versions_and_replace_only_once() {
    let c = relayed();
    let next = receipt::advance(&c, window(), amendment(&c)).unwrap();
    let old = next.read_at(1, 1).unwrap();
    let revised = next.read(1).unwrap();
    assert_eq!(next.channel(1, 3), Some(Channel::Received));
    assert_eq!(old.memory.unwrap().version, Version::Heard);
    assert_eq!(old.memory.unwrap().context, None);
    assert_eq!(old.proposal.limit, 1);
    assert_eq!(revised.memory.unwrap().version, Version::Amended);
    assert_eq!(revised.memory.unwrap().context, Some(5));
    assert_eq!(revised.memory.unwrap().replaces, Some(2));
    assert_eq!(revised.proposal.limit, 5);
    assert_eq!(next.request(window()), Err(Error::Reference));
}

#[test]
fn given_a_branch_when_requesting_a_turn_then_only_change_the_approved_window() {
    let c = initial();
    let q = c.request(window()).unwrap();
    assert_eq!(&q[32..36], &[1, 5, 2, 3000]);
    assert_eq!(&q[36..], &c.current()[36..]);
    assert!(
        c.request(Window {
            reach: 10,
            ..window()
        })
        .is_err()
    );
    assert!(
        c.request(Window {
            seconds: 6,
            ..window()
        })
        .is_err()
    );
    assert!(
        c.request(Window {
            minimum_interest: 10001,
            ..window()
        })
        .is_err()
    );
}

fn silent(c: &Circuit, reason: u32) -> Vec<u32> {
    let mut p = c.current().to_vec();
    p[5] = 1;
    p[17..19].copy_from_slice(&[15602, reason]);
    p
}

#[test]
fn given_no_speech_when_reading_the_attempt_then_retain_the_reason_and_no_recipient() {
    let c = initial();
    let w = Window {
        open: false,
        ..window()
    };
    let next = receipt::advance(&c, w, silent(&c, 2)).unwrap();
    assert_eq!(next.turn(1).unwrap().silence, Some(Silence::Closed));
    assert_eq!(next.channel(1, 1), None);
    assert!(c.read(1) == next.read(1));
    let w = Window {
        seconds: 1,
        ..window()
    };
    let short = receipt::advance(&c, w, silent(&c, 3)).unwrap();
    assert_eq!(short.turn(1).unwrap().silence, Some(Silence::Short));
    let w = Window {
        minimum_interest: 9000,
        ..window()
    };
    let low = receipt::advance(&c, w, silent(&c, 5)).unwrap();
    assert_eq!(low.turn(1).unwrap().silence, Some(Silence::Unmotivated));
}

#[test]
fn given_an_open_window_when_a_reply_claims_it_was_closed_then_reject_the_contradiction() {
    let c = initial();
    assert_eq!(receipt::advance(&c, window(), silent(&c, 2)), Err(BAD));
}

fn bad_open(index: usize, value: u32) {
    let (q, mut p) = cohort();
    p[index] = value;
    assert_eq!(receipt::open(&q, p), Err(BAD), "{index}");
}

#[test]
fn given_a_corrupt_sale_when_binding_then_require_the_precise_ticket_and_header() {
    let (q, p) = cohort();
    assert_eq!(receipt::open(&q, p[1..].to_vec()), Err(BAD));
    bad_open(0, 0);
    bad_open(3, 10);
    bad_open(5, 2);
    bad_open(6, 0);
    bad_open(6, 101);
    bad_open(7, 1);
    bad_open(7, 7);
    bad_open(8, 14400);
    bad_open(9, 4);
    bad_open(10, 5);
    bad_open(11, 4);
    bad_open(12, 2);
    bad_open(13, 10001);
    bad_open(14, 15599);
    bad_open(15, 17221);
    bad_open(16, 1);
}

#[test]
fn given_exclusive_seats_when_forging_a_trip_then_reject_duplicate_or_unreachable_attendance() {
    bad_open(HEAD, 12);
    bad_open(HEAD + 1, 101);
    bad_open(HEAD + 1, 2);
    bad_open(HEAD + 2, 1);
    bad_open(HEAD + 3, 15665);
    bad_open(HEAD + 4, 1);
    bad_open(HEAD + 5, 0);
    bad_open(HEAD + 9, 10001);
    bad_open(HEAD + 10, (-10001i32) as u32);
    bad_open(HEAD + 11, 6);
    bad_open(HEAD + 12, 1);
    bad_open(HEAD + ROW + 1, 1);
    bad_open(HEAD + ROW + 5, 1);
    bad_open(HEAD + ROW + 8, 1);
    bad_open(HEAD + 5 * ROW + 1, 2);
    bad_open(HEAD + 5 * ROW + 2, 1);
}

fn bad_report(i: usize, v: u32) {
    let c = initial();
    let mut p = report(&c);
    p[i] = v;
    assert_eq!(receipt::advance(&c, window(), p), Err(BAD), "{i}");
}

#[test]
fn given_an_utterance_when_forging_a_reception_then_check_speaker_time_and_causal_links() {
    bad_report(0, 0);
    bad_report(5, 2);
    bad_report(6, 2);
    bad_report(16, 0);
    bad_report(16, 2);
    bad_report(17, 0);
    bad_report(18, 2);
    bad_report(18, 6);
    bad_report(19, 0);
    bad_report(20, 96);
    bad_report(30, 1);
    bad_report(HEAD + 1, 2);
    bad_report(HEAD + 12, 0);
    bad_report(HEAD + 12, 3);
    let listener = HEAD + ROW;
    bad_report(listener + 5, 4);
    bad_report(listener + 6, 3);
    bad_report(listener + 7, 15700);
    bad_report(listener + 8, 3);
    bad_report(listener + 9, 0);
    bad_report(listener + 12, 7);
    bad_report(listener + 13, 1);
    bad_report(HEAD + 3 * ROW + 12, 4);
    bad_report(HEAD + 3 * ROW + 12, 2);
    bad_report(HEAD + 4 * ROW + 12, 3);
}

#[test]
fn given_a_known_origin_when_echoing_then_reject_duplicate_votes_and_unbound_amendments() {
    let c = reported();
    let mut p = echo(&c);
    p[HEAD + 10] = 1;
    assert_eq!(receipt::advance(&c, window(), p), Err(BAD));
    let mut p = echo(&c);
    p[HEAD + 12] = 4;
    assert_eq!(receipt::advance(&c, window(), p), Err(BAD));
    let c = relayed();
    let mut p = amendment(&c);
    p[HEAD + ROW + 13] = 0;
    assert_eq!(receipt::advance(&c, window(), p), Err(BAD));
}

#[test]
fn given_a_closed_gate_when_forcing_a_message_then_reject_damaged_causes() {
    let c = initial();
    let w = Window {
        open: false,
        ..window()
    };
    assert_eq!(receipt::advance(&c, w, report(&c)), Err(BAD));
    let w = Window {
        seconds: 0,
        ..window()
    };
    assert_eq!(receipt::advance(&c, w, report(&c)), Err(BAD));
    let w = Window {
        minimum_interest: 8001,
        ..window()
    };
    assert_eq!(receipt::advance(&c, w, report(&c)), Err(BAD));
}

#[test]
fn given_an_absent_witness_when_silent_then_keep_personal_experience_and_nothing_else() {
    let (mut q, mut p) = cohort();
    q[HEAD + 5] = 15300;
    p[HEAD + 1..HEAD + 4].fill(0);
    let c = receipt::open(&q, p).unwrap();
    let next = receipt::advance(&c, window(), silent(&c, 4)).unwrap();
    assert_eq!(next.turn(1).unwrap().silence, Some(Silence::NoSource));
    assert_eq!(
        next.read(0).unwrap().memory.unwrap().version,
        Version::Direct
    );
    assert!(next.read(1).unwrap().memory.is_none());
    assert!(next.journey(0).is_none());
    assert_eq!(receipt::advance(&c, window(), silent(&c, 1)), Err(BAD));
}

#[test]
fn given_no_origin_when_silent_then_reject_an_unrelated_refusal() {
    let (mut q, mut p) = cohort();
    q[HEAD + 6..HEAD + 11].fill(0);
    p[6..14].fill(0);
    p[HEAD + 5..HEAD + 10].fill(0);
    for i in 0..5 {
        p[HEAD + i * ROW + 1..HEAD + i * ROW + 4].fill(0);
    }
    let c = receipt::open(&q, p).unwrap();
    let next = receipt::advance(&c, window(), silent(&c, 1)).unwrap();
    assert_eq!(next.turn(1).unwrap().silence, Some(Silence::NoFact));
    assert_eq!(receipt::advance(&c, window(), silent(&c, 2)), Err(BAD));
}

#[test]
fn given_a_short_report_when_correcting_then_a_fragment_is_not_a_replaceable_copy() {
    let c = initial();
    let one = Window {
        reach: 1,
        ..window()
    };
    let mut p = report(&c);
    p[20..27].copy_from_slice(&[95, 1, 2, 1, 1, 0, 0]);
    let k = HEAD + 2 * ROW;
    p[k + 5..k + 13].copy_from_slice(&[0, 0, 0, 0, 0, 0, 5, 3]);
    p[k + ROW + 12] = 2;
    let c = receipt::advance(&c, one, p).unwrap();
    let mut p = c.current().to_vec();
    p[5] = 2;
    p[16..27].copy_from_slice(&[0, 15607, 2, 0, 0, 0, 0, 0, 0, 0, 0]);
    for i in 0..5 {
        p[HEAD + i * ROW + 12] = 0;
    }
    let c = receipt::advance(&c, Window { open: false, ..one }, p).unwrap();
    let mut p = amendment(&c);
    p[20..27].copy_from_slice(&[95, 1, 1, 1, 1, 0, 1]);
    p[k + 5..k + 14].copy_from_slice(&[0, 0, 0, 0, 0, 0, 5, 6, 0]);
    p[k + ROW + 12] = 3;
    p[k + 2 * ROW + 12] = 2;
    let c = receipt::advance(&c, window(), p).unwrap();
    assert_eq!(c.channel(2, 3), Some(Channel::Unrelated));
    assert!(c.read(2).unwrap().memory.is_none());
}

#[test]
fn given_a_detached_ticket_when_travel_times_differ_then_refuse_the_commercial_source() {
    invalid_day(|d| d.receipts[1].quote.ticket.as_mut().unwrap().outward += 1);
    invalid_day(|d| d.receipts[1].quote.ticket.as_mut().unwrap().returning += 1);
}

#[test]
fn given_a_finished_sale_when_its_source_lacks_delivery_or_deposit_then_reject_the_origin() {
    let (mut q, p) = cohort();
    q[HEAD + 9] = 0;
    assert_eq!(receipt::open(&q, p.clone()), Err(BAD));
    q[HEAD + 9] = 1;
    q[HEAD + 7] = 0;
    assert_eq!(receipt::open(&q, p.clone()), Err(BAD));
    q[HEAD + 7] = 1;
    q[HEAD + 4] = 15561;
    assert_eq!(receipt::open(&q, p), Err(BAD));
}

#[test]
fn given_a_silent_first_slot_when_nobody_heard_then_require_a_source_for_the_relay() {
    let c = initial();
    let first = receipt::advance(
        &c,
        Window {
            open: false,
            ..window()
        },
        silent(&c, 2),
    )
    .unwrap();
    let mut p = first.current().to_vec();
    p[5] = 2;
    p[17] = 15607;
    p[18] = 4;
    let second = receipt::advance(&first, window(), p).unwrap();
    assert_eq!(second.turn(2).unwrap().silence, Some(Silence::NoSource));
    assert!(second.read(1).unwrap().memory.is_none());
    assert_eq!(receipt::advance(&c, window(), Vec::new()), Err(BAD));
    bad_report(16, 6);
    bad_report(HEAD + ROW + 12, 6);
}
