//! Frozen request and receipt vectors. No device equations execute on the host.
use super::*;

fn request() -> Vec<u32> {
    let mut data = vec![1, DAY, 42, 30, 2, 2, 0, 1, 2, 3, DAY + 5300, 0];
    for i in 0..100 {
        data.extend([i, 0, u32::MAX, 0, 0, 40, 51, DAY, 2 * DAY, 4000, 2700000, 0]);
    }
    data[14] = 400;
    data[26] = 600;
    data[37..41].copy_from_slice(&[10, 5000000, 960, 960]);
    data[49..53].copy_from_slice(&[15, 9000000, 1920, 1920]);
    data
}

fn reply() -> Vec<u32> {
    let mut w = vec![
        1, DAY, 42, 0, 1, 2, 2, 2, 0, 7, 1, 3, 1, 300, 7, 300, 7, 1, 3, 1, 300, 7, 300, 3, 1,
        108900, 109200, 7, 3, 7, 0, 0, 4, 2, 109200, 109500, 7, 8, 7, 300, 0,
    ];
    for i in 0..100 {
        w.extend([i, 0, 0, 0]);
    }
    w[50..52].copy_from_slice(&[1920, 1]);
    w[54..56].copy_from_slice(&[3840, 1]);
    w
}

fn single() -> (Vec<u32>, Vec<u32>) {
    let mut original = request();
    original[5] = 1;
    let mut w = reply();
    w[9..23].copy_from_slice(&[10, 1, 3, 2, 600, 20, 0, 10, 0, 3, 0, 0, 0, 600]);
    w[27..30].copy_from_slice(&[10, 0, 10]);
    w[33..40].copy_from_slice(&[1, 109500, 109800, 10, 5, 20, 600]);
    (original, w)
}

fn lesson() -> (Vec<u32>, Vec<u32>) {
    let mut r = vec![0, 0, 42, 4, 2, 2, 0, 0, 0, 3, 5300, 0];
    let mut w = vec![0, 0, 42, 1, 2, 3, 0, 0, 22500];
    w.extend([0; 32]);
    for i in 0..100 {
        r.extend([i, 0, 700, 0, 0, 40, 51, 0, DAY, 4000, 2700000, 0]);
        w.extend([i, 0, 0, 0]);
    }
    (r, w)
}

fn reject(index: usize, value: u32) {
    let mut words = reply();
    words[index] = value;
    assert_eq!(Plan::read(&request(), &words).err(), Some(BAD));
}

fn invalid_input(index: usize, value: u32) {
    let mut words = request();
    words[index] = value;
    assert_eq!(Plan::read(&words, &reply()).err(), Some(BAD));
}

#[test]
fn given_two_deliveries_when_reading_then_bind_time_and_payments_to_each_worker() {
    let plan = Plan::read(&request(), &reply()).unwrap();
    assert_eq!(plan.round.day, DAY);
    assert_eq!(plan.round.demand, 2);
    assert_eq!(plan.round.usage[2].seconds, 1920);
    assert_eq!(plan.round.usage[3].seconds, 3840);
    assert!(plan.round.usage[2].requested && plan.round.usage[3].requested);
    assert_eq!(plan.usage, [0; 100]);
    assert_eq!(plan.jobs[0].customer, Worker { id: 2, cash: 3 });
    assert_eq!(plan.jobs[1].provider, Worker { id: 1, cash: 7 });
    assert_eq!((plan.jobs[1].wait, plan.jobs[1].price), (300, 7));
}

#[test]
fn given_two_clients_and_one_public_offer_when_reading_then_require_the_running_balance() {
    let (request, mut w) = single();
    let plan = Plan::read(&request, &w).unwrap();
    assert_eq!(plan.jobs[1].provider, Worker { id: 0, cash: 20 });
    assert_eq!(plan.round.offers[1].idle, 600);
    assert!(!plan.round.offers[1].announced);
    w[38] = 10;
    assert_eq!(Plan::read(&request, &w).err(), Some(BAD));
}

