//! Framing and forged receipt controls, with no host execution of market rules.
use super::*;
use crate::{production::Worker, routines::Period};

fn book(id: u32) -> Book {
    Book {
        actor: id,
        food: 1,
        wear: None,
        mean: 700,
        debt: None,
        rights: 0,
        custody: None,
    }
}

fn quote(id: u32) -> Quote {
    Quote {
        opening: book(id),
        resident: Resident {
            account: Worker { id, cash: 20 },
            home: Home::Existing(id),
            place: 1,
            skill: 0,
            fixed: false,
            calendar: Calendar {
                actor: id,
                free: Period {
                    from: 0,
                    until: DAY,
                },
                hunger: Need::default(),
                debt: 0,
            },
        },
        cash: 20,
        installment: 0,
        produced: 0,
        worked: 0,
        donor: None,
        pantry: 1,
        surplus: 0,
        mean: 700,
        bid: 0,
        ask: 0,
        merchant: None,
        decision: Decision::Supplied,
        ticket: None,
    }
}

#[test]
fn given_an_old_bill_when_partially_paid_then_keep_the_delivery_and_original_creditor() {
    let mut q = quote(1);
    let bill = Debt {
        day: 0,
        creditor: 2,
        price: 5,
        amount: 4,
    };
    q.opening.debt = Some(bill);
    q.installment = 2;
    assert!(q.unpaid() == Some(Debt { amount: 2, ..bill }));
    q.installment = 4;
    assert!(q.unpaid().is_none());
}

#[test]
fn given_a_stale_answer_when_matching_then_a_changed_prefix_is_distinct() {
    let a = wire::bind(2, &[3], &[2]);
    assert_eq!(a, wire::bind(2, &[3], &[2]));
    assert_ne!(a, wire::bind(2, &[4], &[2]));
    assert_ne!(a, wire::bind(1, &[3], &[2]));
}

#[test]
fn given_malformed_wear_when_starting_then_never_pack_an_invalid_need() {
    let missing = Need {
        points: 0,
        remainder: u32::MAX,
    };
    let saturated = Need {
        points: 10000,
        remainder: 1,
    };
    assert!(valid_need(Need::default()));
    assert!(!valid_need(missing));
    assert!(!valid_need(saturated));
    assert!(!valid_need(Need {
        points: u32::MAX,
        remainder: 0
    }));
}

#[test]
fn given_a_moved_entitlement_when_reconciling_then_reject_the_forged_distribution() {
    assert!(allocation(100, 100, 20, 0, 120));
    assert!(!allocation(99, 100, 20, 0, 120));
    assert!(!allocation(100, 100, 21, 0, 120));
    assert!(!allocation(100, 100, 20, 1, 120));
    assert!(!allocation(100, 100, u32::MAX, 0, 120));
}

const TERMS: Terms = Terms {
    hours: 3,
    calls: [200, 60, 60],
    cycles: 16,
    learned: true,
    minimum_skill: 0,
};

#[test]
fn given_changed_work_hours_when_comparing_tickets_then_bind_the_actual_offers() {
    let mut changed = TERMS;
    changed.calls[0] += 1;
    assert_ne!(wire::terms_key(2, TERMS), wire::terms_key(2, changed));
}

#[test]
fn given_a_paid_retry_when_disputing_then_refuse_a_second_payment_decision() {
    let t = Ticket {
        day: 0,
        buyer: 1,
        seller: 2,
        chain: 3,
        price: 0,
        reserved: 0,
        outward: 40,
        returning: 43,
        place: 42,
    };
    assert!(!wire::legal(Response::Disputed(t)));
    assert!(wire::legal(Response::Blocked(t)));
}

const SINGLE: Terms = Terms {
    calls: [90, 0, 0],
    cycles: 6,
    hours: 1,
    learned: false,
    minimum_skill: 0,
};

fn fixture() -> (Market, Schedule) {
    let (schedule, after, recipe) = shifts::tests::household_fixture();
    let mut books = (0..100)
        .map(|id| Book {
            food: 0,
            ..book(id)
        })
        .collect::<Vec<_>>();
    books[0].wear = Some(Need::default());
    (
        Market {
            services: Vec::new(),
            schedule,
            books,
            recipe,
            chain: 5,
        },
        after,
    )
}

