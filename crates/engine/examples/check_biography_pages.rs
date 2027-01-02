//! VIV-02. Two durable diagnostic sections on the same confirmed hiring history.
//! Run under the supervised Metal worker. No resident receives these results.
use hermeneutic_core::{
    LocalGpu,
    biography::{Book, Change, DiagnosticPages, Fact, Filter, Kind, Notice, Query, Role},
    clock::{Clock, Event},
    journal::Command,
};
use std::ops::RangeInclusive;

fn hiring(event: Event) -> Fact {
    let id = event.id as u32;
    Fact {
        event: id,
        kind: Kind::Hire,
        place: if matches!(id, 64 | 65) { 42 } else { 8 },
        until: event.due as u32 + 1,
        actor: event.actor,
        target: Some(7),
        organization: Some(55),
        amount: Some(240),
        cause: matches!(id, 64 | 66).then_some(id - 1),
    }
}

fn hires(group: RangeInclusive<u32>, section: &RangeInclusive<u32>) -> Change {
    let until = u64::from(*group.end());
    let events: Vec<_> = group
        .map(|id| Event {
            id: id.into(),
            actor: 10 + id,
            phase: 1,
            resource: 0,
            priority: 1,
            start: until,
            due: until,
        })
        .collect();
    let facts: Vec<_> = events
        .iter()
        .copied()
        .filter(|e| section.contains(&(e.id as u32)))
        .map(hiring)
        .collect();
    let notices = facts
        .iter()
        .map(|f| Notice {
            event: f.event,
            reader: 7,
            fields: Notice::ACTOR | Notice::TARGET,
            direct: true,
            fidelity: 10000,
        })
        .collect();
    Change {
        command: Command { until, events },
        facts,
        notices,
    }
}

fn section(gpu: &LocalGpu, block: u32, ids: RangeInclusive<u32>) -> Book {
    let clock = Clock {
        now: 0,
        seed: 91,
        cursor: 0,
        events: vec![],
    };
    let mut book = Book::start(gpu, clock, 1, block).unwrap();
    for group in [1..=16, 17..=32, 33..=48, 49..=63, 64..=64, 65..=65, 66..=66] {
        book.advance(gpu, hires(group, &ids), block).unwrap();
    }
    let saved = book.save().unwrap();
    let reopened = Book::reopen(gpu, &saved[..], block).unwrap();
    assert_eq!(saved, reopened.save().unwrap());
    reopened
}

fn check(gpu: &LocalGpu, block: u32) {
    let books = [section(gpu, block, 1..=64), section(gpu, block, 65..=66)];
    let query = Query {
        filter: Filter::Role(Role::Target, 7),
        from: 0,
        until: 67,
        as_of: 66,
        limit: 63,
    };
    let read = |q| DiagnosticPages::read(gpu, &books, q, block).unwrap();
    let events = |q| {
        read(q)
            .pages()
            .flatten()
            .map(|row| row.origin.unwrap().event)
            .collect::<Vec<_>>()
    };
    let all = (1..=66).collect::<Vec<_>>();
    assert_eq!(
        read(query).pages().map(<[_]>::len).collect::<Vec<_>>(),
        [63, 3]
    );
    assert_eq!(events(query), all);
    assert_eq!(events(Query { limit: 64, ..query }), all);
    assert_eq!(
        events(Query {
            from: 64,
            until: 66,
            ..query
        }),
        [64, 65]
    );
    let filter = |filter| events(Query { filter, ..query });
    assert_eq!(filter(Filter::Place(42)), [64, 65]);
    assert_eq!(filter(Filter::Cause(63)), [64]);
    assert_eq!(filter(Filter::Cause(65)), [66]);
    println!("biography width={block} sections=2 facts=66 target=7 pages=63,3");
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        check(&gpu, width);
    }
}
