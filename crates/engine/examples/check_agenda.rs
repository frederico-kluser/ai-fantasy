//! FUT-01. Supervised physical comparisons with the original GPU clock.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    agenda::{AgendaCut, Bid},
    clock::{Clock, Event},
    society::{Program, SocietyError},
};

fn sample(n: u32) -> Clock {
    let events = (1..=n)
        .rev()
        .map(|id| Event {
            id: (1_u64 << 32) + u64::from(id),
            actor: id % 4,
            phase: id % 2,
            resource: id % 3,
            priority: id % 5,
            start: u64::from(id % 3),
            due: 2 + u64::from(id % 4),
        })
        .collect();
    Clock {
        now: 0,
        seed: 0x5_0000_0007,
        cursor: u64::from(u32::MAX) - 1,
        events,
    }
}

fn reference(gpu: &LocalGpu, clock: &Clock, until: u64, width: u32) -> AgendaCut {
    let old = gpu.advance_clock(clock, until, width).unwrap();
    let new = gpu.advance_pages(clock, until, &[], width).unwrap();
    assert_eq!(
        new.tick,
        old,
        "first divergent cut, n={}, until={until}",
        clock.events.len()
    );
    new
}

fn original(gpu: &LocalGpu, width: u32) {
    for n in 0..=16 {
        let origin = sample(n);
        let direct = reference(gpu, &origin, 5, width);
        let early = reference(gpu, &origin, 3, width);
        let late = reference(gpu, &early.tick.clock, 5, width);
        let mut receipts = early.receipts;
        receipts.extend(late.receipts);
        assert_eq!(receipts, direct.receipts);
        let mut full = early.tick.resolved;
        full.extend(late.tick.resolved);
        assert_eq!(full, direct.tick.resolved);
        assert_eq!(late.tick.clock, direct.tick.clock);
        assert_eq!(late.tick.next, direct.tick.next);
    }
}

fn square() -> Clock {
    let mut clock = sample(64);
    for (i, e) in clock.events.iter_mut().enumerate() {
        e.id = i as u64 + 1;
        e.due = 4;
        e.phase = 1;
        e.resource = 7;
        e.actor = 3;
        e.priority = u32::from(i == 15 || i == 16);
    }
    clock.events[0].resource = 0;
    clock.events[1].resource = 0;
    clock
}

fn winners(cut: &AgendaCut) -> Vec<u64> {
    cut.tick
        .resolved
        .iter()
        .filter(|r| r.granted)
        .map(|r| r.event.id)
        .collect()
}

fn pages(gpu: &LocalGpu, width: u32) {
    let mut clock = square();
    let cut = gpu.advance_pages(&clock, 4, &[], width).unwrap();
    assert_eq!(winners(&cut), [1, 2, 16]);
    assert_eq!(cut.tick.clock.cursor, clock.cursor + 64);
    assert_eq!(cut.tick.resolved.len(), 64);
    clock.events.rotate_left(16);
    assert_eq!(gpu.advance_pages(&clock, 4, &[], width).unwrap(), cut);
    clock.events.reverse();
    assert_eq!(gpu.advance_pages(&clock, 4, &[], width).unwrap(), cut);
}

fn purchase(gpu: &LocalGpu, width: u32) {
    let clock = square();
    let first = Bid {
        id: 16,
        expected: 9,
        current: 9,
        price: 7,
        funds: 10,
        stock: 1,
    };
    let second = Bid { id: 17, ..first };
    let early = gpu
        .advance_pages(&clock, 3, &[first, second], width)
        .unwrap();
    assert!(early.receipts.is_empty());
    let stale = Bid {
        current: 10,
        ..first
    };
    let pending = early.tick.clock;
    let cut = gpu
        .advance_pages(&pending, 4, &[stale, second], width)
        .unwrap();
    assert_eq!(winners(&cut), [1, 2, 17]);
    assert_eq!(cut.receipts[2].retry_at, Some(5));
    assert_eq!(cut.receipts[3].fee, 7);
    assert_eq!(cut.receipts.iter().map(|r| r.fee).sum::<u32>(), 7);
    let same = gpu.advance_pages(&cut.tick.clock, 4, &[], width).unwrap();
    assert!(same.receipts.is_empty());
    let mut retry = same.tick.clock;
    let time = cut.receipts[2].retry_at.unwrap();
    retry.events.push(Event {
        id: 65,
        start: time,
        due: time,
        ..clock.events[15]
    });
    let empty = Bid {
        id: 65,
        stock: 0,
        ..first
    };
    let later = gpu.advance_pages(&retry, time, &[empty], width).unwrap();
    assert_eq!(later.receipts[0].fee, 0);
    assert_eq!(later.receipts[0].retry_at, Some(6));
    assert_eq!(later.tick.clock.cursor, clock.cursor + 65);
}

fn refusals(gpu: &LocalGpu, width: u32) {
    let mut clock = sample(2);
    let run = |c: &Clock| gpu.advance_pages(c, 5, &[], width);
    let denied = |reason| Err(SocietyError::Refused(reason));
    assert_eq!(run(&sample(65)), Err(Error::Shape.into()));
    clock.cursor = u64::MAX;
    assert_eq!(run(&clock), denied(Refusal::Range));
    clock.events[0] = clock.events[1];
    assert_eq!(run(&clock), denied(Refusal::Duplicate));
    clock.now = 6;
    assert_eq!(run(&clock), denied(Refusal::Time));
    let mut before = square();
    for event in &mut before.events {
        event.due = u64::MAX;
    }
    let snapshot = before.clone();
    assert_eq!(
        gpu.advance_pages(&before, u64::MAX, &[], width),
        denied(Refusal::Time)
    );
    assert_eq!(before, snapshot);
}

fn batch(gpu: &LocalGpu, width: u32) {
    for n in [1, 31, 32, 33, 1025] {
        let rows = vec![vec![0; 10]; n];
        let out = gpu.society(Program::Agenda, &rows, width).unwrap();
        assert_eq!(out.len(), n);
        assert!(out.iter().all(|r| r.as_deref()
            == Ok(&[
                0, 0, 0, 0, 0x6627e8d5, 0xe169c58d, 0xbc57ac4c, 0x9b00dbd8, 0
            ])));
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).unwrap();
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        original(&gpu, width);
        pages(&gpu, width);
        purchase(&gpu, width);
        refusals(&gpu, width);
        batch(&gpu, width);
        println!(
            "FUT-01 width={width} comparisons=51 pages=4 winner=16 replacement=17 fee=7 retry=5 max_rows=1025"
        );
    }
}