#[test]
fn given_an_incomplete_or_foreign_page_when_reading_then_publish_nothing() {
    assert_eq!(Plan::read(&request()[..1200], &reply()).err(), Some(BAD));
    assert_eq!(Plan::read(&request(), &reply()[..440]).err(), Some(BAD));
    reject(1, 0);
    reject(2, 43);
    reject(3, 1);
    reject(4, 3);
    reject(7, 3);
    reject(8, 22500);
    invalid_input(3, 1);
}

#[test]
fn given_a_forged_offer_when_reading_then_check_capacity_price_and_announcement() {
    reject(9, 15);
    reject(10, 2);
    reject(10, 0);
    reject(11, 6);
    reject(11, 0);
    reject(12, 3);
    reject(13, 20);
    reject(14, 8);
    reject(15, 350);
    invalid_input(6, 7);
    invalid_input(14, u32::MAX);
}

#[test]
fn given_a_trip_outside_the_calendar_when_reading_then_refuse_both_parties() {
    invalid_input(17, 901);
    invalid_input(18, 901);
    invalid_input(19, DAY + 21601);
    invalid_input(20, DAY + 24299);
    invalid_input(41, 901);
    invalid_input(42, 901);
    invalid_input(43, DAY + 21601);
    invalid_input(44, DAY + 24299);
}

#[test]
fn given_a_changed_delivery_when_reading_then_require_the_same_holder_and_cash() {
    reject(23, 0);
    reject(23, 101);
    reject(23, 2);
    reject(24, 5);
    reject(27, 6);
    reject(28, 4);
    reject(29, 8);
    reject(31, 1);
    reject(32, 3);
    invalid_input(37, 4);
    invalid_input(13, u32::MAX);
}

#[test]
fn given_an_overlapping_appointment_when_reading_then_reject_the_whole_day() {
    reject(25, 0);
    reject(26, 109201);
    reject(30, u32::MAX);
    invalid_input(10, 108901);
    let mut changed = reply();
    changed[34..36].copy_from_slice(&[109199, 109499]);
    changed[39] = 299;
    assert_eq!(Plan::read(&request(), &changed).err(), Some(BAD));
}

#[test]
fn given_a_reused_or_absent_tool_when_reading_then_protect_the_history_of_use() {
    reject(6, 1);
    reject(41, 10);
    reject(43, 2);
    reject(44, 50);
    reject(50, 0);
    reject(51, 0);
    reject(52, 1920);
    reject(59, 1);
    invalid_input(38, u32::MAX);
    invalid_input(38, 36000001);
}

#[test]
fn given_a_teaching_day_when_reading_then_bind_the_three_witnesses() {
    let (r, mut w) = lesson();
    let plan = Plan::read(&r, &w).unwrap();
    let class = plan.lesson.unwrap();
    assert_eq!(
        (class.teacher, class.students, class.at),
        (0, [1, 2], 22500)
    );
    w[3] = 2;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
    w[3] = 1;
    w[5] = 2;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
    w[5] = 3;
    w[23] = 3;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
}

#[test]
fn given_unavailable_students_when_reading_then_refuse_an_unfunded_or_busy_class() {
    let (mut r, w) = lesson();
    r[3] = 1;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
    r[3] = 2;
    r[27] = 960;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
    r[27] = 0;
    r[38] = u32::MAX;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
}

#[test]
fn given_a_foreign_journal_when_reading_labels_then_refuse_unknown_ids_and_totals() {
    let journal = [2, 7, 1, 7, 9, 7];
    assert_eq!(label(&journal, &[7, 2]).err(), Some(BAD));
    assert_eq!(label(&journal, &[8, 2, 1]).err(), Some(BAD));
    assert_eq!(label(&journal, &[7, 2, 2]).err(), Some(BAD));
    assert_eq!(label(&journal, &[7, 3, 1]).err(), Some(BAD));
    let view = label(&journal, &[7, 2, 1]).unwrap();
    assert!(view.active && view.provider == 7 && view.count == 2);
}

