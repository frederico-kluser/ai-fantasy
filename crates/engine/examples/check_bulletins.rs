//! VIV-05. No caller selects a speaker, listener or commercial counterpart.
use hermeneutic_core::{
    LocalGpu, Refusal,
    bulletins::*,
    households::{Day, Market, Response, Terms},
    society::Program,
};

#[path = "check_households/map.rs"]
mod map;

fn trading_day(gpu: &LocalGpu, width: u32) -> (Market, Day) {
    let terms = Terms {
        hours: 3,
        cycles: 16,
        calls: [200, 60, 60],
        minimum_skill: 0,
        learned: false,
    };
    map::open(gpu, width)
        .reserve(gpu, terms, width)
        .unwrap()
        .close(gpu, Response::Arrived, width)
        .unwrap()
}

fn people(day: &Day) -> impl Iterator<Item = u32> + '_ {
    day.receipts.iter().map(|r| r.book.actor)
}

fn count(day: &Day, c: &Circuit, stage: u32, channel: Channel) -> usize {
    people(day)
        .filter(|&id| c.channel(id, stage) == Some(channel))
        .count()
}

fn opening(day: &Day, c: &Circuit) {
    let origin = c.origin().unwrap();
    let item = day.receipts[origin.index as usize - 1];
    assert!(item.delivered && !origin.repair);
    assert_eq!(item.book.actor, origin.witness);
    let debt = item.book.debt.unwrap();
    assert_eq!((origin.price, item.payment, debt.amount), (5, 1, 4));
    assert_eq!(debt.creditor, origin.subject);
    let witness = c.read(origin.witness).unwrap().memory.unwrap();
    assert_eq!(witness.version, Version::Direct);
    assert_eq!(witness.at, origin.at);
    let visit = c.journey(origin.witness).unwrap();
    assert!(visit.depart > origin.at && visit.back <= day.start + 17220);
    assert_eq!(visit.seat, 1);
    assert!(c.journey(origin.subject).is_none());
    assert!(c.read(origin.subject).unwrap().memory.is_none());
    assert_eq!(
        people(day)
            .filter(|&id| c.read(id).unwrap().memory.is_some())
            .count(),
        1
    );
}

fn controls(gpu: &LocalGpu, day: &Day, c: &Circuit, width: u32) {
    let base = Window::default();
    let cases = [
        (
            Window {
                open: false,
                ..base
            },
            Silence::Closed,
        ),
        (Window { seconds: 1, ..base }, Silence::Short),
        (
            Window {
                minimum_interest: 8001,
                ..base
            },
            Silence::Unmotivated,
        ),
    ];
    for (window, reason) in cases {
        let stopped = c.step(gpu, window, width).unwrap();
        let turn = stopped.turn(1).unwrap();
        assert_eq!(turn.silence, Some(reason));
        assert!(turn.speaker.is_none());
        assert!(people(day).all(|id| c.read(id) == stopped.read(id)));
    }
    let nearby = c.step(gpu, Window { reach: 1, ..base }, width).unwrap();
    assert_eq!(count(day, &nearby, 1, Channel::Received), 1);
    assert_eq!(count(day, &nearby, 1, Channel::Fragment), 1);
}

fn conversation(gpu: &LocalGpu, c: &Circuit, width: u32, queries: Option<&Day>) -> Circuit {
    let mut next = c.clone();
    for _ in 1..=3 {
        if let Some(day) = queries {
            for id in people(day) {
                assert!(next.read(id).is_some());
            }
        }
        next = next.step(gpu, Window::default(), width).unwrap();
    }
    next
}

