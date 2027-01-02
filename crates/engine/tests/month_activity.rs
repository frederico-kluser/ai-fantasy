//! Invariants before execution. One complete food census and one settled
//! offer per served request. Repeated tools or actors cannot inflate distinct
//! counts. A valid report links the same source, incomplete version and
//! correction. The silent copy must change only the assessment and its outcome.
//! The original 30-day controls and the 41 physical commands stay in the proof.
use hermeneutic_core::{
    LocalGpu,
    bulletins::{Memory, Version},
    households::{Decision, Market},
    repair::{
        month::Month,
        quality::{Bid, Choice, Reason},
    },
};
#[path = "../examples/check_society/autonomy.rs"]
pub mod autonomy;
use autonomy::{activity::Food, choice::isolated, news::linked};

#[test]
fn given_the_month_when_requested_then_reuse_the_existing_midnights() {
    let _: fn(&LocalGpu, u32, &Market, &Month, &Month) -> String = autonomy::prove;
}

#[test]
fn given_all_seven_decisions_when_counting_then_keep_debt_access_and_price_apart() {
    let mut food = Food::default();
    food.observe(Decision::Empty);
    food.observe(Decision::Overdue);
    food.observe(Decision::Supplied);
    food.observe(Decision::Unavailable);
    food.observe(Decision::Retry);
    food.observe(Decision::Reserved);
    food.observe(Decision::Reserved);
    food.observe(Decision::Refused);
    assert_eq!(food.reasons(), [1, 1, 1, 1, 1, 1, 2]);
    assert_eq!(food.census(), 8);
    assert_eq!(food.offers(), 3);
}

fn news() -> (Memory, Memory, Memory) {
    let observed = Memory {
        local: 10,
        version: Version::Direct,
        at: 500,
        speaker: None,
        source: 0,
        subject: 2,
        detail: 7700,
        context: Some(4200),
        weight: 10000,
        replaces: None,
    };
    let heard = Memory {
        local: 21,
        version: Version::Heard,
        at: 900,
        speaker: Some(0),
        context: None,
        weight: 6000,
        ..observed
    };
    let revised = Memory {
        local: 48,
        version: Version::Amended,
        at: 910,
        speaker: Some(0),
        weight: 7500,
        replaces: Some(21),
        ..observed
    };
    (observed, heard, revised)
}

#[test]
fn given_a_direct_source_when_following_the_hearsay_then_require_the_replaced_receipt() {
    let (a, b, c) = news();
    assert!(linked(a, b, c));
    assert!(!linked(
        a,
        b,
        Memory {
            replaces: Some(a.local),
            ..c
        }
    ));
    assert!(!linked(a, b, Memory { source: 7, ..c }));
    assert!(!linked(
        a,
        b,
        Memory {
            speaker: Some(8),
            ..c
        }
    ));
    assert!(!linked(a, b, Memory { subject: 3, ..c }));
    assert!(!linked(a, b, Memory { at: b.at, ..c }));
}

#[test]
fn given_a_private_expectation_when_leaked_to_a_listener_then_reject_the_history() {
    let (a, b, c) = news();
    assert!(!linked(
        a,
        Memory {
            context: a.context,
            ..b
        },
        c
    ));
    assert!(!linked(
        a,
        Memory {
            version: Version::Direct,
            ..b
        },
        c
    ));
    assert!(!linked(
        a,
        Memory {
            detail: a.detail + 1,
            ..b
        },
        c
    ));
    assert!(!linked(a, Memory { source: 9, ..b }, c));
    assert!(!linked(a, b, Memory { context: None, ..c }));
}

fn alternatives() -> (Choice, Choice) {
    let other = Bid {
        provider: 8,
        completed: 0,
        price: 8,
        wait: 0,
        trust: 0,
        expected: 4800,
        score: 800,
        available: true,
    };
    let quiet = Bid {
        provider: 2,
        completed: 1,
        price: 9,
        score: 900,
        ..other
    };
    let heard = Bid {
        trust: 500,
        expected: 5300,
        score: 400,
        ..quiet
    };
    let a = Choice {
        actor: 3,
        budget: 19,
        bids: [other, heard],
        provider: Some(2),
        reason: Reason::Trust,
    };
    let b = Choice {
        bids: [other, quiet],
        provider: Some(8),
        reason: Reason::Price,
        ..a
    };
    (a, b)
}

#[test]
fn given_the_same_terms_when_trust_changes_then_require_different_hires() {
    let (a, b) = alternatives();
    assert!(isolated(a, b, 2, 500));
    assert!(!isolated(a, b, 2, 501));
    assert!(!isolated(a, b, 8, 500));
    assert!(!isolated(
        a,
        Choice {
            provider: a.provider,
            ..b
        },
        2,
        500
    ));
    assert!(!isolated(
        a,
        Choice {
            provider: None,
            ..b
        },
        2,
        500
    ));
    assert!(!isolated(a, Choice { actor: 1, ..b }, 2, 500));
    assert!(!isolated(a, Choice { budget: 9, ..b }, 2, 500));
    assert!(!isolated(
        a,
        Choice {
            reason: Reason::Wait,
            ..b
        },
        2,
        500
    ));
}

#[test]
fn given_a_price_change_or_another_source_when_comparing_then_refuse_the_contrast() {
    let (a, mut b) = alternatives();
    b.bids[1].price += 1;
    assert!(!isolated(a, b, 2, 500));
    b.bids[1].price -= 1;
    b.bids[1].trust = 1;
    assert!(!isolated(a, b, 2, 500));
    b.bids[1].trust = 0;
    b.bids[0].score -= 1;
    assert!(!isolated(a, b, 2, 500));
}

#[test]
fn given_a_swapped_provider_order_when_comparing_then_refuse_the_extra_change() {
    let (yes, mut no) = alternatives();
    no.bids.swap(0, 1);
    assert!(!isolated(yes, no, 2, 500));
}

#[test]
fn given_a_missing_or_changed_application_when_comparing_then_require_equal_access() {
    let (yes, mut no) = alternatives();
    no.bids[1].available = false;
    assert!(!isolated(yes, no, 2, 500));
    no.bids[1].available = true;
    no.bids[1].wait += 1;
    assert!(!isolated(yes, no, 2, 500));
    no.bids[1].wait -= 1;
    no.bids[1].completed += 1;
    assert!(!isolated(yes, no, 2, 500));
}
