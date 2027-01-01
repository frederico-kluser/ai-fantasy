//! A bakery hires a worker. The neighbor's copy arrives four days later.
use hermeneutic_core::{
    LocalGpu, Refusal,
    biography::{Book, Change, Error, Fact, Filter, Kind, Notice, Query, Role},
    clock::{Clock, Event},
    journal::Command,
    society::SocietyError,
};
use std::{
    io::{self, Write},
    process::{Command as Child, Stdio},
};

const DAY: u32 = 86400;

fn query(filter: Filter, day: u32) -> Query {
    Query {
        filter,
        from: 0,
        until: day * DAY + 1,
        as_of: day * DAY,
        limit: 8,
    }
}

fn change(day: u32, facts: Vec<Fact>, notices: Vec<Notice>) -> Change {
    let until = u64::from(day * DAY);
    let events = facts
        .iter()
        .map(|fact| Event {
            id: u64::from(fact.event),
            actor: fact.actor,
            phase: 1,
            resource: 0,
            priority: 1,
            start: until,
            due: until,
        })
        .collect();
    Change {
        command: Command { until, events },
        facts,
        notices,
    }
}

fn clock() -> Clock {
    let pending = Event {
        id: 99,
        actor: 7,
        phase: 3,
        resource: 42,
        priority: 1,
        start: u64::from(5 * DAY),
        due: u64::from(9 * DAY),
    };
    Clock {
        now: 0,
        seed: 91,
        cursor: 0,
        events: vec![pending],
    }
}

fn facts() -> [Fact; 3] {
    let street = Fact {
        event: 10,
        actor: 7,
        kind: Kind::Stay,
        place: 77,
        until: 3 * DAY,
        target: None,
        organization: None,
        amount: None,
        cause: None,
    };
    let inside = Fact {
        event: 11,
        place: 42,
        until: 4 * DAY,
        ..street
    };
    let hire = Fact {
        event: 12,
        kind: Kind::Hire,
        until: 4 * DAY + 1,
        target: Some(8),
        organization: Some(55),
        amount: Some(240),
        cause: Some(11),
        ..inside
    };
    [street, inside, hire]
}

fn start(gpu: &LocalGpu, width: u32) -> Book {
    let [street, inside, hire] = facts();
    let mut book = Book::start(gpu, clock(), 1, width).unwrap();
    let seen = Notice {
        event: 11,
        reader: 9,
        fields: Notice::ACTOR,
        fidelity: 10000,
        direct: true,
    };
    book.advance(gpu, change(2, vec![street], vec![]), width)
        .unwrap();
    book.advance(gpu, change(3, vec![inside], vec![seen]), width)
        .unwrap();
    let bad = Fact {
        cause: Some(99),
        ..hire
    };
    assert_eq!(
        book.advance(gpu, change(4, vec![bad], vec![]), width),
        Err(Error::Device(SocietyError::Refused(Refusal::Missing)))
    );
    assert_eq!(book.journal().latest().clock.now, u64::from(3 * DAY));
    book.advance(gpu, change(4, vec![hire], vec![]), width)
        .unwrap();
    book.advance(gpu, change(5, vec![], vec![]), width).unwrap();
    book
}

fn continue_book(gpu: &LocalGpu, book: &mut Book, width: u32) {
    let news = Notice {
        event: 12,
        reader: 9,
        fields: Notice::ACTOR,
        fidelity: 8000,
        direct: false,
    };
    let visit = Fact {
        event: 13,
        until: 8 * DAY + 1,
        cause: Some(12),
        ..facts()[1]
    };
    book.advance(gpu, change(8, vec![visit], vec![news]), width)
        .unwrap();
}

fn roles(gpu: &LocalGpu, book: &Book, width: u32) {
    let admin = book.diagnostics(gpu, width);
    for filter in [
        Filter::Role(Role::Actor, 7),
        Filter::Role(Role::Target, 8),
        Filter::Role(Role::Organization, 55),
        Filter::Pair(7, 8),
        Filter::Place(42),
        Filter::Cause(11),
    ] {
        let range = Query {
            from: 4 * DAY,
            ..query(filter, 5)
        };
        let page = admin.page(range, None).unwrap();
        assert_eq!(page.rows.len(), 1);
        let hire = &page.rows[0];
        assert_eq!((hire.kind, hire.amount), (Kind::Hire, Some(240)));
        assert_eq!(hire.origin.unwrap().event, 12);
    }
    assert!(
        admin
            .page(query(Filter::Pair(8, 7), 5), None)
            .unwrap()
            .rows
            .is_empty()
    );
    let boundary = Query {
        from: 3 * DAY,
        ..query(Filter::Person(7), 3)
    };
    let visits = admin.page(boundary, None).unwrap();
    assert_eq!(visits.rows.len(), 1);
    assert_eq!(visits.rows[0].place, 42);
    println!(
        "roles width={width} worker=7 employer=8 bakery=55 hire=12 once=true reverse=0 boundary=42 future_cause=rejected"
    );
}