// Recorded shapes, never computed by executing a domain step on the host.
fn offers() -> Vec<u32> {
    let mut w = vec![1, 0, 86400, 2, 42, 20, 6, 5, 1, 5, 0, 0, 0, 0];
    w.extend([600, 0, 0, 0, 0, 5, 0, 1, 0, 0, 0, 0, 0, 0, 700]);
    w.extend([5, 0, 0, 0, 0, 0, 0, 0, 5, 4, 5, 5, 1, 6, 700]);
    for _ in 2..100 {
        w.extend([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 700]);
    }
    w
}

fn closing() -> Vec<u32> {
    let mut w = vec![2, 0, 86400, 2, 42, 20, 0, 0, 6, 0, 0, 0, 1, 5];
    w.extend([605, 0, 0, 0, 0, 0, 700, 0, 0, 1200000, 0, 5, 31, 0, 0]);
    w.extend([0, 0, 0, 0, 5, 1, 700, 0, 0, u32::MAX, 17280000, 1, 1, 0, 1]);
    for id in 2..100 {
        w.extend([0, 0, 0, 0, 0, 0, 700, 0, 0, u32::MAX, 21600000, 0, 0, 0, id]);
    }
    w
}

fn pending() -> Pending {
    let (market, after) = fixture();
    market.read(after, SINGLE, 9, &offers()).unwrap()
}

#[test]
fn given_a_complete_cut_when_reading_then_keep_the_previous_state_and_every_movement() {
    let (start, after) = fixture();
    assert_eq!(start.encode(&after, SINGLE, 0).unwrap().len(), 1514);
    let cut = pending();
    assert_eq!(format!("{cut:?}"), "Pending { .. }");
    assert_eq!(cut.schedule().clock().now, 3600);
    assert_eq!(cut.quotes()[1].merchant, Some(0));
    let input = cut.encode(Response::Arrived).unwrap();
    assert_eq!(input.len(), 1514);
    assert_eq!(&input[29..39], &[1, 5, 0, 0, 0, 0, 0, 1, 5, 5]);
    let (market, day) = cut.read(Response::Arrived, 11, &closing()).unwrap();
    assert_eq!(format!("{market:?}"), "Market { .. }");
    assert_eq!(market.schedule().clock().now, 86400);
    assert_eq!(market.schedule().people()[0].calendar.free.from, 86400);
    assert_eq!(market.schedule().people()[1].account.cash, 0);
    assert_eq!(market.books()[1].food, 0);
    assert_eq!(market.schedule().station().food.portions, 20);
    assert_eq!(day.work[0].production.unwrap().paid, 600);
    assert_eq!(day.receipts[1].meals, 1);
    assert_eq!(start.schedule().clock().now, 0);
    assert_eq!(day.audit(), Ok(()));
}

fn reject_offer(index: usize, value: u32) {
    let (market, after) = fixture();
    let mut frame = offers();
    frame[index] = value;
    assert!(
        matches!(market.read(after, SINGLE, 9, &frame), Err(BAD)),
        "offer {index}"
    );
}

#[test]
fn given_a_forged_offer_when_reading_then_refuse_header_inventory_and_financial_mismatches() {
    reject_offer(0, 2);
    reject_offer(2, 1);
    reject_offer(3, 1);
    reject_offer(4, 55);
    reject_offer(5, 21);
    reject_offer(7, 0);
    reject_offer(8, 2);
    reject_offer(9, 6);
    reject_offer(10, 4);
    reject_offer(14, 601);
    reject_offer(15, 1);
    reject_offer(16, 4);
    reject_offer(17, 3);
    reject_offer(18, 3);
    reject_offer(19, 6);
    reject_offer(20, 1);
    reject_offer(21, 0);
    reject_offer(21, 2);
    reject_offer(21, 101);
    reject_offer(28, 0);
    reject_offer(37, 15);
    reject_offer(38, 6);
    reject_offer(39, 6);
    reject_offer(40, 2);
    reject_offer(41, 0);
    reject_offer(41, 2);
    reject_offer(42, 7);
    reject_offer(42, 5);
}

fn reject_close(index: usize, value: u32) {
    let mut frame = closing();
    frame[index] = value;
    assert!(
        matches!(pending().read(Response::Arrived, 11, &frame), Err(BAD)),
        "closing {index}"
    );
}

