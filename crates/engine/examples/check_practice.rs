//! OFC-01. Run only with the supervised Metal plan. No public resident data.
use hermeneutic_core::{
    LocalGpu, Refusal,
    biography::{Book, Change, Fact, Kind, Notice},
    clock::{Clock, Event},
    journal::Command,
    parameters::{Design, Food, Foundation, Pace, Settings},
    practice::*,
    production::Workshop,
    recall::{CueV1, Impression, Memory, Topic},
    society::{Program, SocietyError},
};

#[path = "check_parameters/map.rs"]
mod map;

const DAY: u32 = 86400;
const END: u32 = 85670;
const DESIGN: Design = Design {
    seed: 0x5a17_0000_0000_005b,
    workshop: 9,
    settings: Settings::Assisted(Food::Enough, Pace::Standard),
};

fn action(id: u32, activity: Activity, from: u32) -> Action {
    let until = from + if activity == Activity::Train { 20 } else { 300 };
    Action {
        id,
        feedback: 8000,
        offer: Offer {
            activity,
            window: Window {
                from,
                until,
                free_at: 0,
                access: true,
            },
        },
    }
}

fn refused(reason: Refusal) -> SocietyError {
    SocietyError::Refused(reason)
}

fn event(id: u32, at: u32) -> Event {
    Event {
        id: id.into(),
        actor: 90,
        phase: 1,
        resource: 0,
        priority: 1,
        start: at.into(),
        due: at.into(),
    }
}

fn demonstration(reader: u32, id: u32, at: u32, direct: bool) -> Change {
    let event = event(id, at);
    let fact = Fact {
        event: id,
        kind: Kind::Stay,
        place: 42,
        actor: event.actor,
        until: at + 1,
        target: None,
        organization: None,
        amount: None,
        cause: None,
    };
    let notice = Notice {
        event: id,
        reader,
        fields: Notice::ACTOR,
        direct,
        fidelity: 8000,
    };
    Change {
        command: Command {
            until: event.due,
            events: vec![event],
        },
        facts: vec![fact],
        notices: vec![
            notice,
            Notice {
                reader: 0,
                ..notice
            },
        ],
    }
}

struct Notes {
    actor: u32,
    book: Book,
    memory: Memory,
}

impl Notes {
    fn lesson(&self, episode: u32, understood: [u32; 2]) -> Lesson<'_> {
        Lesson {
            book: &self.book,
            memory: &self.memory,
            episode,
            understood,
        }
    }
}

struct Trial<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

#[derive(Clone, Eq, PartialEq)]
struct Run {
    worker: Practice,
    station: Workshop,
}