fn access(gpu: &LocalGpu, book: &Book, width: u32) {
    let reader = book.reader(gpu, 9, width).unwrap();
    let before = reader.page(query(Filter::All, 7), None).unwrap();
    assert_eq!(before.rows.len(), 1);
    assert_eq!(before.rows[0].kind, Kind::Stay);
    let after = reader.page(query(Filter::All, 8), None).unwrap();
    assert_eq!(after.rows.len(), 2);
    let hire = &after.rows[1];
    assert_eq!(
        (hire.kind, hire.actor, hire.origin),
        (Kind::Hire, Some(7), None)
    );
    assert_eq!(
        (hire.amount, hire.target, hire.organization),
        (None, None, None)
    );
    let part = Query {
        limit: 1,
        ..query(Filter::All, 8)
    };
    let first = reader.page(part, None).unwrap();
    let second = reader.page(part, first.next.as_ref()).unwrap();
    assert_eq!(first.rows, after.rows[..1]);
    assert_eq!(second.rows, after.rows[1..]);
    assert!(second.next.is_none());
    let masked = reader.page(query(Filter::Person(8), 8), None).unwrap();
    assert!(masked.rows.is_empty() && masked.next.is_none());
    let stranger = book.reader(gpu, 0, width).unwrap();
    assert!(
        stranger
            .page(query(Filter::All, 8), None)
            .unwrap()
            .rows
            .is_empty()
    );
    println!("news width={width} reader=9 day7=1 day8=2 salary=hidden employer=hidden stranger=0");
}

fn pages(gpu: &LocalGpu, left: &Book, right: &Book, width: u32) {
    let order = Query {
        limit: 1,
        ..query(Filter::All, 5)
    };
    let a = left.diagnostics(gpu, width);
    let b = right.diagnostics(gpu, width);
    let first = a.page(order, None).unwrap();
    let second = a.page(order, first.next.as_ref()).unwrap();
    let one = b.page(order, None).unwrap();
    let last = a.page(order, second.next.as_ref()).unwrap();
    let two = b.page(order, one.next.as_ref()).unwrap();
    let three = b.page(order, two.next.as_ref()).unwrap();
    assert_eq!(
        (&first.rows, &second.rows, &last.rows),
        (&one.rows, &two.rows, &three.rows)
    );
    assert_eq!(last.rows[0].origin.unwrap().event, 12);
    assert!(last.next.is_none() && three.next.is_none());
    // With both sets of cursors available, revisit pages in opposite orders.
    assert_eq!(a.page(order, second.next.as_ref()).unwrap().rows, last.rows);
    assert_eq!(a.page(order, None).unwrap().rows, first.rows);
    assert_eq!(b.page(order, None).unwrap().rows, one.rows);
    assert_eq!(b.page(order, two.next.as_ref()).unwrap().rows, three.rows);
    assert!(matches!(
        b.page(order, first.next.as_ref()),
        Err(Error::Scope)
    ));
    assert!(a.page(query(Filter::All, 5), first.next.as_ref()).is_err());
    let witness = left.reader(gpu, 9, width).unwrap();
    assert!(witness.page(order, first.next.as_ref()).is_err());
    assert!(matches!(
        witness.page(query(Filter::All, 8), None),
        Err(Error::Device(SocietyError::Refused(Refusal::Time)))
    ));
    let past = witness.page(order, None).unwrap();
    assert_eq!(past.rows.len(), 1);
    assert!(past.next.is_none());
}

fn transfer(worker: &std::ffi::OsStr, width: u32, bytes: &[u8]) -> Vec<u8> {
    let mut child = Child::new(std::env::current_exe().unwrap())
        .arg(worker)
        .arg(width.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    result.stdout
}

fn continuations(gpu: &LocalGpu, width: u32, left: &Book, right: &Book, complete: &Book) {
    let local = query(Filter::Cause(12), 8);
    let origin = |book: &Book| {
        book.diagnostics(gpu, width).page(local, None).unwrap().rows[0]
            .origin
            .unwrap()
            .branch
    };
    assert_eq!((origin(left), origin(right), origin(complete)), (2, 3, 1));
    let query = query(Filter::All, 8);
    let read = |book: &Book| {
        book.reader(gpu, 9, width)
            .unwrap()
            .page(query, None)
            .unwrap()
            .rows
    };
    assert_eq!(read(left), read(right));
    assert_eq!(read(left), read(complete));
}

fn branches(gpu: &LocalGpu, worker: &std::ffi::OsStr, width: u32, complete: &Book) {
    let original = complete.save().unwrap();
    let mut left = complete.fork(gpu, 2, 5, width).unwrap();
    let mut right = complete.fork(gpu, 3, 5, width).unwrap();
    assert_eq!(left.journal().latest().clock.events[0].id, 99);
    pages(gpu, &left, &right, width);
    let mut cut = left.save().unwrap();
    let child = transfer(worker, width, &cut);
    cut[8] ^= 1;
    assert!(matches!(
        Book::reopen(gpu, &cut[..], width),
        Err(Error::Format)
    ));
    continue_book(gpu, &mut left, width);
    continue_book(gpu, &mut right, width);
    assert_eq!(left.journal(), complete.journal());
    assert_eq!(left.journal(), right.journal());
    assert_eq!(left.save().unwrap(), child);
    continuations(gpu, width, &left, &right, complete);
    assert_eq!(complete.save().unwrap(), original);
    println!(
        "branches width={width} day=5 pages=3 pending=99 scope=verified future=hidden replay=equal child=true"
    );
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let worker = args.next().expect("hc-guard");
    let gpu = LocalGpu::open(&worker, "kernels/probe/reviewed").unwrap();
    if let Some(width) = args.next() {
        let width = width.to_str().unwrap().parse().unwrap();
        let mut book = Book::reopen(&gpu, io::stdin().lock(), width).unwrap();
        let receipt = book
            .diagnostics(&gpu, width)
            .page(query(Filter::Cause(11), 5), None)
            .unwrap();
        assert_eq!(receipt.rows[0].origin.unwrap().event, 12);
        continue_book(&gpu, &mut book, width);
        io::stdout().write_all(&book.save().unwrap()).unwrap();
        return;
    }
    for width in [64, 128, 256] {
        let mut book = start(&gpu, width);
        roles(&gpu, &book, width);
        continue_book(&gpu, &mut book, width);
        access(&gpu, &book, width);
        branches(&gpu, &worker, width, &book);
    }
}
