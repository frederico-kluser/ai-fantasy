//! Fixed frames exercise transport and archive validation without executing rules.
use super::*;
use crate::journal::checksum;

const RECIPE: Recipe = Recipe {
    population: 10,
    seed: 91,
    fair: false,
};

fn market(policy: Policy) -> Market {
    Market {
        choice: dispatch::choice(RECIPE, policy, &[0, 1, 3, 4, 5, 6]).unwrap(),
        wage: 0,
        balances: [5, 10, 5],
        debt: 5,
        refused: true,
        quote: 5,
        judgment: -3200,
        tone: 1,
        listeners: 2,
    }
}

fn census(through: u32, receipt: Option<Market>) -> Census {
    Census {
        recipe: RECIPE,
        through,
        market: receipt,
        rows: vec![vec![Day([0; WORDS]); through as usize]; 10],
    }
}

fn changed(bytes: &[u8], index: usize, value: u32) -> Vec<u8> {
    let mut body = bytes[..bytes.len() - 8].to_vec();
    let at = 4 + index * 4;
    body[at..at + 4].copy_from_slice(&value.to_le_bytes());
    body.extend(checksum(&body).to_le_bytes());
    body
}

#[test]
fn given_a_closed_prefix_when_saved_then_keep_future_receipts_out() {
    let c = census(4, None);
    let bytes = c.save();
    assert_eq!(bytes.len(), 4096);
    assert_eq!(archive::parse(&bytes), Ok((RECIPE, 4, None)));
    assert_eq!(archive::parse(&changed(&bytes, 4, 1)), Err(BAD));
    assert_eq!(c.day(1, 0), None);
    assert_eq!(c.day(0, 5), None);
    assert_eq!(c.day(10, 1), None);
    assert_eq!(&c.request(9, 15)[..7], &[1, 91, 10, 0, 9, 4, 15]);
    assert_eq!(c.request(9, 15).len(), 45);
    assert_eq!(census(0, None).request(7, 4).len(), 20);
}

#[test]
fn given_a_private_receipt_when_read_then_preserve_the_branch_and_signed_assessment() {
    let m = market(Policy::Scheduled);
    let c = census(15, Some(m));
    let b = c.save();
    assert_eq!(b.len(), 15096);
    assert_eq!(c.market(), Some(m));
    assert_eq!(m.choice.draw(), [3, 4, 5, 6]);
    assert!(m.choice.report());
    assert!(!m.choice.kept());
    assert_eq!(archive::parse(&b), Ok((RECIPE, 15, Some(m))));
    assert_eq!(&c.request(9, 30)[7..20], &m.words());
    let retained = market(Policy::Retain);
    let other = census(15, Some(retained));
    assert_eq!(
        archive::parse(&other.save()),
        Ok((RECIPE, 15, Some(retained)))
    );
    let auto = market(Policy::Autonomous);
    assert_eq!(
        archive::parse(&census(30, Some(auto)).save()),
        Ok((RECIPE, 30, Some(auto)))
    );
    assert!(c.bind(m).is_err());
    let root = census(4, None);
    assert_eq!(root.bind(m).unwrap().market, m);
    let mut foreign = m;
    foreign.choice.recipe.seed = 1;
    assert!(root.bind(foreign).is_err());
}

#[test]
fn given_resealed_foreign_fields_when_parsed_then_reject_before_replay() {
    let mut b = census(15, Some(market(Policy::Retain))).save();
    assert_eq!(archive::parse(&changed(&b, 0, 301)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 2, 2)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 3, 14)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 3, 30)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 4, 3)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 5, 2)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 6, 2)), Err(BAD));
    assert_eq!(archive::parse(&changed(&b, 11, 2)), Err(BAD));
    b[100] ^= 1;
    assert_eq!(archive::parse(&b), Err(BAD));
    assert_eq!(archive::parse(&b[1..]), Err(BAD));
    assert_eq!(archive::parse(&b[..20]), Err(BAD));
    assert_eq!(archive::parse(&b[..7]), Err(BAD));
    assert_eq!(dispatch::choice(RECIPE, Policy::Retain, &[1, 1]), Err(BAD));
}

