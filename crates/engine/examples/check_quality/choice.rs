//! Contrasts from one pending market. Inspect only choices made on the device.
use super::*;

fn positions(c: &Choice) -> (&Bid, &Bid) {
    let veteran = c.bids.iter().find(|b| b.completed == 1).unwrap();
    let beginner = c.bids.iter().find(|b| b.completed == 0).unwrap();
    assert_ne!(veteran.provider, beginner.provider);
    assert!(veteran.price > beginner.price);
    (veteran, beginner)
}

fn limits(first: &Cut, capped: &Cut, delayed: &Cut, empty: &Cut) {
    assert!(first.day == capped.day && first.day == delayed.day && first.day == empty.day);
    let selected = first.choice();
    let (veteran, beginner) = positions(selected);
    assert_eq!(selected.reason, Reason::Trust);
    assert_eq!(selected.provider, Some(veteran.provider));
    assert!(veteran.trust > 0 && veteran.score < beginner.score);
    let limit = capped.choice();
    assert_eq!((limit.actor, limit.budget), (selected.actor, 6));
    assert_eq!(limit.reason, Reason::Budget);
    assert_eq!(limit.provider, Some(beginner.provider));
    assert!(limit.bids == selected.bids);
    let late = delayed.choice();
    let (busy, other) = positions(late);
    assert_eq!(late.actor, selected.actor);
    assert_eq!(late.reason, Reason::Wait);
    assert_eq!(late.provider, Some(beginner.provider));
    assert_eq!(busy.wait, 600);
    assert_eq!((busy.price, busy.trust), (veteran.price, veteran.trust));
    assert!(other == beginner);
    let denied = empty.choice();
    assert_eq!(denied.reason, Reason::Budget);
    assert_eq!(denied.actor, selected.actor);
    assert!(denied.provider.is_none() && empty.report().work.is_none());
    assert!(empty.guild.market().schedule().station() == empty.day.after);
}

fn contrast(informed: &Cut, quiet: &Cut) {
    assert!(informed.day == quiet.day);
    let before = quiet.choice();
    let after = informed.choice();
    let (known, other) = positions(after);
    let (unknown, cheap) = positions(before);
    assert_eq!((before.actor, before.budget), (after.actor, after.budget));
    assert_eq!(before.reason, Reason::Price);
    assert_eq!(unknown.trust, 0);
    assert!(cheap == other && known.trust > unknown.trust);
    assert_eq!(
        (known.provider, known.price, known.wait),
        (unknown.provider, unknown.price, unknown.wait)
    );
    assert_eq!(before.provider, Some(cheap.provider));
    assert_ne!(before.provider, after.provider);
}

fn record(data: &mut Indicators, branch: &str, cut: &Cut) {
    let choice = cut.choice();
    let (a, b) = positions(choice);
    let selected = match choice.provider {
        None => 0,
        Some(id) if id == a.provider => 1,
        Some(id) if id == b.provider => 2,
        _ => unreachable!(),
    };
    data.add(
        "choice",
        branch,
        &[
            choice.budget.into(),
            a.price.into(),
            a.wait.into(),
            a.trust.into(),
            a.expected.into(),
            a.score.into(),
            b.price.into(),
            b.wait.into(),
            b.trust.into(),
            b.expected.into(),
            b.score.into(),
            selected,
        ],
    );
}

impl Trial<'_> {
    pub(super) fn choice(&self, informed: &Guild, silent: &Guild, data: &mut Indicators) -> Cut {
        let orders = self.reserve(informed);
        let base = Conditions::default();
        let first = self.settle(orders.clone(), base);
        let capped = self.settle(orders.clone(), Conditions { budget: 6, ..base });
        let delayed = self.settle(orders.clone(), Conditions { wait: 600, ..base });
        let empty = self.settle(orders, Conditions { budget: 0, ..base });
        limits(&first, &capped, &delayed, &empty);
        self.unserved(&empty);
        let control = self.day(silent);
        contrast(&first, &control);
        record(data, "informed", &first);
        record(data, "capped", &capped);
        record(data, "delayed", &delayed);
        record(data, "empty", &empty);
        record(data, "silent", &control);
        first
    }
}
