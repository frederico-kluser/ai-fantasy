//! Independent control and intervention on the release market. No installation
//! commands or physical choices originate in this comparison.
use hermeneutic_core::{
    LocalGpu,
    game::PendingWalk,
    households::{Custody, Day, Decision, Issue, Market, Receipt, Response, Ticket},
    package::Session,
    repair::month::Month,
};

pub(super) struct Cases {
    pub(super) wait: Vec<u8>,
    pub(super) walk: String,
    pub(super) arrival: Pathway,
    pub(super) blocked: Pathway,
}

pub(super) struct Pathway {
    pub(super) walk: String,
    pub(super) report: String,
    pub(super) event: String,
    pub(super) paid: Vec<u8>,
    pub(super) end: Vec<u8>,
}

fn receipt(day: &Day, actor: u32) -> &Receipt {
    day.receipts.iter().find(|r| r.book.actor == actor).unwrap()
}

fn first(day: &Day, request: PendingWalk, blocked: bool) -> Ticket {
    let r = receipt(day, request.actor());
    let ticket = r.quote.ticket.unwrap();
    assert_eq!(r.quote.decision, Decision::Reserved);
    assert_eq!(ticket.buyer, request.actor());
    assert_eq!(ticket.day, 0);
    assert_eq!(ticket.place, request.destination());
    assert_eq!(u64::from(ticket.outward), request.expected_duration());
    assert!(ticket.price > 0 && ticket.reserved == ticket.price);
    assert_eq!(r.payment, ticket.price);
    assert_eq!(r.delivered, !blocked);
    assert!(r.book.debt.is_none());
    let expected = if blocked {
        Response::Blocked(ticket)
    } else {
        Response::Arrived
    };
    assert!(day.response == expected);
    let held = Custody {
        day: ticket.day,
        seller: ticket.seller,
        price: ticket.price,
    };
    assert!(r.book.custody == blocked.then_some(held));
    let seller = receipt(day, ticket.seller);
    let paid: u32 = day
        .receipts
        .iter()
        .filter(|s| s.quote.merchant == Some(ticket.seller))
        .map(|s| s.payment)
        .sum();
    assert_eq!(seller.cash + seller.payment, seller.quote.cash + paid);
    ticket
}

fn pickup(month: &Month, t: Ticket) {
    let held = receipt(&month.days()[0], t.buyer).book.custody;
    let r = receipt(&month.days()[1], t.buyer);
    assert!(held.is_some() && r.quote.opening.custody == held);
    assert_eq!(r.quote.decision, Decision::Retry);
    let retry = r.quote.ticket.unwrap();
    assert_eq!(retry.day, 86400);
    assert_eq!(
        (retry.buyer, retry.seller, retry.place),
        (t.buyer, t.seller, t.place)
    );
    assert_eq!((retry.outward, retry.returning), (t.outward, t.returning));
    assert_eq!((retry.reserved, retry.price, r.payment), (0, 0, 0));
    assert!(r.delivered && r.book.custody.is_none() && r.book.debt.is_none());
    let later = receipt(&month.days()[2], t.buyer);
    assert!(later.quote.opening.custody.is_none());
    assert_ne!(later.quote.decision, Decision::Retry);
}

fn reconcile(month: &Month) {
    assert_eq!(month.days().len(), 3);
    assert_eq!(month.accounts().len(), 3);
    let mut total = None;
    for (day, account) in month.days().iter().zip(month.accounts()) {
        day.audit().unwrap();
        assert_eq!(account.start, day.start);
        assert_eq!(account.debt, account.rights);
        let coins = account.cash + u64::from(account.closed.cash);
        assert_eq!(*total.get_or_insert(coins), coins);
        assert_eq!(
            account.payments,
            day.receipts
                .iter()
                .map(|r| u64::from(r.payment))
                .sum::<u64>()
        );
    }
    assert!(
        month.days()[1..]
            .iter()
            .all(|day| day.response == Response::Arrived)
    );
}