#[test]
fn given_a_forged_closing_when_reading_then_reject_money_stock_needs_and_principal() {
    reject_close(0, 1);
    reject_close(1, 1);
    reject_close(3, 0);
    reject_close(5, 19);
    reject_close(10, 7);
    reject_close(14, 606);
    reject_close(15, 2);
    reject_close(16, 1);
    reject_close(17, 1);
    reject_close(20, 705);
    reject_close(21, 1);
    reject_close(22, 7);
    reject_close(23, u32::MAX);
    reject_close(24, u32::MAX);
    reject_close(25, 6);
    reject_close(26, 63);
    reject_close(27, 1);
    reject_close(28, 90);
    reject_close(33, 0);
    reject_close(34, 0);
    reject_close(38, 50);
    reject_close(40, 0);
}

#[test]
fn given_truncated_records_when_decoding_then_refuse_both_pages() {
    let (market, after) = fixture();
    assert!(
        market
            .read(after.clone(), SINGLE, 9, &offers()[..1513])
            .is_err()
    );
    assert!(market.read(after, SINGLE, 9, &[]).is_err());
    assert!(
        pending()
            .read(Response::Arrived, 11, &closing()[..1513])
            .is_err()
    );
}

#[test]
fn given_a_block_when_confirming_then_keep_one_prepaid_lot_and_reject_stale_answers() {
    let cut = pending();
    let t = cut.quotes[1].ticket.unwrap();
    let answer = Response::Blocked(t);
    assert_eq!(&cut.encode(answer).unwrap()[9..11], &[1, 2]);
    assert_eq!(
        cut.encode(Response::Blocked(Ticket { chain: 91, ..t })),
        Err(Error::Reference)
    );
    let mut frame = closing();
    frame[8] = 5;
    frame[11] = 1;
    frame[12] = 0;
    frame[32] = 1;
    frame[34] = 0;
    frame[39] = 21600000;
    frame[40] = 0;
    frame[41] = 0;
    let (after, day) = cut.read(answer, 5, &frame).unwrap();
    assert!(after.books()[1].custody.is_some());
    assert!(!day.receipts[1].delivered);
    assert_eq!(day.receipts[1].payment, 5);
}

#[test]
fn given_a_disputed_ticket_when_released_then_count_the_perishable_exactly_once() {
    let cut = pending();
    let answer = Response::Disputed(cut.quotes[1].ticket.unwrap());
    assert_eq!(&cut.encode(answer).unwrap()[9..11], &[2, 2]);
    let mut frame = closing();
    frame[8..14].copy_from_slice(&[5, 1, 0, 0, 0, 0]);
    frame[14] = 600;
    frame[21] = 1;
    frame[29] = 5;
    frame[33] = 0;
    frame[34] = 0;
    frame[39] = 21600000;
    frame[40] = 0;
    frame[41] = 0;
    let (after, day) = cut.read(answer, 5, &frame).unwrap();
    assert!(after.books()[1].custody.is_none());
    assert_eq!(day.receipts[0].lost, 1);
    assert_eq!(day.receipts[1].payment, 0);
}

fn mutate(change: impl FnOnce(&mut Day)) {
    let mut day = pending().read(Response::Arrived, 5, &closing()).unwrap().1;
    change(&mut day);
    assert!(day.audit().is_err());
}

#[test]
fn given_an_unbalanced_day_when_auditing_then_identify_a_broken_account() {
    mutate(|d| d.lots += 1);
    mutate(|d| d.reserved += 1);
    mutate(|d| d.after.inputs += 1);
    mutate(|d| d.after.cash += 1);
    mutate(|d| d.after.food.portions += 1);
    mutate(|d| d.receipts[0].quote.opening.rights += 1);
    mutate(|d| d.receipts[1].quote.installment = 1);
    mutate(|d| d.receipts[0].book.actor = 1);
    mutate(|d| d.receipts[0].quote.opening.food = 6);
    mutate(|d| {
        d.receipts[1].quote.opening.debt = Some(Debt {
            day: 0,
            creditor: 0,
            price: 5,
            amount: 1,
        })
    });
    mutate(|d| d.receipts[0].cash += 1);
    mutate(|d| d.receipts[0].lost += 1);
    mutate(|d| d.receipts[1].meals = 32);
    mutate(|d| d.receipts.swap(0, 1));
    mutate(|d| d.work.clear());
}