#[test]
fn given_a_second_same_provider_when_missing_the_reset_then_refuse_the_overlap() {
    let (r, mut w) = single();
    w[34..36].copy_from_slice(&[109200, 109500]);
    w[39] = 300;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
}

#[test]
fn given_the_first_appointment_when_an_unknown_wait_appears_then_refuse() {
    let mut w = reply();
    w[25..27].copy_from_slice(&[108901, 109201]);
    w[30] = 1;
    w[34..36].copy_from_slice(&[109202, 109502]);
    w[39] = 302;
    assert_eq!(Plan::read(&request(), &w).err(), Some(BAD));
}

#[test]
fn given_a_refusal_when_repair_price_exceeds_the_outside_option_then_refuse() {
    let (mut r, mut w) = single();
    r[5] = 2;
    w[18] = 2;
    w[22] = 0;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
}

#[test]
fn given_a_frozen_market_when_encoding_then_keep_work_hours_need_and_access_in_order() {
    let (fresh, _, closed, day) = Market::repair_samples();
    let mut guild = Guild::open(fresh).unwrap();
    guild.market = closed;
    let frame = guild.request(&day, Policy::default()).unwrap();
    assert_eq!(frame.len(), 1212);
    assert_eq!(frame[..10], [0, 0, 42, 5, 2, 2, 0, 0, 0, 1]);
    assert_eq!(frame[12..19], [0, 605, 1200000, 600, 0, 40, 51]);
    assert_eq!(frame[26], u32::MAX);
    assert!(guild.before_training().is_none());
    let before = guild.clone();
    let gpu = crate::repair::tests::unavailable();
    assert!(guild.post(&gpu, &day, Policy::default(), 17).is_err());
    assert_eq!(guild, before);
}

#[test]
fn given_a_substituted_market_when_encoding_then_reject_unknown_owners_and_tools() {
    let (fresh, _, closed, mut day) = Market::repair_samples();
    let mut guild = Guild::open(fresh).unwrap();
    assert!(guild.request(&day, Policy::default()).is_err());
    guild.market = closed;
    day.start += 1;
    assert!(guild.request(&day, Policy::default()).is_err());
    day.start -= 1;
    day.receipts[0].book.wear = None;
    assert!(guild.request(&day, Policy::default()).is_err());
    day.receipts[0].book.actor = 101;
    assert!(guild.request(&day, Policy::default()).is_err());
    day.receipts.pop();
    assert!(guild.request(&day, Policy::default()).is_err());
}

#[test]
fn given_no_available_workers_when_reading_then_retain_unserved_tool_use() {
    let mut r = request();
    let mut w = reply();
    r[6] = 20;
    w[7] = 0;
    w[9..23].copy_from_slice(&[7, 0, 2, 0, 0, 0, 0, 7, 0, 2, 0, 0, 0, 0]);
    w[23..41].fill(0);
    w[52] = 1920;
    w[56] = 3840;
    let plan = Plan::read(&r, &w).unwrap();
    assert!(plan.jobs.is_empty());
    assert_eq!(&plan.usage[2..4], &[1920, 3840]);
    w[23] = 3;
    assert_eq!(Plan::read(&r, &w).err(), Some(BAD));
}

#[test]
fn given_a_label_query_without_valid_delivery_history_when_submitting_then_refuse() {
    let gpu = crate::repair::tests::unavailable();
    let journal = [Plan::read(&request(), &reply()).unwrap().round];
    assert_eq!(
        labels(&gpu, [0, 1], &[], 1, 17).err(),
        Some(Error::Reference)
    );
    assert_eq!(
        labels(&gpu, [0, 1], &journal, 0, 17).err(),
        Some(Error::Reference)
    );
    assert!(matches!(
        labels(&gpu, [0, 1], &journal, 1, 17),
        Err(Error::Device(SocietyError::Transport(_)))
    ));
}
