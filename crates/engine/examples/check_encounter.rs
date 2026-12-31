//! Physical turns using confirmed residents, GPU meal intentions and clock resolutions.
use hermeneutic_core::{
    Error, LocalGpu, Refusal,
    clock::{Clock, Event, Tick},
    encounter::{Encounter, EncounterError, Meeting, Outcome, Participant, Witness},
    planning::{Intent, MealContext, MealPlan},
    resident::{Activity, Perception, Resident, Signal, Traits},
    scene::{
        Act, Object, Tone, Topic, Volume,
        dialogue::{Hearing, Speech},
    },
    world_map::{Building, FoodSupply, Route, Scenario, WorldMap},
};

#[path = "check_encounter/batch.rs"]
mod batch;
#[path = "check_encounter/setup.rs"]
mod setup;

const START: u64 = 1 << 32;
const NOW: u64 = START + 21600;
const BID: u64 = START + 66;
const MEETING: Meeting = Meeting {
    origin: START,
    fact: 91,
    place: 42,
    food: 3,
    speech_phase: 7,
    interrupt_phase: 8,
};

struct Probe<'a> {
    gpu: &'a LocalGpu,
    width: u32,
}

fn bid(id: u64, actor: u32, priority: u32) -> Event {
    Event {
        id,
        actor,
        priority,
        phase: 7,
        resource: 0,
        start: NOW,
        due: NOW,
    }
}

fn assert_whisper(turn: &Encounter) {
    assert_eq!(turn.at(), NOW);
    assert_eq!(
        turn.outcome(),
        Outcome::Spoken {
            event: BID,
            speech: Speech {
                tick: 21600,
                fact: 91,
                author: 0,
                targets: Some(2),
                act: Act::Request,
                tone: Tone::Warm,
                topic: Topic::Thing(3),
                intensity: 5000,
                volume: Volume::Whisper,
                object: Some(Object::Help),
            }
        }
    );
    assert_eq!((turn.person(0), turn.person(1)), (Some(17), Some(0)));
    assert_eq!(turn.resume(17), None);
}

fn heard(turn: &Encounter, id: u32, tone: Tone, signal: Signal) -> Perception {
    let view = turn.witness(id).unwrap();
    assert_eq!(
        view.hearing,
        Hearing::Direct {
            tick: 21600,
            fact: 91,
            tone: Some(tone)
        }
    );
    let copy = view.perception.unwrap();
    assert_eq!(
        (copy.recipient, copy.source, copy.subject),
        (id, Some(17), 3)
    );
    assert_eq!((copy.id, copy.at, copy.signal), (BID, NOW, signal));
    copy
}

fn unheard(turn: &Encounter) {
    let fragment = Witness {
        hearing: Hearing::Fragment {
            tick: 21600,
            fact: 91,
        },
        perception: None,
    };
    let absent = Witness {
        hearing: Hearing::Absent,
        perception: None,
    };
    assert_eq!(turn.witness(7), Some(fragment));
    assert_eq!(turn.witness(21), Some(absent));
    assert_eq!(turn.witness(99), Some(absent));
    assert_eq!(turn.witness(999), None);
}

