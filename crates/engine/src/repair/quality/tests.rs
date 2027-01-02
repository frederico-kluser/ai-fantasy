//! Recorded appointment and inspection pages. No service decision runs here.
use super::*;
use receipt::{Page, assessment};

fn pair() -> (Vec<u32>, Vec<u32>) {
    let mut q = vec![0, 172800, 42, 100, 100000, 0, 1, 2, 1, 0, 176000, 0];
    let mut r = vec![0, 172800, 42, 3, 4, 1, 100, 93, 7, 195300];
    r.extend([1, 1, 7, 0, 1000, 5800, (-300_i32) as u32, 1]);
    r.extend([2, 0, 6, 0, 0, 4800, 600, 1, 1]);
    for i in 0..100 {
        q.extend([i, 0, 0, 0, 0, 40, 51, 172800, 259200, 0, 0, 0, 0, 0, 0]);
        r.extend([i, 0, 0, 0]);
    }
    q[43..47].copy_from_slice(&[100, 5760000, 2880, 1]);
    q[55] = 1000;
    q[58..62].copy_from_slice(&[500, 3840000, 1920, 1]);
    q[66..69].copy_from_slice(&[86400, 1, 2200]);
    r[36] = 1;
    r[42] = 1920;
    (q, r)
}

#[test]
fn given_a_recorded_trade_when_binding_then_keep_the_customers_prior_expectation() {
    let (q, r) = pair();
    let p = Page::read(&q, &r).unwrap();
    let c = p.choice.unwrap();
    assert_eq!((c.actor, c.provider, c.budget), (2, Some(0), 100));
    assert_eq!(c.reason, Reason::Trust);
    assert_eq!(c.bids[0].expected, 5800);
    assert_eq!(c.bids[0].completed, 1);
    assert_eq!(c.bids[1].completed, 0);
    assert_eq!(p.job.unwrap().provider.cash, 7);
    assert!(p.failures.is_empty());
}

