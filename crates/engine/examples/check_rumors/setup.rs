//! Frozen opportunities, with the attention slot and hearing resolved by FUT-10.
use super::*;
use hermeneutic_core::{
    listeners::{Acoustics, Presence},
    pickup::{Account, Ledger, Offer},
    resident::Need,
    staging::{Capture, Input, Scope},
    turns::{Conversation, Intention, SceneV1, Will},
    world_map::{Scenario, WorldMap},
};

pub(super) const A: u32 = 1;
pub(super) const B: u32 = 2;
pub(super) const C: u32 = 3;
pub(super) const D: u32 = 4;
pub(super) const ANA: u32 = 7;
pub(super) const LISTEN: Reception = Reception {
    trust: 6000,
    target: None,
};
pub(super) const EDIT: Reception = Reception {
    trust: 6000,
    target: Some(1),
};

pub(super) fn event(version: Version) -> Observation {
    Observation {
        at: 100,
        fact: 50,
        occurrence: Some(40),
        version,
        fidelity: 10_000,
    }
}

fn presence(cast: [u32; 5], away: bool) -> [Presence; 5] {
    let mut crowd = cast.map(|person| Presence {
        person,
        place: 1,
        position: 1,
        attentive: true,
    });
    if away {
        crowd[2].position = 100;
    }
    crowd
}
fn acoustics(crowd: &[Presence]) -> Acoustics<'_> {
    let map = WorldMap::import(
        &[1],
        &[],
        &[],
        Scenario {
            population: 10,
            crisis: false,
        },
    )
    .unwrap();
    Acoustics {
        map,
        people: crowd,
        barriers: &[],
        noise: 0,
    }
}
impl Run<'_> {
    pub(super) fn person(&self, id: u32) -> Rumors {
        let address = Address {
            observer: id,
            evaluated: ANA,
            proposition: 0x4_0000_0001,
        };
        Rumors::open(self.0, address, B, -2000, self.1).unwrap()
    }
    pub(super) fn witness(&self, id: u32, version: Version) -> Rumors {
        let mut diary = self.person(id);
        assert_eq!(diary.observe(self.0, event(version), self.1).unwrap(), 1);
        diary
    }
    pub(super) fn turn(&self, author: u32, at: u32, away: bool) -> Capture {
        let cast = [A, B, C, D, ANA];
        let clock = SceneV1 {
            id: at,
            origin: at,
            step: 1,
            tick: 0,
            fact: 1,
            seed: 11,
        };
        let mut scene = Conversation::open(self.0, clock, &cast, self.1).unwrap();
        let crowd = presence(cast, away);
        let room = acoustics(&crowd);
        let mut wills = cast.map(Will::idle);
        let slot = cast.iter().position(|&id| id == author).unwrap();
        wills[slot].intent = Intention::Tell {
            listener: None,
            about: ANA,
        };
        wills[slot].urgency = 7200;
        let input = Input {
            scope: Scope {
                branch: 1,
                revision: at.into(),
            },
            scene: room,
            wills: &wills,
        };
        let turn = Capture::advance(self.0, &mut scene, input, self.1).unwrap();
        assert_eq!(
            (turn.turn().speaker, turn.turn().act),
            (Some(author), Act::Tell)
        );
        turn
    }
    pub(super) fn say(&self, owner: &Rumors, at: u32, style: Style) -> Report {
        let turn = self.turn(owner.address().observer, at, false);
        Report::speak(self.0, &turn, owner.memory(1).unwrap(), style, self.1).unwrap()
    }
    pub(super) fn hear(&self, who: &mut Rumors, report: &Report, how: Reception) -> u32 {
        who.hear(self.0, report, how, self.1).unwrap()
    }
    pub(super) fn book(&self) -> Ledger {
        let offer = Offer {
            id: 10,
            revision: 3,
            place: 1,
            price: 5,
            opens: 10,
            closes: 700,
            stock: 1,
            seller: B,
        };
        let people = [B, ANA].map(|actor| Account {
            actor,
            cash: 10,
            hunger: Need {
                points: 8000,
                remainder: 17,
            },
        });
        Ledger::open(self.0, offer, &people, self.1).unwrap()
    }
}