fn frame(actor: u32) -> [u32; WORDS] {
    [
        15,
        actor,
        7,
        12,
        8000,
        17,
        4,
        15,
        12,
        1,
        90,
        1200,
        5,
        5,
        0,
        1,
        1,
        (-3200i32) as u32,
        1,
        5,
        1,
        2,
        1382722,
        0,
        77,
    ]
}

fn responses() -> Vec<crate::society::Row> {
    (0..10).map(|id| Ok(frame(id).to_vec())).collect()
}

#[test]
fn given_reversed_lanes_when_published_then_preserve_every_private_column() {
    let before = census(14, Some(market(Policy::Retain)));
    let forward = before.publish(responses(), 15, Order::Forward).unwrap();
    let mut batch = responses();
    batch.reverse();
    let reversed = before.publish(batch, 15, Order::Reverse).unwrap();
    assert_eq!(forward.save(), reversed.save());
    assert_eq!(before.day(7, 15), None);
    let d = forward.day(7, 15).unwrap();
    assert_eq!(d.key(), (7, 15));
    assert_eq!(d.queue(), (7, 12));
    assert_eq!(
        d.hunger(),
        Need {
            points: 8000,
            remainder: 17
        }
    );
    assert_eq!(d.pantry(), [4, 15, 12]);
    assert_eq!(d.meal(), (1, 90));
    assert_eq!(d.anger(), 1200);
    assert_eq!(d.accounts(), [5, 5, 0]);
    assert!(d.employed());
    assert_eq!(d.memory(), (true, -3200));
    assert_eq!(d.negotiation(), (true, 5, 1, 2));
    assert_eq!(d.cursor(), (1382722, 0, 77));
}

fn rejected(c: &Census, index: usize, word: u32) {
    let mut batch = responses();
    batch[9].as_mut().unwrap()[index] = word;
    assert_eq!(c.publish(batch, 15, Order::Forward), Err(BAD));
}

#[test]
fn given_one_invalid_lane_when_decoded_then_never_publish_a_partial_cut() {
    let c = census(14, Some(market(Policy::Retain)));
    let before = c.save();
    rejected(&c, 0, 14);
    rejected(&c, 1, 8);
    rejected(&c, 4, 10001);
    rejected(&c, 5, 3600);
    rejected(&c, 9, 3);
    rejected(&c, 11, 10001);
    rejected(&c, 15, 2);
    rejected(&c, 16, 2);
    rejected(&c, 18, 2);
    rejected(&c, 23, 8);
    rejected(&c, 22, 1382723);
    assert_eq!(c.publish(vec![], 15, Order::Forward), Err(BAD));
    assert_eq!(c.publish(responses(), 16, Order::Forward), Err(BAD));
    let mut batch = responses();
    batch[9] = Err(Refusal::Time);
    assert_eq!(
        c.publish(batch, 15, Order::Forward),
        Err(SocietyError::Refused(Refusal::Time))
    );
    assert_eq!(c.save(), before);
}

#[test]
fn given_invalid_geometry_or_bounds_when_opened_then_stop_before_submission() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open("/missing-test-worker", root).unwrap();
    let prefix = census(4, None);
    let m = market(Policy::Scheduled);
    let opened = prefix.bind(m).unwrap();
    let current = census(15, Some(m));
    assert!(
        Census::found(
            &gpu,
            Recipe {
                population: 9,
                ..RECIPE
            },
            64
        )
        .is_err()
    );
    assert!(Census::reopen(&gpu, &current.save(), 1).is_err());
    assert!(prefix.propose(&gpu, Policy::Autonomous, 1).is_err());
    assert!(current.propose(&gpu, Policy::Autonomous, 1).is_err());
    assert!(prefix.advance(&gpu, 30, Order::Forward, 1).is_err());
    assert!(opened.advance(&gpu, 14, Order::Reverse, 1).is_err());
    assert!(opened.advance(&gpu, 30, Order::Reverse, 1).is_err());
    assert!(current.advance(&gpu, 30, Order::Forward, 1).is_err());
    assert!(current.advance(&gpu, 15, Order::Forward, 1).is_err());
    assert!(current.advance(&gpu, 31, Order::Forward, 1).is_err());
}

