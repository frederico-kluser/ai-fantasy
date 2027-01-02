//! Reconciliation of the closed books. No purchase or next plan is inferred.
use super::*;

pub(super) fn receipt(day: &Day, buyer: u32) -> &Receipt {
    day.receipts.iter().find(|r| r.book.actor == buyer).unwrap()
}

fn ordered(m: &Month, index: usize, day: &Day) {
    let account = m.accounts()[index];
    let end = m.closed(index).unwrap().schedule();
    let clock = end.clock();
    assert_eq!(day.start as usize, index * DAY as usize);
    assert_eq!(account.start, day.start);
    assert_eq!(clock.now, u64::from(day.start + DAY));
    assert!(clock.events.is_empty());
    assert_eq!(clock.cursor, 3 * (index as u64 + 1));
    assert_eq!(clock.seed, 98713);
    assert_eq!(end.station(), account.closed);
    assert_eq!(m.food(index).unwrap().schedule().station(), day.after);
    assert_eq!(day.work.len(), 3);
    assert_eq!(day.receipts.len(), 100);
    assert_eq!(m.guild().inspections()[index].day, day.start);
    assert_eq!(m.guild().history()[index].day, day.start);
    if index != CUT {
        assert!(day.response == Response::Arrived);
    }
    if index != 0 {
        assert_eq!(day.before, m.accounts()[index - 1].closed);
        assert!(
            day.receipts.iter().map(|r| r.quote.opening).eq(m
                .closed(index - 1)
                .unwrap()
                .books()
                .iter()
                .copied())
        );
    }
}

fn balanced(m: &Month) {
    assert_eq!(m.days().len(), 30);
    assert_eq!(m.accounts().len(), 30);
    assert_eq!(m.guild().conversations().len(), 30);
    let mut total = None;
    for (index, day) in m.days().iter().enumerate() {
        day.audit().unwrap();
        ordered(m, index, day);
        let account = m.accounts()[index];
        let coins = account.cash + u64::from(account.closed.cash);
        assert_eq!(*total.get_or_insert(coins), coins);
        assert_eq!(account.debt, account.rights);
        assert_eq!(
            account.payments,
            day.receipts
                .iter()
                .map(|r| u64::from(r.payment))
                .sum::<u64>()
        );
        assert_eq!(
            account.inputs + u64::from(account.closed.inputs),
            u64::from(day.before.inputs)
        );
        assert_eq!(
            account.wages + u64::from(account.closed.cash),
            u64::from(day.before.cash)
        );
    }
    assert!(m.closed(29).unwrap() == m.guild().market());
}

fn paid(day: &Day, trip: PendingWalk) -> Ticket {
    let r = receipt(day, trip.actor());
    let t = r.quote.ticket.unwrap();
    assert_eq!(r.quote.decision, Decision::Reserved);
    assert_eq!(t.day, CUT as u32 * DAY);
    assert_eq!(t.buyer, trip.actor());
    assert_eq!(t.place, trip.destination());
    assert_eq!(u64::from(t.outward), trip.expected_duration());
    assert_eq!(t.reserved, t.price);
    assert!(t.price > 0 && t.price <= r.quote.cash);
    assert_eq!(r.payment, t.price);
    assert!(r.book.debt.is_none() && r.quote.opening.custody.is_none());
    let sales: u64 = day
        .receipts
        .iter()
        .filter(|x| x.quote.merchant == Some(t.seller))
        .map(|x| u64::from(x.payment))
        .sum();
    let seller = receipt(day, t.seller);
    assert_eq!(
        u64::from(seller.cash) + u64::from(seller.payment),
        u64::from(seller.quote.cash) + sales
    );
    t
}

fn intervention(a: &Month, b: &Month, t: Ticket) {
    let claim = Custody {
        day: t.day,
        seller: t.seller,
        price: t.price,
    };
    let full = receipt(&a.days()[CUT], t.buyer);
    let empty = receipt(&b.days()[CUT], t.buyer);
    assert!(full.delivered && full.book.custody.is_none());
    assert!(!empty.delivered && empty.book.custody == Some(claim));
    assert_eq!(
        full.meals.count_ones() + full.book.food,
        empty.meals.count_ones() + empty.book.food + 1
    );
    let normal = receipt(&a.days()[CUT + 1], t.buyer);
    let retry = receipt(&b.days()[CUT + 1], t.buyer);
    assert_ne!(normal.quote.decision, Decision::Retry);
    assert_eq!(retry.quote.decision, Decision::Retry);
    assert!(checks::reclaimed(
        claim,
        retry.quote.opening.custody,
        retry.payment,
        retry.delivered,
        retry.book.custody
    ));
    assert!(retry.book.debt.is_none());
    let next = retry.quote.ticket.unwrap();
    assert_eq!(next.day, t.day + DAY);
    assert_eq!(
        (next.seller, next.buyer, next.place),
        (t.seller, t.buyer, t.place)
    );
    assert_eq!((next.outward, next.returning), (t.outward, t.returning));
    assert_eq!((next.reserved, next.price), (0, 0));
    let after = receipt(&b.days()[CUT + 2], t.buyer);
    assert!(after.quote.opening.custody.is_none());
    assert_ne!(after.quote.decision, Decision::Retry);
}

pub(super) fn compare(a: &Month, b: &Month, trip: PendingWalk) -> Ticket {
    balanced(a);
    balanced(b);
    let change = a.first(b.days()).unwrap();
    assert_eq!(
        (change.index, change.start, change.issue),
        (CUT, Some(CUT as u32 * DAY), Issue::Interval)
    );
    assert!(a.accounts()[..CUT] == b.accounts()[..CUT]);
    assert!(a.closed(CUT - 1) == b.closed(CUT - 1));
    assert!(a.guild().conversations()[..CUT] == b.guild().conversations()[..CUT]);
    let x = &a.days()[CUT];
    let y = &b.days()[CUT];
    let t = paid(x, trip);
    assert!(paid(y, trip) == t);
    assert!(x.response == Response::Arrived && y.response == Response::Blocked(t));
    assert!(x.before == y.before && x.work == y.work && x.after == y.after);
    assert_eq!(
        (x.posted, x.reserved, x.lots),
        (y.posted, y.reserved, y.lots)
    );
    for (r, s) in x.receipts.iter().zip(&y.receipts) {
        assert!(r.quote == s.quote);
        assert_eq!((r.cash, r.payment), (s.cash, s.payment));
    }
    let (control, blocked) = (a.accounts()[CUT], b.accounts()[CUT]);
    assert_eq!(control.payments, blocked.payments);
    assert_eq!((control.held, blocked.held), (0, 1));
    assert_eq!(control.delivered, blocked.delivered + 1);
    intervention(a, b, t);
    t
}