fn intervention(market: &Market) -> Service {
    let mut workshop = market.schedule().station();
    workshop.closed_at = 20_300;
    workshop.revision += 1;
    workshop.inputs -= 1;
    Service {
        workshop,
        customer: Worker { id: 0, cash: 600 },
        provider: Worker { id: 1, cash: 5 },
        started: 20_000,
        wear: Need::default(),
    }
}

#[test]
fn given_confirmed_work_after_pickup_when_importing_then_conserve_books_and_reject_replay() {
    let (market, _) = pending().read(Response::Arrived, 5, &closing()).unwrap();
    let entry = intervention(&market);
    let next = market.with_service(entry).unwrap();
    assert_eq!(next.schedule().station().inputs, 4);
    assert_eq!(next.schedule().people()[1].account.cash, 5);
    assert_eq!(next.books()[0].wear, Some(Need::default()));
    assert_eq!(next.with_service(entry), Err(Error::Reference));
    let mut invalid = entry;
    invalid.provider.cash = 6;
    assert_eq!(market.with_service(invalid), Err(Error::Reference));
    invalid = entry;
    invalid.started = 17_260;
    assert_eq!(market.with_service(invalid), Err(Error::Reference));
    invalid = entry;
    invalid.workshop.inputs = 6;
    assert_eq!(market.with_service(invalid), Err(Error::Reference));
}

#[test]
fn given_financed_delivery_when_collecting_then_charge_once_and_pair_the_right() {
    let (market, after) = fixture();
    let mut w = offers();
    w[9] = 1;
    w[40] = 1;
    let mut q = market.read(after.clone(), SINGLE, 9, &offers()).unwrap();
    q.quotes[1].resident.account.cash = 3;
    q.quotes[1].cash = 3;
    q.quotes[1].ticket.as_mut().unwrap().reserved = 1;
    q.reserved = 1;
    let mut frame = closing();
    frame[6..8].copy_from_slice(&[4, 4]);
    frame[13] = 1;
    frame[14] = 601;
    frame[22] = 4;
    frame[29..34].copy_from_slice(&[2, 4, 1, 0, 1]);
    let mut prior = q.schedule.take_reports();
    prior[0].decisions[1].before.account.cash = 3;
    q.schedule.test_reports(prior);
    assert!(market.read(after, SINGLE, 9, &w).is_err());
    let mut corrupt = frame.clone();
    corrupt[31] = 3;
    assert!(q.clone().read(Response::Arrived, 8, &corrupt).is_err());
    let (next, day) = q.read(Response::Arrived, 8, &frame).unwrap();
    assert_eq!(next.books()[0].rights, 4);
    assert_eq!(day.receipts[1].payment, 1);
    assert!(
        day.receipts[1].book.debt
            == Some(Debt {
                day: 0,
                price: 5,
                creditor: 0,
                amount: 4
            })
    );
}

#[test]
fn given_a_retry_when_decoding_then_preserve_the_unpaid_delivery_boundary() {
    let (mut market, after) = fixture();
    market.books[1].custody = Some(Custody {
        day: 0,
        seller: 0,
        price: 5,
    });
    let mut w = offers();
    w[8] = 0;
    w[9] = 0;
    w[20] = 1;
    w[33] = 1;
    w[37..43].copy_from_slice(&[0, 0, 0, 0, 0, 2]);
    let cut = market.read(after, SINGLE, 9, &w).unwrap();
    let t = cut.quotes[1].ticket.unwrap();
    assert_eq!((t.price, t.reserved, t.seller), (0, 0, 0));
    assert_eq!(cut.encode(Response::Disputed(t)), Err(Error::Reference));
    assert_eq!(cut.encode(Response::Arrived).unwrap()[33], 1);
    let mut frame = closing();
    frame[9] = 1;
    frame[13] = 0;
    frame[14] = 600;
    frame[21] = 1;
    frame[29] = 5;
    frame[33] = 0;
    let (next, day) = cut.read(Response::Arrived, 8, &frame).unwrap();
    assert!(next.books()[1].custody.is_none());
    assert_eq!(day.receipts[1].payment, 0);
}

