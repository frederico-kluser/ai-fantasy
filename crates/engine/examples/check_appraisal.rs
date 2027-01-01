//! FUT-06. Private appraisals, civil recovery and the cue an actual listener hears.
use hermeneutic_core::{
    LocalGpu, Refusal,
    appraisal::{Cue, Mind, Reaction, Reading},
    biography::{Book, Change, Fact, Kind, Notice},
    clock::{Clock, Event, Tick},
    encounter::{Encounter, Meeting, Outcome, Participant},
    journal::Command,
    planning::MealContext,
    recall::{Impression, Memory, Topic},
    resident::{Activity, Perception, Resident, Signal, Traits},
    scene::{Act, dialogue::Hearing},
    society::SocietyError,
    world_map::{Building, FoodSupply, Occupation, Scenario, WorldMap},
};

const DAY: u32 = 86400;
const NOW: u32 = 21600;
const REFUSAL: u64 = 31;

fn meeting(gpu: &LocalGpu, width: u32) -> Book {
    let origin = Clock {
        now: 0,
        seed: 91,
        cursor: 0,
        events: vec![],
    };
    let mut book = Book::start(gpu, origin, 1, width).unwrap();
    book.advance(gpu, refusal(), width).unwrap();
    book
}

fn refusal() -> Change {
    let visit = Event {
        id: REFUSAL,
        actor: 17,
        phase: 1,
        resource: 0,
        priority: 1,
        start: NOW.into(),
        due: NOW.into(),
    };
    let reply = Event {
        id: 32,
        actor: 7,
        phase: 7,
        ..visit
    };
    let command = Command {
        until: NOW.into(),
        events: vec![visit, reply],
    };
    disclosures(command)
}

fn disclosures(command: Command) -> Change {
    let fact = Fact {
        event: REFUSAL as u32,
        actor: 17,
        place: 42,
        kind: Kind::Stay,
        until: NOW + 1,
        target: None,
        organization: None,
        amount: None,
        cause: None,
    };
    let notices = [7, 8, 9].map(|reader| Notice {
        reader,
        event: fact.event,
        direct: true,
        fidelity: 8000,
        fields: if reader == 9 { 0 } else { Notice::ACTOR },
    });
    Change {
        command,
        facts: vec![fact],
        notices: notices.to_vec(),
    }
}

fn copies(gpu: &LocalGpu, book: &Book, width: u32) -> [Perception; 3] {
    let entry = Impression {
        event: REFUSAL as u32,
        topic: Topic::Debt,
        commitment: Some(3),
        impact: -6000,
    };
    let views = [7, 8, 9].map(|person| {
        Memory::new(book, person)
            .receive(gpu, book, entry, width)
            .unwrap()
    });
    assert_eq!(views.map(|r| r.source), [Some(17), Some(17), None]);
    assert_eq!(views.map(|r| r.fidelity), [8000; 3]);
    views
}

fn reading(receipt: Perception) -> Reading {
    Reading {
        receipt,
        act: Act::Refuse,
        impact: -6000,
        own: 0,
        external: 0,
        exposure: 0,
        novelty: 0,
        confidence: 10000,
        risk: 0,
        direct: true,
        exercise: 0,
        practice: 0,
    }
}

fn reactions(gpu: &LocalGpu, views: [Perception; 3], width: u32) -> (Mind, Mind) {
    let own = Reading {
        own: 10000,
        exposure: 5000,
        novelty: 2500,
        ..reading(views[0])
    };
    let mut ana = Mind::new(7, [0, 0, 0, 0, 0, 0, 0, 200, 0, 0]);
    let a = ana.advance(gpu, NOW, &[own], width).unwrap();
    assert_eq!(a.levels, [0, 4800, 0, 0, 0, 1200, 2400, 5000, 0, 0]);
    assert_eq!((a.goal, a.tone), (480, -500));
    others(gpu, views, width);
    let mut calm = Mind::new(7, [0, 0, 0, 0, 0, 0, 0, 199, 0, 0]);
    assert_eq!(
        calm.advance(gpu, NOW, &[own], width).unwrap().levels[7],
        4999
    );
    println!(
        "readings width={width} act=Refuse strength=4800 guilt=5000 anger=3600 fear=3600 source=hidden"
    );
    (ana, calm)
}