fn trace(day: &Day, c: &Circuit) {
    let o = c.origin().unwrap();
    assert_eq!(c.turn(1).unwrap().speaker, Some(o.witness));
    let relay = c.turn(2).unwrap();
    assert_ne!(relay.speaker, Some(o.witness));
    assert_eq!(relay.previous, Some(2));
    assert_eq!(c.channel(o.witness, 2), Some(Channel::Echo));
    assert!(c.read_at(o.witness, 0) == c.read(o.witness));
    assert_eq!(c.turn(3).unwrap().speaker, Some(o.witness));
    assert_eq!(count(day, c, 1, Channel::Received), 6);
    assert_eq!(count(day, c, 1, Channel::Fragment), 6);
    assert_eq!(count(day, c, 2, Channel::Echo), 2);
    assert_eq!(count(day, c, 3, Channel::Received), 2);
    assert_eq!(count(day, c, 1, Channel::Absent), 1);
    assert!(people(day).any(|id| c.channel(id, 1) == Some(Channel::Outside)));
    assert!(people(day).all(|id| c.read_at(id, 1) == c.read_at(id, 2)));
    assert!(people(day).all(|id| consistent(c, id, o)));
}

fn consistent(c: &Circuit, id: u32, o: Origin) -> bool {
    let before = c.read_at(id, 0).unwrap();
    let after = c.read_at(id, 1).unwrap();
    let last = c.read(id).unwrap();
    if c.channel(id, 1) != Some(Channel::Received) {
        return before == after && after == last;
    }
    let heard = after.memory.unwrap();
    assert_eq!(heard.source, o.witness);
    assert_eq!(heard.subject, o.subject);
    assert_eq!((heard.detail, heard.context), (1, None));
    assert_eq!(heard.version, Version::Heard);
    assert_eq!(after.proposal.effect, -1600);
    if c.channel(id, 3) != Some(Channel::Received) {
        return last == after;
    }
    let amendment = last.memory.unwrap();
    assert_eq!(amendment.version, Version::Amended);
    assert_eq!(amendment.source, heard.source);
    assert_eq!(amendment.context, Some(5));
    assert_eq!(last.proposal.effect, 0);
    amendment.replaces == Some(heard.local) && amendment.at > heard.at
}

fn proposal(day: &Day, c: &Circuit) {
    // Inspect a change after the device has made every choice.
    let changed = people(day)
        .find(|&id| {
            let initial = c.read_at(id, 0).unwrap();
            let told = c.read_at(id, 1).unwrap();
            let last = c.read(id).unwrap();
            (
                initial.proposal.limit,
                told.proposal.limit,
                last.proposal.limit,
            ) == (5, 1, 5)
        })
        .unwrap();
    assert_eq!(c.channel(changed, 3), Some(Channel::Received));
    let retained = people(day).filter_map(|id| c.read(id).unwrap().memory);
    assert_eq!(retained.filter(|m| m.version == Version::Heard).count(), 4);
}

fn reject(gpu: &LocalGpu, width: u32) {
    let mut page = vec![0; 1440];
    page[3] = 42;
    page[4] = 5;
    let duplicate = page.clone();
    for i in 0..100 {
        page[40 + 14 * i] = i as u32;
    }
    page[0] = 1;
    page[5] = 3;
    let finished = page.clone();
    page[5] = 1;
    page[14] = 15600;
    page[45] = 2;
    let rows = gpu
        .society(
            Program::Bulletins,
            &[duplicate, finished, page, vec![1]],
            width,
        )
        .unwrap();
    assert_eq!(
        rows,
        vec![
            Err(Refusal::Duplicate),
            Err(Refusal::Capacity),
            Err(Refusal::Conflict),
            Err(Refusal::Invalid)
        ]
    );
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let (market, day) = trading_day(gpu, width);
        let initial = Circuit::market(gpu, &market, &day, width).unwrap();
        opening(&day, &initial);
        controls(gpu, &day, &initial, width);
        let alone = conversation(gpu, &initial, width, None);
        trace(&day, &alone);
        proposal(&day, &alone);
        let queried = conversation(gpu, &initial, width, Some(&day));
        assert_eq!(alone, queried);
        reject(gpu, width);
        println!("report width={width} people=100 heard=6 fragments=6 nearby=1 silent=3");
        println!("correction width={width} origins=1 corrected=2 retained=4 offer=5,1,5");
        println!("queries width={width} replay=equal reads=300");
    }
}
