//! FUT-05. Authorized inspection leaves a resident's next decision untouched.
use hermeneutic_core::{
    LocalGpu, Refusal,
    biography::{Book, Change, Fact, Filter, Kind, Notice, Query},
    clock::{Clock, Event},
    journal::Command,
    recall::{CueV1, Impression, Memory, MemoryError, Retell, Topic},
    scene::Act,
    society::SocietyError,
};

const DAY: u32 = 86400;
const NOW: u32 = 10 * DAY;

fn event(id: u32, at: u32, actor: u32) -> Event {
    Event {
        id: id.into(),
        actor,
        phase: 1,
        resource: 0,
        priority: 1,
        start: at.into(),
        due: at.into(),
    }
}

fn visit(e: Event, place: u32, fidelity: u32, fields: u32) -> Change {
    let fact = Fact {
        event: e.id as u32,
        kind: Kind::Stay,
        place,
        actor: e.actor,
        until: e.due as u32 + 1,
        target: None,
        organization: None,
        amount: Some(90),
        cause: None,
    };
    let notice = Notice {
        event: fact.event,
        reader: 7,
        fields,
        direct: true,
        fidelity,
    };
    Change {
        command: Command {
            until: e.due,
            events: vec![e],
        },
        facts: vec![fact],
        notices: vec![notice],
    }
}

fn meal() -> Impression {
    Impression {
        event: 35,
        topic: Topic::Meal,
        commitment: None,
        impact: 1000,
    }
}

fn build(gpu: &LocalGpu, width: u32) -> (Book, Memory) {
    let clock = Clock {
        now: 0,
        seed: 91,
        cursor: 0,
        events: vec![event(88, 15 * DAY, 7)],
    };
    let mut book = Book::start(gpu, clock, 1, width).unwrap();
    let mut memory = Memory::new(&book, 7);
    let debt = visit(event(31, DAY, 8), 42, 5010, Notice::ACTOR | Notice::AMOUNT);
    book.advance(gpu, debt, width).unwrap();
    let credit = Impression {
        event: 31,
        topic: Topic::Debt,
        commitment: Some(3),
        impact: -9000,
    };
    let received = memory.receive(gpu, &book, credit, width).unwrap();
    assert_eq!(
        (received.recipient, received.source, received.importance),
        (7, Some(8), 9000)
    );
    assert_eq!(
        (received.id, received.at, received.fidelity),
        (1, DAY.into(), 5010)
    );
    book.advance(gpu, visit(event(35, NOW, 4), 77, 3000, 0), width)
        .unwrap();
    let food = memory.receive(gpu, &book, meal(), width).unwrap();
    assert_eq!(food.source, None);
    (book, memory)
}

fn cue(topic: Topic) -> CueV1 {
    CueV1 {
        as_of: NOW,
        topic,
        person: None,
        place: None,
        commitment: None,
        limit: 2,
    }
}

fn rank(gpu: &LocalGpu, book: &Book, memory: &Memory, width: u32) {
    let q = cue(Topic::Debt);
    let debt = memory.inspect(gpu, book, q, width).unwrap();
    let rows = &debt.rows;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0].recency, rows[0].relevance, rows[0].score),
        (1000, 10000, 7900)
    );
    assert_eq!(
        (rows[1].recency, rows[1].relevance, rows[1].score),
        (10000, 0, 2300)
    );
    assert_eq!(
        (rows[0].source, rows[0].amount, rows[1].amount),
        (None, Some(90), None)
    );
    assert_eq!(rows[1].place, Some(77));
    assert_eq!(debt.answer, Act::Refuse);
    let food = memory.inspect(gpu, book, cue(Topic::Meal), width).unwrap();
    assert_eq!(
        (food.rows[0].topic, food.rows[0].score),
        (Topic::Meal, 7300)
    );
    assert_eq!((food.rows[1].score, food.answer), (2900, Act::Accept));
    intersections(gpu, book, memory, width);
}

fn intersections(gpu: &LocalGpu, book: &Book, memory: &Memory, width: u32) {
    let q = cue(Topic::Debt);
    let all = CueV1 {
        person: Some(8),
        place: Some(42),
        commitment: Some(3),
        limit: 1,
        ..q
    };
    let now = memory.inspect(gpu, book, all, width).unwrap();
    assert_eq!(now.rows.len(), 1);
    assert_eq!(now.rows[0].relevance, 7500);
    let old = memory
        .inspect(
            gpu,
            book,
            CueV1 {
                as_of: DAY,
                limit: 2,
                ..all
            },
            width,
        )
        .unwrap();
    assert_eq!(old.rows.len(), 1);
    assert_eq!(
        (old.rows[0].source, old.rows[0].relevance),
        (Some(8), 10000)
    );
    println!("rank width={width} debt=7900 breakfast=2300 reversed=7300/2900 hidden_name=true");
}

fn rejected(gpu: &LocalGpu, book: &Book, memory: &mut Memory, width: u32) {
    let stranger = Memory::new(book, 10).receive(gpu, book, meal(), width);
    assert_eq!(
        stranger,
        Err(MemoryError::Device(SocietyError::Refused(Refusal::Denied)))
    );
    let prior = memory.clone();
    let duplicate = memory.receive(gpu, book, meal(), width);
    assert_eq!(
        duplicate,
        Err(MemoryError::Device(SocietyError::Refused(
            Refusal::Duplicate
        )))
    );
    let invalid = CueV1 {
        limit: 0,
        ..cue(Topic::Debt)
    };
    assert_eq!(
        memory.inspect(gpu, book, invalid, width),
        Err(MemoryError::Device(SocietyError::Refused(Refusal::Range)))
    );
    assert!(memory == &prior);
}

