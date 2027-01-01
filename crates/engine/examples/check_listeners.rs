//! Verify a resolved act against independent index and full-scan GPU paths.
use hermeneutic_core::{
    LocalGpu, Refusal,
    listeners::{Acoustics, Audience, Barrier, Draw, Obstacle, Presence, Search, Turn},
    scene::{
        Act, Tone, Topic, Volume,
        dialogue::{Hearing, Speech},
    },
    society::SocietyError,
    world_map::{Route, Scenario, WorldMap},
};

const SPEECH: Speech = Speech {
    fact: 76,
    tick: 24,
    author: 0,
    targets: Some(2),
    act: Act::Tell,
    tone: Tone::Warm,
    topic: Topic::Thing(3),
    intensity: 5000,
    volume: Volume::Normal,
    object: None,
};
const TURN: Turn<'static> = Turn {
    speech: SPEECH,
    cast: &[17, 0],
    seed: 0xfabc_1257_0000_0001,
    search: Search::Indexed,
    page_size: 4,
};
const DIRECT: Hearing = Hearing::Direct {
    tick: 24,
    fact: 76,
    tone: None,
};

fn person(person: u32, position: u32) -> Presence {
    Presence {
        person,
        place: 42,
        position,
        attentive: true,
    }
}

fn scene(people: &[Presence]) -> Acoustics<'_> {
    let roads = &[Route {
        id: 11,
        from: 42,
        to: 9,
        seconds: 1,
    }];
    let scenario = Scenario {
        population: 100,
        crisis: false,
    };
    Acoustics {
        map: WorldMap::import(&[42, 9], &[], roads, scenario).unwrap(),
        people,
        barriers: &[],
        noise: 0,
    }
}

fn equal(a: &Audience, b: &Audience, people: &[Presence]) {
    assert_eq!(a.speech(), b.speech());
    assert_eq!(a.statistics().confirmed, b.statistics().confirmed);
    for member in people {
        let id = member.person;
        assert_eq!(a.witness(id), b.witness(id));
        assert_eq!(a.draw(id), b.draw(id));
        assert_eq!(a.target(id), b.target(id));
    }
}

fn market_people() -> [Presence; 11] {
    [
        person(17, 7),
        person(0, 8),
        person(1, 6),
        person(2, 7),
        person(3, 8),
        person(4, 10),
        person(5, 11),
        person(6, 12),
        person(7, 13),
        person(8, 14),
        person(9, 15),
    ]
}

struct Probe {
    gpu: LocalGpu,
    width: u32,
}

impl Probe {
    fn hear(&self, scene: Acoustics<'_>, turn: Turn<'_>) -> Audience {
        self.gpu.listeners(scene, turn, self.width).unwrap()
    }

    fn compare(&self, scene: Acoustics<'_>, turn: Turn<'_>) -> Audience {
        let indexed = self.hear(scene, turn);
        let scan = Turn {
            search: Search::Exhaustive,
            ..turn
        };
        let reference = self.hear(scene, scan);
        equal(&indexed, &reference, scene.people);
        assert_eq!(
            reference.statistics().examined as usize,
            scene.people.len() - 1
        );
        indexed
    }

    fn sparse(&self) {
        let people = [
            person(0, 8),
            person(17, 7),
            person(42, 15),
            person(99, 16),
            person(5, 80),
            person(6, u32::MAX),
            person(7, u32::MAX - 1),
            Presence {
                place: 9,
                ..person(8, 7)
            },
        ];
        let snapshot = scene(&people);
        let view = self.compare(snapshot, TURN);
        let stats = view.statistics();
        assert_eq!(
            (stats.examined, stats.neighborhoods, stats.pairs),
            (3, 14, 56)
        );
        assert_eq!(view.witness(0), Some(DIRECT));
        assert_eq!(view.witness(42), Some(DIRECT));
        assert_eq!(view.witness(8), Some(Hearing::Absent));
        assert_eq!(
            view.witness(99),
            Some(Hearing::Fragment { fact: 76, tick: 24 })
        );
        assert_eq!(
            view.draw(99),
            Some(Draw {
                attempts: 1,
                word: 1_933_661_086
            })
        );
        let edge = self.compare(
            snapshot,
            Turn {
                cast: &[6, 7],
                ..TURN
            },
        );
        assert_eq!(edge.statistics().examined, 1);
        assert_eq!(edge.witness(7), Some(DIRECT));
        assert_eq!(snapshot.map.routes()[0].seconds, 1);
    }

    fn dense(&self) {
        let people: Vec<_> = (0..101).rev().map(|id| person(id, 0)).collect();
        let view = self.compare(
            scene(&people[1..]),
            Turn {
                page_size: 1,
                ..TURN
            },
        );
        let stats = view.statistics();
        assert_eq!((stats.confirmed, stats.examined, stats.pages), (99, 99, 98));
        assert_eq!((stats.neighborhoods, stats.pairs), (9900, 9900));
        self.refused(scene(&people), TURN, Refusal::Capacity);
    }