const SALE: [u32; 9] = [7, 9, 3, 2, 18, 6000, 17, 1, 1296411];

#[test]
fn given_a_settled_order_when_packing_then_previous_rows_and_market_stay_intact() {
    let mut prior = census(15, Some(market(Policy::Retain)));
    prior.rows[7][14].0[4] = 7200;
    let raw = prior.request(7, 30);
    let input = prior.after_rows(SALE, Order::Forward).unwrap();
    assert_eq!(input.len(), 10);
    assert_eq!(input[7][0], 2);
    assert_eq!(input[7][1..45], raw[1..]);
    assert_eq!(input[7][45..], SALE);
    assert_eq!(prior.request(7, 30), raw);
    let reverse = prior.after_rows(SALE, Order::Reverse).unwrap();
    assert_eq!(input[7], reverse[2]);
}

#[test]
fn given_a_later_census_when_reapplying_a_meal_then_refuse_before_dispatch() {
    let prior = census(16, Some(market(Policy::Retain)));
    assert!(prior.after_rows(SALE, Order::Forward).is_err());
    assert!(census(15, None).after_rows(SALE, Order::Forward).is_err());
}

#[test]
fn given_a_device_retry_when_decoded_then_preserve_the_two_assigned_operations() {
    let words = [15042, 15043, 1, 1296410, 1296411];
    let retry = settlement::Retry::decode(&words, Some(1296410))
        .unwrap()
        .unwrap();
    assert_eq!(retry.collect, 15042);
    assert_eq!(retry.eat, 15043);
    assert_eq!(retry.place, 1);
    assert_eq!(retry.meal.start, 1296410);
    assert_eq!(retry.meal.due, 1296411);
    assert_eq!(settlement::Retry::decode(&[0; 5], None), Ok(None));
}

#[test]
fn given_a_changed_grant_when_decoded_then_no_partial_resolution_is_admitted() {
    assert!(settlement::Retry::decode(&[0; 4], None).is_err());
    assert!(settlement::Retry::decode(&[0; 5], Some(1296410)).is_err());
    assert!(settlement::Retry::decode(&[15042, 15043, 1, 1296410, 1296411], None).is_err());
    assert!(
        settlement::Retry::decode(&[15042, 15043, 1, 1296410, 1296411], Some(1296412)).is_err()
    );
    assert!(
        settlement::Retry::decode(&[15042, 15042, 1, 1296410, 1296411], Some(1296410)).is_err()
    );
}

#[path = "tests/settlement.rs"]
mod receipts;

// The two opening rows used by the EXE-01 receipt framing tests.
impl Census {
    pub(crate) fn recorded_visit() -> Self {
        let mut retained = market(Policy::Retain);
        retained.choice.kept = true;
        let mut visit = census(15, Some(retained));
        visit.rows[7][14].0[12] = 5;
        visit.rows[9][14].0[12] = 15;
        visit
    }
}

impl Census {
    pub(crate) fn visit_without_retention() -> Self {
        let mut visit = Self::recorded_visit();
        visit.market.as_mut().unwrap().choice.kept = false;
        visit
    }

    pub(crate) fn visit_day_sixteen() -> Self {
        let mut next = Self::recorded_visit();
        next.through = 16;
        for rows in &mut next.rows {
            rows.push(Day([0; WORDS]));
        }
        next
    }

    pub(crate) fn visit_with_less_cash() -> Self {
        let mut visit = Self::recorded_visit();
        visit.rows[7][14].0[12] -= 1;
        visit
    }
}