fn window() -> Query {
    Query {
        filter: Filter::All,
        from: 0,
        until: NOW + 1,
        as_of: NOW,
        limit: 8,
    }
}

fn saying(gpu: &LocalGpu, book: &mut Book, width: u32) {
    let events = vec![event(40, NOW + 1, 7), event(41, NOW + 1, 8)];
    let command = Command {
        until: u64::from(NOW) + 1,
        events,
    };
    book.advance(
        gpu,
        Change {
            command,
            facts: vec![],
            notices: vec![],
        },
        width,
    )
    .unwrap();
}

// The coordinator can audit past disclosures. No archived fields leave this
// function or enter the resident's present perspective.
fn audit_receipts(gpu: &LocalGpu, book: &Book, width: u32) {
    let archive = book.reader(gpu, 7, width).unwrap();
    let historical = archive.page(window(), None).unwrap();
    assert_eq!(historical.rows.len(), 2);
    assert_eq!(historical.rows[0].actor, Some(8));
}

fn inspect(gpu: &LocalGpu, width: u32) -> (Book, Memory) {
    let (mut book, mut memory) = build(gpu, width);
    let (mut control, unchanged) = build(gpu, width);
    rank(gpu, &book, &memory, width);
    rejected(gpu, &book, &mut memory, width);
    let expected = unchanged
        .inspect(gpu, &control, cue(Topic::Debt), width)
        .unwrap();
    for _ in 0..10 {
        audit_receipts(gpu, &book, width);
        assert_eq!(
            memory.inspect(gpu, &book, cue(Topic::Debt), width).unwrap(),
            expected
        );
    }
    assert!(memory == unchanged);
    assert_eq!(book.save().unwrap(), control.save().unwrap());
    saying(gpu, &mut book, width);
    saying(gpu, &mut control, width);
    assert_eq!(book.journal(), control.journal());
    assert_eq!(book.journal().latest().clock.events[0].id, 88);
    let q = CueV1 {
        as_of: NOW + 1,
        ..cue(Topic::Debt)
    };
    let next = memory.inspect(gpu, &book, q, width).unwrap();
    assert_eq!(next, unchanged.inspect(gpu, &control, q, width).unwrap());
    assert_eq!(next.answer, Act::Refuse);
    assert_eq!((next.rows[1].place, next.rows[1].fidelity), (None, 2999));
    println!("read width={width} inspections=10 pending=88 draws=equal memory=equal next=Refuse");
    (book, memory)
}

fn recount(gpu: &LocalGpu, width: u32, mut book: Book, mut memory: Memory) {
    let tell = Retell {
        episode: 1,
        cause: 40,
    };
    let wrong = Retell { cause: 41, ..tell };
    assert_eq!(
        memory.recount(gpu, &book, wrong, width),
        Err(MemoryError::Device(SocietyError::Refused(Refusal::Denied)))
    );
    memory.recount(gpu, &book, tell, width).unwrap();
    let once = memory.clone();
    assert_eq!(
        memory.recount(gpu, &book, tell, width),
        Err(MemoryError::Device(SocietyError::Refused(
            Refusal::Duplicate
        )))
    );
    assert!(memory == once);
    let events = vec![event(42, NOW + 2, 7)];
    let command = Command {
        until: u64::from(NOW) + 2,
        events,
    };
    book.advance(
        gpu,
        Change {
            command,
            facts: vec![],
            notices: vec![],
        },
        width,
    )
    .unwrap();
    memory
        .recount(gpu, &book, Retell { cause: 42, ..tell }, width)
        .unwrap();
    verify_tellings(gpu, &book, &memory, width);
}

fn forgotten_cues(gpu: &LocalGpu, book: &Book, memory: &Memory, width: u32) {
    let guessed = CueV1 {
        as_of: NOW + 2,
        person: Some(8),
        place: Some(77),
        ..cue(Topic::Debt)
    };
    let unrelated = CueV1 {
        person: Some(99),
        place: Some(55),
        ..guessed
    };
    let current = memory.inspect(gpu, book, guessed, width).unwrap();
    assert_eq!(
        current,
        memory.inspect(gpu, book, unrelated, width).unwrap()
    );
    let debt = current.rows[0];
    let food = current.rows[1];
    assert_eq!((debt.source, debt.relevance), (None, 3333));
    assert_eq!((food.place, food.amount, food.relevance), (None, None, 0));
}

fn verify_tellings(gpu: &LocalGpu, book: &Book, memory: &Memory, width: u32) {
    let q = CueV1 {
        as_of: NOW + 2,
        ..cue(Topic::Debt)
    };
    let current = memory.inspect(gpu, book, q, width).unwrap().rows[0];
    assert_eq!(
        (current.source, current.recency, current.reinforcements),
        (None, 10000, 2)
    );
    assert!(current.fidelity < 5000);
    forgotten_cues(gpu, book, memory, width);
    // Historical evidence is available only to the coordinator.
    let prior = memory
        .inspect(gpu, book, CueV1 { as_of: DAY, ..q }, width)
        .unwrap()
        .rows[0];
    assert_eq!((prior.source, prior.reinforcements), (Some(8), 0));
    let archive = book.diagnostics(gpu, width).page(window(), None).unwrap();
    assert_eq!(archive.rows[0].actor, Some(8));
    println!(
        "retell width={width} source=hidden repetitions=2 duplicate=rejected hidden_cues=ignored"
    );
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let (book, memory) = inspect(&gpu, width);
        recount(&gpu, width, book, memory);
    }
}