fn reject(index: usize, value: u32) {
    let (q, mut r) = pair();
    r[index] = value;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_foreign_or_partial_page_when_reading_then_refuse() {
    let (q, r) = pair();
    assert_eq!(Page::read(&q[..1500], &r).err(), Some(BAD));
    assert_eq!(Page::read(&q, &r[..420]).err(), Some(BAD));
    reject(0, 1);
    reject(1, 0);
    reject(2, 43);
    reject(3, 1);
    reject(3, 0);
    reject(3, 101);
    reject(4, 0);
    reject(5, 3);
    reject(6, 90);
    reject(7, 94);
    reject(8, 0);
    reject(9, 195301);
}

#[test]
fn given_a_changed_bid_when_binding_then_refuse_another_identity_or_source() {
    reject(10, 2);
    reject(11, 2);
    reject(12, 9);
    reject(13, 601);
    reject(14, 0);
    reject(15, 10001);
    reject(16, 100000);
    reject(17, 0);
    reject(25, 2);
    reject(26, 0);
    reject(27, 99);
    reject(36, 0);
    reject(37, 1);
    reject(38, 2880);
    reject(42, 0);
}

#[test]
fn given_an_observation_when_changing_its_origin_then_reject_the_whole_receipt() {
    let data = [1, 172800, 42, 2, 0, 195300, 7, 5800, 4000, 5000];
    let mut r = data.to_vec();
    r.extend([7000, 7000, 2333]);
    assert_eq!(assessment(&data, &r).unwrap(), [7000, 7000, 2333]);
    r[3] = 3;
    assert_eq!(assessment(&data, &r), Err(BAD));
    r[3] = 2;
    r[8] = 3000;
    assert_eq!(assessment(&data, &r), Err(BAD));
    r[8] = 4000;
    r[9] = 3000;
    assert_eq!(assessment(&data, &r), Err(BAD));
    r[9] = 5000;
    r[12] = 0;
    assert_eq!(assessment(&data, &r), Err(BAD));
    assert_eq!(assessment(&data, &r[..10]), Err(BAD));
}

#[test]
fn given_no_repair_history_when_inventing_a_need_then_refuse() {
    let (q, mut r) = pair();
    r[44] = 1;
    r[26] = 2;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_renewed_request_when_omitting_the_first_failure_then_refuse() {
    let (mut q, mut r) = pair();
    q[68] = 1800;
    r[26] = 2;
    r[40] = 1;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_known_defect_when_the_market_forgets_the_waiting_holder_then_refuse() {
    let (mut q, r) = pair();
    q[68] = 1800;
    q[69] = 1920;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_service_unavailable_to_everyone_when_a_budget_is_blamed_then_refuse() {
    let (mut q, mut r) = pair();
    q[3] = 0;
    r[4] = 1;
    r[5] = 0;
    r[7..10].fill(0);
    r[17] = 0;
    r[25] = 0;
    r[38] = 2880;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_customer_with_the_lowest_trust_when_the_delay_peaks_then_accept_the_full_score() {
    let (mut q, mut r) = pair();
    q[5] = 600;
    q[55] = (-10000_i32) as u32;
    r[4] = 3;
    r[5] = 2;
    r[7] = 94;
    r[8] = 6;
    r[13..17].copy_from_slice(&[600, (-10000_i32) as u32, 0, 13100]);
    let page = Page::read(&q, &r).unwrap();
    assert_eq!(page.choice.unwrap().bids[0].score, 13100);
    r[16] = 13101;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_real_receipt_when_a_beginner_quotes_the_experienced_tariff_then_refuse() {
    reject(20, 7);
}

#[test]
fn given_an_experienced_repairer_when_both_balances_repeat_the_cheaper_fee_then_refuse() {
    let (q, mut r) = pair();
    r[12] = 6;
    r[7] = 94;
    r[8] = 6;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_a_prior_receipt_when_the_tool_fails_then_remember_the_first_date_and_exposure() {
    let (mut q, mut r) = pair();
    q[68] = 1800;
    r[26] = 2;
    r[40..42].copy_from_slice(&[1, 1]);
    let page = Page::read(&q, &r).unwrap();
    let [f] = page.failures.as_slice() else {
        panic!()
    };
    assert_eq!((f.day, f.index, f.customer, f.provider), (DAY, 1, 3, 0));
    assert_eq!((f.durability, f.usage), (1800, 1920));
    q[69] = 1920;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
    r[41] = 0;
    assert!(Page::read(&q, &r).unwrap().failures.is_empty());
}

#[test]
fn given_an_unmatched_origin_when_reporting_a_failure_then_reject_it() {
    let (mut q, mut r) = pair();
    r[26] = 2;
    r[40..42].copy_from_slice(&[1, 1]);
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
    q[68] = 1800;
    q[67] = 5;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
    q[67] = 1;
    q[66] = 123;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
    q[66] = 2 * DAY;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_zero_budget_when_no_bid_is_accepted_then_leave_use_and_cash_untouched() {
    let (mut q, mut r) = pair();
    q[4] = 0;
    r[4..10].copy_from_slice(&[1, 0, 0, 0, 0, 0]);
    r[38] = 2880;
    let page = Page::read(&q, &r).unwrap();
    assert!(page.job.is_none());
    let c = page.choice.unwrap();
    assert_eq!(c.reason, Reason::Budget);
    assert_eq!(c.provider, None);
    r[7] = 1;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
    r[7] = 0;
    r[6] = 7;
    q[4] = 7;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_no_demand_when_there_is_no_appointment_then_keep_the_quiet_day() {
    let (mut q, mut r) = pair();
    q[45..47].copy_from_slice(&[600, 0]);
    r[3..27].fill(0);
    r[36] = 0;
    r[38] = 600;
    let page = Page::read(&q, &r).unwrap();
    assert!(page.choice.is_none() && page.job.is_none() && page.failures.is_empty());
    r[18] = 2;
    assert_eq!(Page::read(&q, &r).err(), Some(BAD));
}

#[test]
fn given_both_repairers_when_the_machine_is_empty_then_keep_the_reason_for_no_payment() {
    let (mut q, mut r) = pair();
    q[3] = 0;
    r[4] = 2;
    r[5] = 0;
    r[7..10].fill(0);
    r[17] = 0;
    r[25] = 0;
    r[38] = 2880;
    let page = Page::read(&q, &r).unwrap();
    assert!(page.job.is_none());
    assert_eq!(page.choice.unwrap().reason, Reason::Unavailable);
}

pub(super) fn work() -> Work {
    let receipt = practice::Receipt {
        id: 108900,
        activity: practice::Activity::Repair,
        end: 109200,
        correct: true,
        before: 2577,
        after: 3119,
        precision: 4000,
    };
    let d = Delivery {
        day: DAY,
        index: 1,
        customer: 3,
        provider: 0,
        place: 42,
        start: 108900,
        end: 109200,
        wait: 0,
        price: 6,
        balances: [300, 6],
        wear_before: Need {
            points: 2000,
            remainder: 0,
        },
        precision: 4000,
        receipt,
    };
    Work {
        delivery: d,
        material: 5000,
        produced: 7000,
        observed: 7000,
        expected: 4800,
        durability: 2333,
        rework: None,
    }
}

pub(super) fn recorded_round() -> Round {
    let (q, _) = pair();
    let offers = [0, 1]
        .map(|provider| Offer {
            provider,
            decision: Decision::Closed,
            announced: false,
            clients: 0,
            seconds: 0,
            idle: 0,
            income: 0,
            price: 0,
        })
        .to_vec();
    let usage = q[12..]
        .as_chunks::<15>()
        .0
        .iter()
        .map(|r| Use {
            actor: r[0],
            cash: r[1],
            wear: Some(Need::default()),
            worked: 0,
            seconds: r[3],
            requested: r[4] == 1,
        })
        .collect();
    Round {
        day: 2 * DAY,
        policy: Policy::default(),
        usage,
        demand: 1,
        offers,
        deliveries: vec![],
    }
}

fn initial() -> Vec<u32> {
    let (q, _) = pair();
    let mut input = vec![1, 2 * DAY, 42, 100, 0, 0, 0, 1, 2, 3, 176000, 0];
    for r in q[12..].as_chunks::<15>().0 {
        input.extend([r[0], r[1], r[2], 0, 0, r[5], r[6], r[7], r[8], 4000, 0, 0]);
    }
    input
}

fn note() -> Opinion {
    Opinion {
        actor: 2,
        provider: 0,
        day: DAY,
        index: 1,
        witness: 3,
        version: 3,
        receipt: 3,
        weight: 6400,
        at: 115812,
        effect: 1000,
    }
}

pub(super) fn guild() -> Guild {
    let (initial, _, _, _) = Market::repair_samples();
    let mut guild = Guild::open(initial).unwrap();
    guild.opinions.entries.push(note());
    let mut day = recorded_round();
    day.day = DAY;
    day.deliveries.push(work().delivery);
    guild.history.push(day);
    let mut report = Inspection::new(DAY, Conditions::default());
    report.work = Some(work());
    guild.inspections.push(report);
    guild
}

#[test]
fn given_a_personal_opinion_when_a_new_day_is_submitted_then_keep_only_that_recipients_effect() {
    let mut guild = guild();
    assert_eq!(guild.opinion(2, 0).unwrap().effect, 1000);
    assert!(guild.opinion(2, 1).is_none());
    assert!(guild.opinion(3, 0).is_none());
    assert_eq!(guild.inspections().len(), 1);
    assert_eq!(guild.inspection().unwrap().day, DAY);
    let mut round = recorded_round();
    let mut inspection = Inspection::new(2 * DAY, Conditions::default());
    let mut session = receipt::Session {
        guild: &mut guild,
        round: &mut round,
        inspection: &mut inspection,
    };
    let mut expected = pair().0;
    expected[68] = 2333;
    assert_eq!(session.encode(&initial()).unwrap(), expected);
    assert_eq!(session.encode(&[]).err(), Some(BAD));
    assert!(
        session
            .resolve(&super::super::tests::unavailable(), &initial(), 17)
            .is_err()
    );
    assert!(inspection.work.is_none());
}

#[test]
fn given_a_correction_when_filing_the_previous_origin_then_the_latest_version_replaces_it() {
    let mut guild = guild();
    guild.opinions.entries.push(Opinion {
        effect: -332,
        ..note()
    });
    assert_eq!(guild.opinion(2, 0).unwrap().effect, -332);
    let mut round = recorded_round();
    let mut inspection = Inspection::new(2 * DAY, Conditions::default());
    let session = receipt::Session {
        guild: &mut guild,
        round: &mut round,
        inspection: &mut inspection,
    };
    assert_eq!(session.encode(&initial()).unwrap()[55], (-332_i32) as u32);
    let mut other = initial();
    other[12] = 8;
    assert_eq!(session.encode(&other).err(), Some(BAD));
}

#[test]
fn given_mixed_profiles_when_closing_then_reject_the_discontinuity_before_submitting() {
    let (_, pending, _, _) = Market::repair_samples();
    let mut previous = guild();
    let gpu = super::super::tests::unavailable();
    let counter = Counter {
        prior: previous.clone(),
        pending: pending.clone(),
    };
    assert_eq!(
        counter
            .close(&gpu, Response::Arrived, Policy::default(), 17)
            .err(),
        Some(Error::Reference)
    );
    previous.inspections.clear();
    let counter = Counter {
        prior: previous,
        pending,
    };
    assert_eq!(
        counter
            .close_quality(&gpu, Response::Arrived, Conditions::default(), 17)
            .err(),
        Some(Error::Reference)
    );
}

#[test]
fn given_a_missing_worker_when_opening_then_never_replace_the_source_market() {
    let (initial, pending, _, _) = Market::repair_samples();
    let guild = Guild::open(initial.clone()).unwrap();
    let counter = Counter {
        prior: guild.clone(),
        pending,
    };
    let gpu = super::super::tests::unavailable();
    assert!(
        counter
            .close_quality(&gpu, Response::Arrived, Conditions::default(), 17)
            .is_err()
    );
    assert_eq!(guild.market(), &initial);
    assert!(guild.inspection().is_none());
}