#[test]
fn given_an_adaptive_bid_when_decoding_then_only_accept_the_lower_midpoint() {
    let (market, after) = fixture();
    let mut w = offers();
    let terms = Terms {
        learned: true,
        ..SINGLE
    };
    assert!(market.read(after.clone(), terms, 9, &w).is_err());
    w[37] = 6;
    let pending = market.read(after, terms, 9, &w).unwrap();
    let mut f = closing();
    f[35] = 650;
    let (next, _) = pending.read(Response::Arrived, 10, &f).unwrap();
    assert_eq!(next.books()[1].mean, 650);
}

fn reject_service(change: impl FnOnce(&mut Service)) {
    let (market, _) = pending().read(Response::Arrived, 5, &closing()).unwrap();
    let mut entry = intervention(&market);
    change(&mut entry);
    assert_eq!(market.with_service(entry), Err(Error::Reference));
}

#[test]
fn given_an_untrusted_service_when_binding_then_reject_creation_or_overlapping_time() {
    reject_service(|s| s.workshop.cash = 0);
    reject_service(|s| s.workshop.food.portions = 10);
    reject_service(|s| s.started += 1);
    reject_service(|s| {
        s.started = 34_500;
        s.workshop.closed_at = 34_800;
    });
    reject_service(|s| {
        s.started = 17_000;
        s.workshop.closed_at = 17_300;
    });
    reject_service(|s| {
        s.started = 86_390;
        s.workshop.closed_at = 86_690;
    });
    reject_service(|s| s.provider.id = s.customer.id);
    reject_service(|s| s.customer.id = 2);
    reject_service(|s| s.customer.id = 101);
    reject_service(|s| s.provider.id = 101);
    reject_service(|s| s.customer.cash = 606);
    reject_service(|s| s.wear.remainder = 3600);
}

#[test]
fn given_a_changed_record_when_auditing_then_bind_each_reservation_to_its_offer() {
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().seller = 5);
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().day = DAY);
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().buyer = 5);
    mutate(|d| d.receipts[1].quote.decision = Decision::Refused);
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().price = u32::MAX);
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().place = 5);
    mutate(|d| d.receipts[0].quote.worked = 0);
    mutate(|d| d.receipts[1].quote.opening.rights = 1);
    mutate(|d| {
        d.receipts[1].book.custody = Some(Custody {
            day: 0,
            seller: 0,
            price: 5,
        })
    });
    mutate(|d| d.work[0].production.as_mut().unwrap().worker.id = 5);
    mutate(|d| d.work[0].grant.as_mut().unwrap().granted = false);
    mutate(|d| d.response = Response::Disputed(d.receipts[1].quote.ticket.unwrap()));
}

#[test]
fn given_an_impossible_price_when_auditing_then_protect_bounded_arithmetic() {
    mutate(|d| {
        d.terms.learned = true;
        d.receipts[1].quote.bid = u32::MAX;
    });
    mutate(|d| d.receipts[1].quote.ask = u32::MAX);
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().reserved = u32::MAX);
}

fn settlement(schedule: &Schedule) -> crate::world_map::authored::Settlement<'static> {
    use crate::world_map::{
        Readiness,
        authored::{Founder, Initial, Settlement, Settler},
    };
    const FIXED: [Founder; 1] = [Founder {
        account: Worker { id: 1, cash: 5 },
        home: 2,
    }];
    let people = schedule
        .people()
        .iter()
        .map(|p| Settler {
            home: p.home,
            account: p.account,
            allocated: false,
        })
        .collect();
    Settlement {
        initial: Initial {
            people: &FIXED,
            ..Initial::default()
        },
        readiness: Readiness::Crisis,
        distributed: 0,
        remaining: 20,
        shortage: 100,
        people,
        holders: Vec::new(),
    }
}

fn foundation(schedule: &Schedule, values: Values) -> Foundation<'static> {
    use crate::parameters::{Aptitude, Forecast};
    let census = settlement(schedule);
    let forecast = Forecast {
        values,
        by_time: 36,
        by_material: 6,
        by_cash: 50,
        potential: 6,
        payroll: 600,
    };
    let profiles = (0..100)
        .map(|actor| Aptitude {
            actor,
            food: 5000,
            repair: 2000,
            tool: None,
            draw: [0; 4],
        })
        .collect();
    Foundation {
        seed: 5,
        settlement: census,
        station: schedule.station(),
        forecast,
        profiles,
        openings: Vec::new(),
    }
}