impl Probe<'_> {
    fn turn(&self, tick: &Tick, fact: u32, cast: &[Participant<'_>]) -> Encounter {
        let meeting = Meeting { fact, ..MEETING };
        self.gpu.encounter(tick, meeting, cast, self.width).unwrap()
    }

    fn competing(&self, tick: &Tick, cast: &[Participant<'_>]) -> Encounter {
        let turn = self.turn(tick, 91, cast);
        assert_whisper(&turn);
        let mut reversed = tick.clone();
        reversed.resolved.reverse();
        assert_eq!(self.turn(&reversed, 91, cast), turn);
        println!(
            "turn width={} event=4294967362 author=17 target=0 act=Request tone=Warm volume=Whisper permuted=true",
            self.width
        );
        turn
    }

    fn memory(&self, turn: &Encounter, people: &[Resident], clock: &Clock) {
        let copies = [
            heard(turn, 0, Tone::Warm, Signal::Surprise),
            heard(turn, 9, Tone::Aggressive, Signal::Threat),
            heard(turn, 8, Tone::Aggressive, Signal::Threat),
        ];
        unheard(turn);
        let updated = self.advance(people, clock, &copies);
        for i in 1..=3 {
            assert_eq!(updated[i].memories().last(), Some(&copies[i - 1]));
        }
        for i in [0, 4, 5, 6] {
            assert_eq!(updated[i].memories(), people[i].memories());
        }
        println!(
            "hearing width={} calm=Warm fear=Aggressive distrust=Aggressive fragment=7 far=21 away=99 private_copies=3",
            self.width
        );
    }

    fn public(&self, clock: &Clock, cast: &[Participant<'_>]) {
        // Alternate allocation with equal bids. The lower global ID has slot 1.
        let tick = self.next(clock, vec![bid(70, 17, 2), bid(71, 0, 2)]);
        let turn = self.turn(&tick, 92, cast);
        let Outcome::Spoken { event, speech } = turn.outcome() else {
            panic!("expected inquiry")
        };
        assert_eq!((event, speech.author, speech.targets), (71, 1, None));
        assert_eq!((speech.act, speech.tone), (Act::Ask, Tone::Neutral));
        assert_eq!((speech.volume, speech.object), (Volume::Normal, None));
        assert_eq!(
            turn.witness(17).unwrap().perception.unwrap().source,
            Some(0)
        );
        println!(
            "public width={} tie=0 slot=1 act=Ask tone=Neutral volume=Normal source=Some(0)",
            self.width
        );
    }

    fn interrupt(&self, clock: &Clock, cast: &[Participant<'_>]) {
        let stop = Event {
            phase: 8,
            ..bid(73, 0, 0)
        };
        let tick = self.next(clock, vec![bid(72, 17, 99), stop]);
        let interrupted = self.turn(&tick, 93, cast);
        assert_eq!(interrupted.outcome(), Outcome::Interrupted { event: 73 });
        for member in cast {
            let id = member.person.id();
            assert_eq!(interrupted.resume(id), Some(member.plan.intent()));
            assert_eq!(
                interrupted.witness(id),
                Some(Witness {
                    hearing: Hearing::Absent,
                    perception: None
                })
            );
        }
        let quiet = self.next(&tick.clock, vec![]);
        assert_eq!(self.turn(&quiet, 94, cast).outcome(), Outcome::Quiet);
        println!(
            "interrupt width={} event=73 resumed=7 speech=none copies=0 idle=Quiet",
            self.width
        );
    }

    fn controls(&self, tick: &Tick, cast: &[Participant<'_>], other: &[Resident]) {
        let invalid = Meeting {
            interrupt_phase: 7,
            ..MEETING
        };
        assert_eq!(
            self.gpu.encounter(tick, invalid, cast, self.width),
            Err(EncounterError::Refused(Refusal::Conflict))
        );
        assert_eq!(other[0].body().hunger, cast[0].plan.hunger());
        assert!(other[0].memories().is_empty());
        assert_eq!(other[1].body().hunger.points, 0);
        let stranger = Participant {
            person: &other[0],
            ..cast[0]
        };
        let full = Participant {
            person: &other[1],
            ..cast[0]
        };
        let oversized = [cast[0]; 9];
        let wrong = Participant {
            person: cast[1].person,
            ..cast[0]
        };
        for bad in [&oversized[..], &[wrong], &[stranger], &[full]] {
            assert_eq!(
                self.gpu.encounter(tick, MEETING, bad, self.width),
                Err(EncounterError::Transport(Error::Shape))
            );
        }
    }

    fn check(&self) -> Encounter {
        let (tick, snapshots) = self.open();
        let (people, other) = snapshots.split_at(7);
        let plans = self.plans(people);
        let position = [10, 11, 9, 10, 12, 13, 10];
        let cast: Vec<_> = people
            .iter()
            .zip(&plans)
            .zip(position)
            .map(|((person, plan), position)| Participant {
                person,
                plan,
                position,
            })
            .collect();
        let first = self.competing(&tick, &cast);
        self.memory(&first, people, &tick.clock);
        self.public(&tick.clock, &cast);
        self.interrupt(&tick.clock, &cast);
        self.controls(&tick, &cast, other);
        batch::check(self.gpu, self.width);
        first
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut reference = None;
    for width in [64, 128, 256] {
        let turn = Probe { gpu: &gpu, width }.check();
        assert_eq!(reference.get_or_insert_with(|| turn.clone()), &turn);
    }
}