impl Trial<'_> {
    fn setup(&self) -> (Foundation<'static>, Notes) {
        let bad = DESIGN.assess(self.gpu, &map::zero_site(), self.width);
        assert_eq!(
            bad,
            Err(hermeneutic_core::parameters::Error::Device(refused(
                Refusal::Conflict
            )))
        );
        let base = DESIGN
            .form(self.gpu, &map::village(100, false, false), self.width)
            .unwrap();
        let profile = &base.profiles[2];
        assert!(profile.tool.is_some());
        let actor = profile.actor;
        let initial = Clock {
            now: 0,
            seed: 91,
            cursor: 0,
            events: vec![],
        };
        let book = Book::start(self.gpu, initial, 1, self.width).unwrap();
        let memory = Memory::new(&book, actor);
        (
            base,
            Notes {
                actor,
                book,
                memory,
            },
        )
    }

    fn observe(&self, notes: &mut Notes, id: u32, at: u32, direct: bool) {
        let change = demonstration(notes.actor, id, at, direct);
        notes.book.advance(self.gpu, change, self.width).unwrap();
        let entry = Impression {
            event: id,
            topic: Topic::Work,
            commitment: Some(REPAIR),
            impact: 0,
        };
        notes
            .memory
            .receive(self.gpu, &notes.book, entry, self.width)
            .unwrap();
    }

    fn review(&self, run: &Run, attempt: Action) -> Review {
        run.worker
            .inspect(self.gpu, run.station, attempt.offer, self.width)
            .unwrap()
    }

    fn attempt(&self, run: &mut Run, attempt: Action) -> Receipt {
        run.worker
            .execute(self.gpu, &mut run.station, attempt, self.width)
            .unwrap()
    }

    fn reject(&self, run: &mut Run, attempt: Action, reason: Refusal) {
        let original = run.clone();
        let result = run
            .worker
            .execute(self.gpu, &mut run.station, attempt, self.width);
        assert_eq!(result, Err(refused(reason)));
        assert!(*run == original);
    }

    fn without_tool(&self, resident: &mut Practice, run: &Run, book: &Book) {
        let mut memory = Memory::new(book, 0);
        let entry = Impression {
            event: 31,
            topic: Topic::Work,
            commitment: Some(REPAIR),
            impact: 0,
        };
        memory.receive(self.gpu, book, entry, self.width).unwrap();
        let lesson = Lesson {
            book,
            memory: &memory,
            episode: 1,
            understood: [4, 9],
        };
        resident.study(self.gpu, lesson, self.width).unwrap();
        let mut other = Run {
            worker: resident.clone(),
            station: run.station,
        };
        let exercise = action(3, Activity::Train, 85620);
        assert_eq!(self.review(&other, exercise).status, Status::NoTool);
        self.reject(&mut other, exercise, Refusal::Denied);
    }

    fn untrained(&self, run: &mut Run, other: &mut Practice, notes: &mut Notes) {
        let service = action(5, Activity::Repair, END);
        let cold = self.review(run, service);
        assert_eq!(
            (cold.knowledge, cold.status),
            (Knowledge::Unknown, Status::NoTheory)
        );
        self.observe(notes, 31, 85601, true);
        let foreign = other.study(self.gpu, notes.lesson(1, [4, 9]), self.width);
        assert_eq!(foreign, Err(refused(Refusal::Denied)));
        self.without_tool(other, run, &notes.book);
        run.worker
            .study(self.gpu, notes.lesson(1, [4, 7]), self.width)
            .unwrap();
        let exercise = action(3, Activity::Train, 85620);
        let pre = self.review(run, exercise);
        assert_eq!(
            (pre.knowledge, pre.status),
            (Knowledge::Studied, Status::Ready)
        );
        assert_eq!(
            (pre.dexterity, pre.seconds, run.station.inputs),
            (2000, 20, 48)
        );
        assert_eq!(self.review(run, service).status, Status::Untrained);
        let first = self.attempt(run, exercise);
        assert!(!first.correct && run.worker.credential().is_none());
        assert_eq!((first.before, first.after, first.end), (2000, 2600, 85640));
        assert_eq!(run.worker.totals(), (1, 0, 20));
        assert_eq!((run.station.inputs, run.station.revision), (47, 1));
        self.reject(run, service, Refusal::Denied);
    }

    fn train(&self, run: &mut Run, notes: &mut Notes) {
        self.observe(notes, 32, 85641, true);
        run.worker
            .study(self.gpu, notes.lesson(2, [4, 9]), self.width)
            .unwrap();
        assert!(run.worker.credential().is_none());
        let second = self.attempt(run, action(4, Activity::Train, 85650));
        assert_eq!((second.before, second.after, second.end), (2600, 3140, END));
        assert!(second.correct && run.worker.credential() == Some((4, END)));
        assert_eq!(run.worker.totals(), (2, 0, 40));
        assert_eq!(
            (
                run.station.inputs,
                run.station.revision,
                run.station.closed_at
            ),
            (46, 2, END.into())
        );
        let width = self.width;
        println!(
            "practice width={width} dex=2000,2600,3140 seconds=0,20,40 inputs=48,47,46 first=wrong"
        );
    }

    fn requirements(&self, run: &Run, original: Workshop) {
        let mut copy = run.clone();
        let repair = action(5, Activity::Repair, END);
        let good = self.review(run, repair);
        assert_eq!(
            (good.knowledge, good.status, good.seconds),
            (Knowledge::Qualified, Status::Ready, 300)
        );
        let mut short = repair;
        short.offer.window.until -= 1;
        assert_eq!(self.review(run, short).status, Status::TooShort);
        self.reject(&mut copy, short, Refusal::Time);
        let mut busy = repair;
        busy.offer.window.free_at = END + 1;
        assert_eq!(self.review(run, busy).status, Status::Busy);
        self.reject(&mut copy, busy, Refusal::Time);
        self.reject(
            &mut copy,
            action(5, Activity::Train, END - 1),
            Refusal::Time,
        );
        let mut missing = repair;
        missing.offer.window.access = false;
        assert_eq!(self.review(run, missing).status, Status::NoTool);
        self.reject(&mut copy, missing, Refusal::Denied);
        copy.station.inputs = 0;
        assert_eq!(self.review(&copy, repair).status, Status::NoMaterial);
        self.reject(&mut copy, repair, Refusal::Missing);
        copy.station = original;
        self.reject(&mut copy, repair, Refusal::Conflict);
    }

    fn delivery(&self, run: &Run) {
        let mut copy = run.clone();
        let service = self.attempt(&mut copy, action(5, Activity::Repair, END));
        assert!(service.correct && copy.worker.credential() == Some((4, END)));
        assert_eq!(
            (service.before, service.after, service.end),
            (3140, 3626, 85970)
        );
        assert_eq!(copy.worker.totals(), (2, 1, 340));
        let expected = Workshop {
            inputs: 45,
            revision: 3,
            closed_at: 85970,
            ..run.station
        };
        assert!(copy.station == expected);
        self.reject(
            &mut copy,
            action(5, Activity::Repair, 85970),
            Refusal::Duplicate,
        );
        let width = self.width;
        println!(
            "repair width={width} first=denied delivery=1 seconds=340 inputs=45 duplicate=refused"
        );
    }

    fn recovery(&self, run: &Run, delay: u32) -> (Run, Receipt) {
        let mut copy = run.clone();
        let next = self.attempt(&mut copy, action(5, Activity::Train, END + delay));
        assert_eq!(copy.worker.totals(), (3, 0, 60));
        assert_eq!((copy.station.inputs, copy.station.revision), (45, 3));
        (copy, next)
    }

    fn pauses(&self, run: &Run) {
        let direct = self.recovery(run, 30 * DAY);
        let continuous = self.recovery(run, 0).1;
        let short = self.recovery(run, DAY).1;
        assert_eq!((continuous.before, continuous.after), (3140, 3626));
        assert_eq!((short.before, short.after), (3116, 3604));
        for delay in [3599, 3601, DAY + 3599, 29 * DAY + 1, 30 * DAY] {
            let projected = self.review(run, action(5, Activity::Repair, END + delay));
            assert_eq!(
                (projected.knowledge, projected.status),
                (Knowledge::Qualified, Status::Ready)
            );
        }
        let repeated = self.recovery(run, 30 * DAY);
        assert!(direct == repeated);
        let late = repeated.1;
        assert_eq!((late.before, late.after), (2420, 2978));
        assert_eq!(continuous.precision - short.precision, 18);
        assert_eq!(continuous.precision - late.precision, 540);
        let recovered = self.review(&repeated.0, action(6, Activity::Repair, late.end));
        assert!(recovered.precision > late.precision && recovered.precision < short.precision);
        let width = self.width;
        println!(
            "pause width={width} short=3116 long=2420 precision_loss=18,540 resumed=2978 reads=equal"
        );
    }

    fn authority(&self, mut fresh: Practice, notes: &mut Notes) {
        let before = fresh.clone();
        self.observe(notes, 33, 85671, false);
        let indirect = fresh.study(self.gpu, notes.lesson(3, [4, 9]), self.width);
        assert_eq!(indirect, Err(refused(Refusal::Denied)));
        let as_of = 85641 + DAY;
        let command = Command {
            until: as_of.into(),
            events: vec![],
        };
        let wait = Change {
            command,
            facts: vec![],
            notices: vec![],
        };
        notes.book.advance(self.gpu, wait, self.width).unwrap();
        let cue = CueV1 {
            as_of,
            topic: Topic::Work,
            person: None,
            place: Some(42),
            commitment: Some(REPAIR),
            limit: 8,
        };
        let recall = notes
            .memory
            .inspect(self.gpu, &notes.book, cue, self.width)
            .unwrap();
        let prior = recall.rows.iter().find(|r| r.episode == 2).unwrap();
        assert!(prior.direct && prior.source.is_none() && prior.fidelity == 4000);
        let forgotten = fresh.study(self.gpu, notes.lesson(2, [4, 9]), self.width);
        assert_eq!(forgotten, Err(refused(Refusal::Denied)));
        assert_eq!(fresh, before);
    }

    fn boundary(lesson: &[u32]) -> [Vec<u32>; 5] {
        let mut first = lesson.to_vec();
        first[22] = 65;
        let mut last = lesson.to_vec();
        last[6..10].copy_from_slice(&[100, 65, 4, 9]);
        last[14] = 2000;
        last[22] = 68;
        let mut overflow = last.clone();
        overflow[22] = 69;
        let mut delivery = vec![
            1, 7, 1, 42, 4000, 1, 500, 2, 4, 7, 0, 20, 2, 320, 3140, 1, 1, 2, 320,
        ];
        delivery.extend([600, 1, 7, 3, 600, 3, 22, 42, 1, 90, 4, 9]);
        let mut impossible = delivery.clone();
        impossible[11] = 0;
        [first, last, overflow, impossible, delivery]
    }

    fn batch(&self) {
        let mut lesson = vec![1, 7, 1, 42, 4000, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        lesson.extend([100, 1, 7, 1, 100, 3, 22, 42, 1, 90, 4, 9]);
        let mut branch = lesson.clone();
        branch[20] = 2;
        let mut stale = lesson.clone();
        stale[23] = 101;
        let mut absent = lesson.clone();
        absent[28] = u32::MAX;
        let mut rows = vec![lesson.clone(), branch, stale, absent];
        rows.extend(Self::boundary(&lesson));
        rows.push(lesson);
        let replies = self
            .gpu
            .society(Program::Practice, &rows, self.width)
            .unwrap();
        assert!(replies.len() == 10 && replies[0].is_ok() && replies[0] == replies[9]);
        assert_eq!(replies[1].as_ref().err(), Some(&Refusal::Denied));
        assert_eq!(replies[2].as_ref().err(), Some(&Refusal::Time));
        assert_eq!(replies[3].as_ref().err(), Some(&Refusal::Denied));
        assert_eq!(replies[4].as_ref().unwrap()[6], 65);
        assert_eq!(replies[5].as_ref().unwrap()[6], 68);
        assert_eq!(replies[6].as_ref().err(), Some(&Refusal::Capacity));
        assert_eq!(replies[7].as_ref().err(), Some(&Refusal::Invalid));
        assert_eq!(&replies[8].as_ref().unwrap()[9..11], &[0, 20]);
        let width = self.width;
        println!("recall width={width} foreign=denied indirect=denied forgotten=denied bad_rows=5");
        println!("limits width={width} episodes=65,68 overflow=denied history=checked");
    }

    fn run(&self) {
        let (base, mut notes) = self.setup();
        let open = |actor| Practice::open(self.gpu, &base, actor, &notes.book, self.width).unwrap();
        let worker = open(notes.actor);
        let mut other = open(0);
        let mut run = Run {
            worker: worker.clone(),
            station: base.station,
        };
        self.untrained(&mut run, &mut other, &mut notes);
        self.train(&mut run, &mut notes);
        let before = notes.memory.clone();
        self.requirements(&run, base.station);
        self.delivery(&run);
        self.pauses(&run);
        assert!(notes.memory == before);
        self.authority(worker, &mut notes);
        self.batch();
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = &LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        Trial { gpu, width }.run();
    }
}