#[test]
fn given_an_authored_profile_when_connecting_then_reject_forged_cash_tool_and_allocation() {
    let (schedule, _, values) = shifts::tests::household_fixture();
    let mut base = foundation(&schedule, values);
    assert_eq!(integrity(&base), Ok(()));
    let ready = Market::connect(schedule.clone(), &base).unwrap();
    assert_eq!(ready.books().len(), 100);
    base.settlement.people[12].allocated = true;
    assert_eq!(integrity(&base), Err(Error::Reference));
    base.settlement.people[12].allocated = false;
    base.profiles[8].tool = Some(Need {
        points: 0,
        remainder: u32::MAX,
    });
    assert_eq!(integrity(&base), Err(Error::Reference));
    base.profiles[8].tool = None;
    base.settlement.people[1].account.cash = 6;
    assert_eq!(integrity(&base), Err(Error::Reference));
    base.settlement.people[1].account.cash = 5;
    base.profiles[8].actor = 3;
    assert_eq!(
        Market::connect(schedule.clone(), &base),
        Err(Error::Reference)
    );
    base.profiles[8].actor = 8;
    base.settlement.people[8].account.id = 3;
    assert_eq!(Market::connect(schedule, &base), Err(Error::Reference));
}

#[test]
fn given_an_open_claim_when_encoding_then_preserve_the_date_and_amount() {
    let (mut market, after) = fixture();
    market.books[1].debt = Some(Debt {
        day: 0,
        price: 5,
        amount: 4,
        creditor: 0,
    });
    let w = market.encode(&after, SINGLE, DAY).unwrap();
    assert_eq!(&w[35..37], &[4, 1]);
    assert_eq!(w[43], 5);
    market.books[1].debt.as_mut().unwrap().creditor = 1000;
    assert!(market.encode(&after, SINGLE, DAY).is_err());
    market.books[1].actor = 199;
    assert!(market.encode(&after, SINGLE, DAY).is_err());
}

#[test]
fn given_unrelated_work_when_auditing_then_reject_reordered_or_stale_reports() {
    mutate(|d| d.terms.hours = 4);
    mutate(|d| d.terms.hours = 2);
    mutate(|d| d.terms.cycles += 1);
    mutate(|d| d.terms.calls[0] += 1);
    mutate(|d| d.work[0].offer.day = DAY);
    mutate(|d| d.work[0].offer.index = 1);
    mutate(|d| d.work[0].grant = None);
    mutate(|d| d.work[0].grant.as_mut().unwrap().event.id = 5);
    mutate(|d| d.work[0].grant.as_mut().unwrap().event.start = 5);
    mutate(|d| d.work[0].decisions[3].before.account.cash = 1);
    mutate(|d| d.work[0].decisions[1].before.account.id = 7);
    mutate(|d| d.work[0].decisions.clear());
    mutate(|d| d.receipts.clear());
    mutate(|d| d.posted = 0);
    mutate(|d| d.receipts[1].quote.ticket.as_mut().unwrap().price = 4);
    mutate(|d| d.receipts[1].quote.resident.home = Home::Existing(1));
}

pub(crate) fn bulletin_fixture() -> (Market, Day) {
    pending().read(Response::Arrived, 5, &closing()).unwrap()
}

// Synthetic cuts for cross-program OFC-02 transport tests only.
impl Market {
    pub(crate) fn repair_samples() -> (Self, Pending, Self, Day) {
        let (mut initial, _) = fixture();
        let open = pending();
        let (mut closed, day) = open
            .clone()
            .read(Response::Arrived, 11, &closing())
            .unwrap();
        for market in [&mut initial, &mut closed] {
            market.schedule.profiles = market
                .books
                .iter()
                .map(|b| crate::parameters::Aptitude {
                    actor: b.actor,
                    food: 0,
                    repair: 4000,
                    tool: b.wear,
                    draw: [0; 4],
                })
                .collect();
        }
        (initial, open, closed, day)
    }
}

#[test]
fn given_a_copied_day_when_hunger_exceeds_the_ceiling_then_reject_the_ledger() {
    mutate(|d| d.receipts[0].hunger.points = 10_001);
}

#[test]
fn given_a_copied_day_when_wear_has_extra_seconds_at_the_cap_then_refuse_it() {
    mutate(|d| {
        d.receipts[0].book.wear = Some(Need {
            points: 10_000,
            remainder: 1,
        })
    });
}

mod diagnosis;