fn movement(day: &Day, request: PendingWalk, path: &Pathway, blocked: bool) {
    let actor = request.actor();
    let from = receipt(day, actor).quote.resident.place;
    let (edge, duration) = match from {
        0 => (1, 180),
        1 => (3, 40),
        2 => (5, 240),
        _ => panic!("unknown home site"),
    };
    let key = request.key();
    let identity = format!("{} {} {}", key.branch, key.revision, key.id);
    let departure = request.departure();
    assert_eq!(request.expected_duration(), duration);
    assert_eq!(request.destination(), 42);
    assert_eq!(request.expected_arrival(), 14400);
    assert_eq!(
        path.walk,
        format!("WALK {identity} {actor} {from} 42 {departure} 14400 {edge}")
    );
    let (result, place) = if blocked {
        ("blocked", from)
    } else {
        ("arrived", 42)
    };
    assert_eq!(
        path.event,
        format!("EVENT {identity} 2 {result} {actor} {place} 14400")
    );
}

fn check_path(month: &Month, request: PendingWalk, path: &Pathway, blocked: bool) {
    reconcile(month);
    let day = &month.days()[0];
    let ticket = first(day, request, blocked);
    movement(day, request, path, blocked);
    if blocked {
        pickup(month, ticket);
    }
}

fn opening(gpu: &mut LocalGpu, width: u32, image: &[u8], internal: &Market) -> (Session, String) {
    let mut game = Session::open(gpu, width, image).unwrap();
    assert!(game.private().month().guild().market() == internal);
    assert_eq!(
        game.apply(gpu, "LOCATE 0 42").unwrap(),
        (
            "STATUS branch=1 day=0 now=0 player=0 active=42 pending=0".into(),
            true
        )
    );
    let (walk, changed) = game.apply(gpu, "WAIT").unwrap();
    assert!(changed && game.private().pending().is_some());
    assert!(game.private().month().guild().market() == internal);
    (game, walk)
}

fn advance(gpu: &mut LocalGpu, game: &mut Session, blocked: bool) -> Pathway {
    if blocked {
        game.fork(2).unwrap();
    }
    let (walk, changed) = game.apply(gpu, "WAIT").unwrap();
    assert!(!changed);
    let request = game.private().pending().unwrap();
    let key = request.key();
    let (branch, revision, result) = if blocked {
        (2, 3, "blocked")
    } else {
        (1, 2, "arrived")
    };
    assert_eq!((key.branch, key.revision, key.id), (branch, revision, 1));
    let report = format!("REPORT {branch} {revision} 1 {result} 14400");
    let (event, changed) = game.apply(gpu, &report).unwrap();
    assert!(changed && game.private().pending().is_none());
    let paid = game.save().unwrap();
    assert_eq!(game.apply(gpu, &report).unwrap(), (event.clone(), false));
    assert!(game.save().unwrap() == paid);
    assert_eq!(
        game.apply(gpu, "DAY").unwrap(),
        ("DAY 2 172800".into(), true)
    );
    assert_eq!(
        game.apply(gpu, "DAY").unwrap(),
        ("DAY 3 259200".into(), true)
    );
    let end = game.save().unwrap();
    let path = Pathway {
        walk,
        report,
        event,
        paid,
        end,
    };
    check_path(game.private().month(), request, &path, blocked);
    path
}

fn compare(arrival: &Month, blocked: &Month) {
    let delta = arrival.first(blocked.days()).unwrap();
    assert_eq!(
        (delta.index, delta.start, delta.issue),
        (0, Some(0), Issue::Interval)
    );
    let a = &arrival.days()[0];
    let b = &blocked.days()[0];
    assert!(a.work == b.work && a.before == b.before && a.after == b.after);
    assert_eq!((a.lots, a.reserved), (b.lots, b.reserved));
    for (left, right) in a.receipts.iter().zip(&b.receipts) {
        assert!(left.quote == right.quote);
        assert_eq!((left.cash, left.payment), (right.cash, right.payment));
    }
    let x = arrival.accounts()[0];
    let y = blocked.accounts()[0];
    assert_eq!(x.payments, y.payments);
    assert_eq!((x.held, y.held), (0, 1));
    assert_eq!(x.delivered, y.delivered + 1);
}

pub(super) fn controls(gpu: &mut LocalGpu, width: u32, image: &[u8], internal: &Market) -> Cases {
    let (mut control, walk) = opening(gpu, width, image, internal);
    let wait = control.save().unwrap();
    let arrival = advance(gpu, &mut control, false);
    assert_eq!(arrival.walk, walk);
    let (mut intervention, repeated) = opening(gpu, width, image, internal);
    assert!(intervention.save().unwrap() == wait);
    assert_eq!(repeated, walk);
    let blocked = advance(gpu, &mut intervention, true);
    compare(control.private().month(), intervention.private().month());
    Cases {
        wait,
        walk,
        arrival,
        blocked,
    }
}