    fn barriers(&self, snapshot: Acoustics<'_>) {
        let open = self.compare(snapshot, TURN);
        assert_eq!(open.statistics().confirmed, 10);
        assert_eq!(open.statistics().pages, 3);
        assert_eq!(open.speech(), SPEECH);
        assert_eq!(open.person(1), Some(0));
        assert_eq!(open.person(2), None);
        assert_eq!(open.target(0), Some(true));
        assert_eq!(open.target(1), Some(false));
        self.obstacles(snapshot);
    }

    fn obstacles(&self, snapshot: Acoustics<'_>) {
        let mut obstacle = [Obstacle {
            place: 42,
            position: 9,
            kind: Barrier::ClosedDoor,
        }];
        let closed = self.compare(
            Acoustics {
                barriers: &obstacle,
                ..snapshot
            },
            TURN,
        );
        assert_eq!(closed.statistics().confirmed, 4);
        for id in 4..=9 {
            assert_eq!(closed.witness(id), Some(Hearing::Absent));
            assert_eq!(closed.draw(id), None);
        }
        assert_eq!(closed.witness(0), Some(DIRECT));
        obstacle[0].kind = Barrier::Window;
        let window = self.hear(
            Acoustics {
                barriers: &obstacle,
                ..snapshot
            },
            TURN,
        );
        assert_eq!(window.witness(5), Some(DIRECT));
        assert_ne!(window.witness(6), Some(DIRECT));
        self.shout(snapshot, &mut obstacle);
    }

    fn shout(&self, snapshot: Acoustics<'_>, obstacle: &mut [Obstacle]) {
        obstacle[0].kind = Barrier::Wall;
        let shout = Speech {
            volume: Volume::Shout,
            ..SPEECH
        };
        let loud = self.hear(
            Acoustics {
                barriers: obstacle,
                ..snapshot
            },
            Turn {
                speech: shout,
                ..TURN
            },
        );
        assert_eq!(loud.witness(9), Some(DIRECT));
    }

    fn market(&self) -> Audience {
        let mut people = market_people();
        self.barriers(scene(&people));
        people[2].attentive = false;
        let distracted = self.hear(scene(&people), TURN);
        assert!(distracted.draw(1).is_some());
        assert_ne!(distracted.witness(1), Some(DIRECT));
        let speech = Speech {
            volume: Volume::Whisper,
            ..SPEECH
        };
        let turn = Turn { speech, ..TURN };
        let quiet = self.compare(scene(&people), turn);
        assert_eq!(quiet.speech(), speech);
        assert_eq!(quiet.witness(0), Some(DIRECT));
        assert_eq!(quiet.witness(4), Some(Hearing::Absent));
        assert_eq!(quiet.witness(17), Some(Hearing::Absent));
        assert!(quiet.draw(3).is_some());
        assert_ne!(quiet.witness(3), Some(DIRECT));
        people.reverse();
        let again = self.hear(
            scene(&people),
            Turn {
                page_size: 1,
                ..turn
            },
        );
        assert_eq!((quiet.statistics().pages, again.statistics().pages), (3, 9));
        equal(&quiet, &again, &people);
        quiet
    }

    fn refused(&self, scene: Acoustics<'_>, turn: Turn<'_>, reason: Refusal) {
        let error = self.gpu.listeners(scene, turn, self.width).unwrap_err();
        assert_eq!(error, SocietyError::Refused(reason));
    }

    fn controls(&self) {
        let people = [person(0, 8), person(17, 7), person(17, 9)];
        self.refused(scene(&people), TURN, Refusal::Duplicate);
        let unknown = [
            person(0, 8),
            Presence {
                place: 404,
                ..person(17, 7)
            },
        ];
        self.refused(scene(&unknown), TURN, Refusal::Missing);
        let snapshot = scene(&people[..2]);
        let speech = Speech {
            targets: Some(4),
            ..SPEECH
        };
        self.refused(snapshot, Turn { speech, ..TURN }, Refusal::Invalid);
        self.refused(
            snapshot,
            Turn {
                page_size: 0,
                ..TURN
            },
            Refusal::Range,
        );
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kernels/probe/reviewed");
    let gpu = LocalGpu::open(worker, root).unwrap();
    let mut probe = Probe { gpu, width: 64 };
    let mut previous: Option<Audience> = None;
    for width in [64, 128, 256] {
        probe.width = width;
        probe.sparse();
        probe.dense();
        let view = probe.market();
        probe.controls();
        if let Some(old) = &previous {
            for id in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 17] {
                assert_eq!(view.witness(id), old.witness(id));
                assert_eq!(view.draw(id), old.draw(id));
            }
        }
        previous = Some(view);
        println!(
            "FUT-03 width={width} sparse=14/56 dense=9900/9900 open=10 closed=4 witnesses=9 pages=3/9 fact=76"
        );
    }
}
