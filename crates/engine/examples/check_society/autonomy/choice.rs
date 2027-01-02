//! Contrast actual offers and payments, without choosing a winner on the host.
use super::*;
use hermeneutic_core::repair::quality::{Bid, Choice, Inspection, Reason, Work};

fn pair(choice: Choice, provider: u32) -> Option<(Bid, Bid)> {
    let [left, right] = choice.bids;
    match (left.provider == provider, right.provider == provider) {
        (true, false) => Some((left, right)),
        (false, true) => Some((right, left)),
        _ => None,
    }
}

fn changed(known: Bid, quiet: Bid, effect: i32) -> bool {
    let same = Bid {
        trust: known.trust,
        expected: known.expected,
        score: known.score,
        ..quiet
    };
    same == known
        && known.trust == effect
        && quiet.trust == 0
        && known.expected > quiet.expected
        && known.score < quiet.score
}

fn eligible(c: Choice) -> bool {
    c.bids
        .iter()
        .all(|b| b.available && b.price > 0 && b.price <= c.budget)
}

fn aligned(a: Choice, b: Choice) -> bool {
    (a.actor, a.budget) == (b.actor, b.budget)
        && a.bids.map(|offer| offer.provider) == b.bids.map(|offer| offer.provider)
        && eligible(a)
        && eligible(b)
}

pub(crate) fn isolated(yes: Choice, no: Choice, provider: u32, effect: i32) -> bool {
    let (Some((a, b)), Some((quiet, other))) = (pair(yes, provider), pair(no, provider)) else {
        return false;
    };
    if !aligned(yes, no) || effect <= 0 || b != other || b.trust != 0 {
        return false;
    }
    let outcome = (yes.reason, no.reason, yes.provider, no.provider);
    outcome
        == (
            Reason::Trust,
            Reason::Price,
            Some(provider),
            Some(b.provider),
        )
        && changed(a, quiet, effect)
        && a.price > b.price
        && a.score < b.score
        && quiet.score > b.score
}

fn paid(i: &Inspection) -> (Choice, Work) {
    let c = i.choice.expect("no subsequent choice");
    let w = i.work.expect("the customer did not hire");
    let d = w.delivery;
    assert_eq!((d.customer, Some(d.provider)), (c.actor, c.provider));
    let bid = c.bids.iter().find(|b| b.provider == d.provider).unwrap();
    assert_eq!(
        (d.price, d.wait, w.expected),
        (bid.price, bid.wait, bid.expected)
    );
    assert!(d.price > 0 && d.end > d.start);
    (c, w)
}

fn offer(out: &mut String, label: &str, b: Bid, w: Work) {
    let selected = b.provider == w.delivery.provider;
    write!(
        out,
        "{label} provider={} price={} wait={} expected={} trust={} score={}",
        b.provider, b.price, b.wait, b.expected, b.trust, b.score
    )
    .unwrap();
    writeln!(
        out,
        " hired={} completed={}",
        u8::from(selected),
        b.completed
    )
    .unwrap();
}

fn result(out: &mut String, label: &str, w: Work) {
    let d = w.delivery;
    writeln!(out,"{label} provider={} paid={} precision={} produced={} observed={} expected={} durability={} start={} end={}",
        d.provider,d.price,d.precision,w.produced,w.observed,w.expected,w.durability,d.start,d.end).unwrap();
}

pub(super) fn compare(end: &Month, no: &Month, provider: u32, effect: i32, out: &mut String) {
    let day = no.days().len() - 1;
    assert_eq!(day, 2);
    assert!(no.days() == &end.days()[..=day]);
    assert!(no.food(day) == end.food(day));
    let a = &end.guild().inspections()[day];
    let b = &no.guild().inspections()[day];
    assert!(a.conditions == b.conditions && a.failures == b.failures);
    assert!(end.guild().history()[day].usage == no.guild().history()[day].usage);
    let (yes, chosen) = paid(a);
    let (quiet, alternative) = paid(b);
    assert!(isolated(yes, quiet, provider, effect));
    assert_eq!(
        no.accounts()[day].service_income,
        alternative.delivery.price
    );
    assert_eq!(end.accounts()[day].service_income, chosen.delivery.price);
    let (known, other) = pair(yes, provider).unwrap();
    let (unheard, rival) = pair(quiet, provider).unwrap();
    writeln!(
        out,
        "choice day={} client={} budget={} trust={} price={}",
        day + 1,
        yes.actor,
        yes.budget,
        u8::from(yes.reason == Reason::Trust),
        u8::from(quiet.reason == Reason::Price)
    )
    .unwrap();
    offer(out, "informed_subject", known, chosen);
    offer(out, "informed_rival", other, chosen);
    offer(out, "silent_subject", unheard, alternative);
    offer(out, "silent_rival", rival, alternative);
    result(out, "informed", chosen);
    result(out, "silent", alternative);
}
