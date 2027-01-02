use super::*;
use crate::{
    clock::{Resolution, Tick},
    households::Market,
};

fn sample() -> Queue {
    Queue::read(&Market::repair_samples().1, 0).unwrap()
}

fn granted(queue: &Queue) -> AgendaCut {
    let event = queue.clock.events[0];
    let clock = Clock {
        now: 14400,
        seed: queue.clock.seed,
        cursor: queue.clock.cursor + 1,
        events: vec![],
    };
    AgendaCut {
        tick: Tick {
            clock,
            resolved: vec![Resolution {
                event,
                granted: true,
                draw: 19,
            }],
            active: vec![],
            next: [0; 4],
        },
        receipts: vec![Receipt {
            id: event.id,
            fee: 5,
            retry_at: None,
        }],
    }
}

#[test]
fn given_a_real_quote_when_binding_the_grant_then_keep_edges_buyer_and_payment() {
    let queue = sample();
    assert_eq!(queue.clock.events.len(), 1);
    assert_eq!(queue.bids[0].funds, 5);
    assert_eq!(queue.bids[0].expected, 1);
    assert_eq!(queue.bids[0].current, 1);
    assert_eq!(queue.clock.events[0].start, 14360);
    assert_eq!(queue.clock.events[0].priority, 40);
    let trip = queue.read_cut(&granted(&queue)).unwrap().unwrap();
    assert_eq!(trip.path.routes, [7]);
    assert_eq!(trip.ticket.buyer, 1);
    assert_eq!(trip.ticket.seller, 0);
    assert_eq!(trip.path.arrival, 14400);
    assert!(Queue::read(&Market::repair_samples().1, 86400).is_err());
}

#[test]
fn given_a_denied_quote_when_reading_the_cut_then_require_zero_fee_and_a_retry_time() {
    let mut queue = sample();
    let mut cut = granted(&queue);
    queue.trips[0].ticket.reserved = 1;
    queue.bids[0].funds = 1;
    assert!(queue.read_cut(&cut).is_err());
    cut.tick.resolved[0].granted = false;
    assert!(queue.read_cut(&cut).is_err());
    cut.receipts[0].fee = 0;
    cut.receipts[0].retry_at = Some(14402);
    assert!(queue.read_cut(&cut).is_err());
    cut.receipts[0].retry_at = Some(14401);
    assert!(queue.read_cut(&cut).unwrap().is_none());
}

#[test]
fn given_empty_reservations_when_confirming_the_clock_then_do_not_create_a_walk() {
    let mut queue = sample();
    let mut cut = granted(&queue);
    queue.clock.events.clear();
    queue.trips.clear();
    queue.bids.clear();
    cut.tick.resolved.clear();
    cut.tick.clock.cursor -= 1;
    cut.receipts.clear();
    assert!(queue.read_cut(&cut).unwrap().is_none());
    cut.tick.clock.now += 1;
    assert!(queue.read_cut(&cut).is_err());
}

fn reject(change: impl FnOnce(&mut AgendaCut)) {
    let queue = sample();
    let mut cut = granted(&queue);
    change(&mut cut);
    assert!(queue.read_cut(&cut).is_err());
}

#[test]
fn given_a_forged_cut_when_consuming_it_then_fail_before_any_projection() {
    reject(|c| c.receipts[0].id += 1);
    reject(|c| c.receipts[0].fee += 1);
    reject(|c| c.receipts[0].retry_at = Some(14401));
    reject(|c| c.receipts.clear());
    reject(|c| c.tick.resolved.clear());
    reject(|c| c.tick.resolved[0].event.actor += 1);
    reject(|c| c.tick.resolved[0].event.id += 1);
    reject(|c| c.tick.clock.events.push(c.tick.resolved[0].event));
    reject(|c| c.tick.clock.seed += 1);
    reject(|c| c.tick.clock.cursor += 1);
    reject(|c| c.tick.active.push(1));
}

#[test]
fn given_duplicate_or_excess_grants_when_reading_then_keep_exclusivity() {
    let mut q = sample();
    let mut cut = granted(&q);
    q.trips.push(q.trips[0].clone());
    q.clock.events.push(q.clock.events[0]);
    q.bids.push(q.bids[0]);
    cut.tick.resolved.push(cut.tick.resolved[0]);
    cut.receipts.push(cut.receipts[0]);
    cut.tick.clock.cursor += 1;
    assert!(q.read_cut(&cut).is_err());
    q.clock.events[1].id += 1;
    q.bids[1].id += 1;
    cut.tick.resolved[1].event.id += 1;
    cut.receipts[1].id += 1;
    assert!(q.read_cut(&cut).is_err());
}

fn reject_quote(change: impl FnOnce(&mut Quote)) {
    let pending = Market::repair_samples().1;
    let mut q = pending.quotes()[1];
    change(&mut q);
    let mut queue = sample();
    assert!(queue.append(&pending, &q, 0).is_err());
    assert_eq!(queue.trips.len(), 1);
}

#[test]
fn given_foreign_quotes_when_booking_then_refuse_an_unbound_presentation() {
    reject_quote(|q| q.resident.place = 9);
    reject_quote(|q| q.resident.account.id = 98);
    reject_quote(|q| q.ticket = None);
    reject_quote(|q| q.ticket.as_mut().unwrap().day = 86400);
    reject_quote(|q| q.ticket.as_mut().unwrap().place = 3);
    reject_quote(|q| q.ticket.as_mut().unwrap().price = 0);
    reject_quote(|q| q.ticket.as_mut().unwrap().reserved = 6);
    reject_quote(|q| q.ticket.as_mut().unwrap().outward = 0);
    reject_quote(|q| q.ticket.as_mut().unwrap().outward = 12000);
    reject_quote(|q| q.ticket.as_mut().unwrap().outward = 18000);
}

#[test]
fn given_the_daily_limit_when_appending_an_extra_ticket_then_never_truncate() {
    let pending = Market::repair_samples().1;
    let mut queue = sample();
    queue.trips.resize(48, queue.trips[0].clone());
    assert!(queue.append(&pending, &pending.quotes()[1], 0).is_err());
    assert!(Queue::read(&pending, u64::MAX).is_err());
    assert!(
        select(
            super::super::device(&super::super::tests::unavailable(), 17),
            &pending,
            0
        )
        .is_err()
    );
}