fn others(gpu: &LocalGpu, views: [Perception; 3], width: u32) {
    let injustice = Reading {
        external: 7500,
        ..reading(views[1])
    };
    let risk = Reading {
        confidence: 7500,
        risk: 10000,
        ..reading(views[2])
    };
    let b = Mind::new(8, [0; 10])
        .advance(gpu, NOW, &[injustice], width)
        .unwrap();
    assert_eq!(b.causes[0].strength, 4800);
    assert_eq!(
        b.causes[0].contribution,
        [0, 4800, 0, 3600, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!((b.goal, b.tone), (480, 360));
    let c = Mind::new(9, [0; 10])
        .advance(gpu, NOW, &[risk], width)
        .unwrap();
    assert_eq!(c.levels, [0, 3600, 3600, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!((c.goal, c.tone), (720, 0));
}

fn village(gpu: &LocalGpu, width: u32) -> (WorldMap<'static>, Occupation) {
    let houses = &[Building {
        id: 4,
        place: 42,
        capacity: 100,
    }];
    let scenario = Scenario {
        population: 100,
        crisis: true,
    };
    let map = WorldMap::import(&[42], houses, &[], scenario).unwrap();
    let supply = FoodSupply {
        place: 42,
        portions: 0,
    };
    let homes = gpu.occupy(map, supply, width).unwrap();
    (map, homes)
}

fn encounter(gpu: &LocalGpu, tick: &Tick, copies: &[Perception], width: u32) -> Encounter {
    let (map, homes) = village(gpu, width);
    let people = [7, 8, 9, 10].map(|id| Resident::new(id, 0, Traits::default()));
    let intervals = people.each_ref().map(|p| p.during(Activity::Wait));
    let cast = gpu
        .advance_residents(&intervals, &tick.clock, copies, width)
        .unwrap();
    let context = MealContext {
        map,
        occupation: &homes,
        place: 42,
    };
    let plans: Vec<_> = cast
        .iter()
        .map(|p| gpu.plan_meal(p, context, width).unwrap())
        .collect();
    let members: Vec<_> = cast
        .iter()
        .zip(&plans)
        .zip([0, 1, 4, 5])
        .map(|((person, plan), position)| Participant {
            person,
            plan,
            position,
        })
        .collect();
    let scene = Meeting {
        origin: 0,
        fact: 91,
        place: 42,
        food: 3,
        speech_phase: 7,
        interrupt_phase: 8,
    };
    let turn = gpu.encounter(tick, scene, &members, width).unwrap();
    channels_heard(&turn);
    turn
}

fn channels_heard(turn: &Encounter) {
    let Outcome::Spoken { event, speech } = turn.outcome() else {
        panic!("expected a question")
    };
    assert_eq!(
        (event, turn.person(speech.author), turn.at()),
        (32, Some(7), NOW.into())
    );
    let heard = |id| turn.witness(id).unwrap().hearing;
    assert!(matches!(heard(8), Hearing::Direct { tone: Some(_), .. }));
    assert!(matches!(heard(9), Hearing::Fragment { .. }));
    assert_eq!(heard(10), Hearing::Absent);
}

fn observe(gpu: &LocalGpu, width: u32) {
    let book = meeting(gpu, width);
    let views = copies(gpu, &book, width);
    let (ana, calm) = reactions(gpu, views, width);
    let turn = encounter(gpu, book.journal().latest(), &views, width);
    let private = ana.save();
    assert_eq!(ana.observe(gpu, &turn, 8, width), Ok(Some(Cue::Tense)));
    assert_eq!(calm.observe(gpu, &turn, 8, width), Ok(Some(Cue::Calm)));
    assert_eq!(ana.observe(gpu, &turn, 9, width), Ok(None));
    assert_eq!(ana.observe(gpu, &turn, 10, width), Ok(None));
    let stale = Mind::new(7, [0; 10]);
    assert_eq!(
        stale.observe(gpu, &turn, 8, width),
        Err(SocietyError::Refused(Refusal::Denied))
    );
    assert_eq!(ana.save(), private);
    println!("cues width={width} direct=Tense below=Calm fragment=none absent=none stale=denied");
}

fn input(id: u32, signal: Signal, impact: i32) -> Reading {
    let receipt = Perception {
        id: (1 << 32) + u64::from(id),
        recipient: 7,
        source: None,
        subject: 3,
        signal,
        importance: 10000,
        fidelity: 10000,
        at: 10,
    };
    Reading {
        impact,
        ..reading(receipt)
    }
}

fn channels(gpu: &LocalGpu, width: u32) {
    let events = [
        input(1, Signal::Gain, 2400),
        input(2, Signal::Revulsion, 1100),
        input(3, Signal::Exclusion, 1500),
        input(4, Signal::Idle, 1800),
    ];
    let mut mind = Mind::new(7, [0; 10]);
    let report = mind.advance(gpu, 10, &events, width).unwrap();
    assert_eq!(report.levels, [6800, 0, 0, 0, 1100, 0, 0, 0, 1500, 1800]);
    assert_eq!(report.causes[0].id, 0x1_0000_0001);
    assert_eq!((report.goal, report.tone), (-680, 0));
    let later = mind.advance(gpu, 7210, &[], width).unwrap();
    assert_eq!(later.levels[9], 900);
}

fn simultaneous() -> [Reading; 5] {
    [
        input(1, Signal::Offense, -8000),
        input(2, Signal::Offense, -5000),
        input(3, Signal::Repair, 6000),
        input(4, Signal::Threat, -9000),
        input(5, Signal::Safety, 6000),
    ]
}

fn recovery(gpu: &LocalGpu, width: u32) {
    let base = [0, 0, 1000, 1000, 0, 0, 0, 0, 0, 0];
    let mut direct = Mind::new(7, base);
    let mut split = direct.clone();
    let events = simultaneous();
    let first = split.advance(gpu, 10, &events, width).unwrap();
    assert_eq!(first.causes[2].contribution[3], -6000);
    assert_eq!(first.causes[4].contribution[2], -6000);
    assert_eq!(first.levels, [0, 10000, 4000, 8000, 0, 0, 0, 0, 0, 0]);
    assert_eq!((first.goal, first.tone), (1000, 800));
    let segment = split.advance(gpu, 2710, &[], width).unwrap();
    assert_eq!(segment.levels, [0, 9170, 3751, 7419, 0, 0, 0, 0, 0, 0]);
    let mut bytes = split.save();
    let mut copy = Mind::restore(gpu, &bytes, width).unwrap();
    assert_eq!(copy, split);
    bytes[0] ^= 1;
    assert_eq!(Mind::restore(gpu, &bytes, width), Err(SocietyError::Reply));
    let half = copy.advance(gpu, 21610, &[], width).unwrap();
    assert_eq!(half.levels, [0, 5000, 2500, 4500, 0, 0, 0, 0, 0, 0]);
    assert_eq!(half, direct.advance(gpu, 21610, &events, width).unwrap());
    assert_eq!(copy.save(), direct.save());
    let recovered = copy.advance(gpu, 302410, &[], width).unwrap();
    assert_eq!(recovered.levels, base);
    println!(
        "recovery width={width} initial=8000 segment=7419 half=4500 base=1000 restored=equal corrupt=rejected"
    );
}

fn exercise(id: u32, at: u32) -> Reading {
    let mut row = input(id, Signal::Idle, 0);
    row.receipt.at = at.into();
    Reading {
        exercise: id,
        practice: 10000,
        ..row
    }
}

fn refuse(mind: &mut Mind, gpu: &LocalGpu, width: u32, row: Reading, reason: Refusal) {
    let before = mind.save();
    assert_eq!(
        mind.advance(gpu, DAY + 10, &[row], width),
        Err(SocietyError::Refused(reason))
    );
    assert_eq!(mind.save(), before);
}

fn rejected(gpu: &LocalGpu, width: u32, mind: &mut Mind) {
    let last = exercise(38, DAY + 10);
    let mut duplicate = last;
    duplicate.receipt.id = exercise(37, 10).receipt.id;
    refuse(mind, gpu, width, duplicate, Refusal::Duplicate);
    let mut repeated = last;
    repeated.exercise = 37;
    refuse(mind, gpu, width, repeated, Refusal::Duplicate);
    let mut foreign = last;
    foreign.receipt.recipient = 9;
    refuse(mind, gpu, width, foreign, Refusal::Denied);
    let mut weak = last;
    weak.receipt.fidelity = 9999;
    refuse(mind, gpu, width, weak, Refusal::Denied);
    let mut indirect = last;
    indirect.direct = false;
    refuse(mind, gpu, width, indirect, Refusal::Denied);
    let mut negligible = last;
    negligible.receipt.importance = 9;
    refuse(mind, gpu, width, negligible, Refusal::Denied);
    let mut excess = last;
    excess.own = 5001;
    excess.external = 5000;
    refuse(mind, gpu, width, excess, Refusal::Range);
}

fn state(r: &Reaction) -> (i32, i32, i32, u32) {
    (r.stable, r.trend, r.effective, r.qualifying)
}

fn formation(gpu: &LocalGpu, width: u32) {
    let mut mind = Mind::new(7, [0; 10]);
    let start: Vec<_> = (1..=37).map(|id| exercise(id, 10)).collect();
    let prior = mind.advance(gpu, 10, &start, width).unwrap();
    assert_eq!(state(&prior), (0, 9793, 2937, 29));
    rejected(gpu, width, &mut mind);
    let mut same = mind.clone();
    let mut short = mind.clone();
    let one = same.advance(gpu, DAY, &[exercise(38, 11)], width).unwrap();
    assert_eq!((one.stable, one.qualifying), (0, 30));
    let early = short
        .advance(gpu, 2 * DAY, &[exercise(38, DAY + 9)], width)
        .unwrap();
    assert_eq!((early.stable, early.qualifying), (0, 30));
    let ready = mind
        .advance(gpu, DAY + 10, &[exercise(38, DAY + 10)], width)
        .unwrap();
    assert_eq!(state(&ready), (0, 8932, 2679, 30));
    let closed = mind.advance(gpu, 2 * DAY, &[], width).unwrap();
    assert_eq!(state(&closed), (500, 8039, 2911, 0));
    assert_eq!(closed.tone, -291);
    let mut bad = exercise(1, 10);
    bad.practice = -10000;
    let negative = Mind::new(7, [0; 10])
        .advance(gpu, 10, &[bad], width)
        .unwrap();
    assert_eq!(state(&negative), (0, -1000, -300, 0));
    println!(
        "practice width={width} qualified=29/30 same_day=0 elapsed_86399=0 elapsed_86400=500 repeated=rejected"
    );
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        observe(&gpu, width);
        channels(&gpu, width);
        recovery(&gpu, width);
        formation(&gpu, width);
    }
}
