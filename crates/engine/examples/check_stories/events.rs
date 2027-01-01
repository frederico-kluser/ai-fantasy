//! Confirmed employment and disclosure, two reports and an actual credit request.
use super::*;
use hermeneutic_core::{
    biography::{Change, Fact, Kind as Activity, Notice},
    clock::{Clock, Event},
    journal::Command,
    listeners::{Acoustics, Presence},
    loans::Address,
    production::{Worker, Workshop},
    routines::{Horizon, Households, Period, Profile},
    rumors::{Observation, Reception, Report, Style},
    staging::{Capture, Input, Scope},
    stories::Opportunity,
    turns::{Conversation, Intention, Proposal, SceneV1, Will},
    world_map::{Building, FoodSupply, Scenario, WorldMap},
};

const CAST: [u32; 4] = [7, 9, 1, 3];
const SCENARIO: Scenario = Scenario {
    population: 10,
    crisis: false,
};
const fn present(person: u32) -> Presence {
    Presence {
        person,
        place: 1,
        position: 1,
        attentive: true,
    }
}
pub(super) fn map() -> WorldMap<'static> {
    WorldMap::import(
        &[1],
        &[Building {
            id: 2,
            place: 1,
            capacity: 10,
        }],
        &[],
        SCENARIO,
    )
    .unwrap()
}
pub(super) fn room() -> Acoustics<'static> {
    const PEOPLE: [Presence; 4] = [present(7), present(9), present(1), present(3)];
    Acoustics {
        map: map(),
        people: &PEOPLE,
        barriers: &[],
        noise: 0,
    }
}
fn scene(at: u32) -> SceneV1 {
    SceneV1 {
        id: at,
        origin: at,
        step: 1,
        tick: 0,
        fact: 1,
        seed: 11,
    }
}
fn slot<'a>(at: u32, wills: &'a [Will<'a>]) -> Input<'a> {
    let scope = Scope {
        branch: 1,
        revision: u64::from(at),
    };
    Input {
        scene: room(),
        scope,
        wills,
    }
}

fn hire(job: bool, partial: Notice) -> Change {
    let event = Event {
        id: 12,
        actor: 7,
        phase: 1,
        resource: 0,
        priority: 1,
        start: 20,
        due: 20,
    };
    let command = Command {
        until: 20,
        events: vec![event],
    };
    let hire = Fact {
        event: 12,
        actor: 7,
        target: Some(8),
        kind: Activity::Hire,
        organization: Some(55),
        amount: Some(20),
        place: 1,
        until: 600,
        cause: None,
    };
    let facts = if job { vec![hire] } else { vec![] };
    let notices = if job { vec![partial] } else { vec![] };
    Change {
        command,
        facts,
        notices,
    }
}

impl Run<'_> {
    pub(super) fn homes(&self) -> Households<'static> {
        let food = FoodSupply {
            place: 1,
            portions: 14,
        };
        Households::form(
            self.0,
            map(),
            Horizon {
                food,
                from: 0,
                until: 800,
            },
            self.1,
        )
        .unwrap()
    }
    pub(super) fn job(&self) -> Routine<'static> {
        let homes = self.homes();
        let food = FoodSupply {
            portions: homes.occupation().remaining,
            ..homes.horizon().food
        };
        let station = Workshop {
            revision: 0,
            closed_at: 0,
            food,
            inputs: 10,
            cash: 5,
        };
        let period = Period {
            from: 20,
            until: 600,
        };
        let profile = Profile {
            worker: Worker { id: 7, cash: 5 },
            residence: period,
            employer: 8,
            employment: period,
            station,
            ties: vec![],
            purchase: None,
        };
        Routine::start(self.0, &homes, profile, 91, self.1).unwrap()
    }
    pub(super) fn history(&self, job: bool) -> Book {
        let clock = Clock {
            seed: 91,
            now: 0,
            cursor: 0,
            events: vec![],
        };
        let mut b = Book::start(self.0, clock, 1, self.1).unwrap();
        let partial = Notice {
            event: 12,
            reader: 9,
            fields: Notice::ACTOR,
            fidelity: 9000,
            direct: true,
        };
        b.advance(self.0, hire(job, partial), self.1).unwrap();
        let command = Command {
            until: 500,
            events: vec![],
        };
        let disclosed = Notice {
            fields: Notice::TARGET,
            direct: false,
            ..partial
        };
        let notices = if job { vec![disclosed] } else { vec![] };
        b.advance(
            self.0,
            Change {
                command,
                facts: vec![],
                notices,
            },
            self.1,
        )
        .unwrap();
        b
    }
    pub(super) fn ask(&self, at: u32, due: u32) -> (Conversation, Capture) {
        let cast = [7, 9];
        let mut c = Conversation::open(self.0, scene(at), &cast, self.1).unwrap();
        let proposal = Proposal {
            account: 7,
            good: 10,
            quantity: 1,
            amount: 5,
            due,
        };
        let mut wills = cast.map(Will::idle);
        wills[0].intent = Intention::Request {
            creditor: 9,
            proposal,
        };
        wills[0].urgency = 7200;
        let request = Capture::advance(self.0, &mut c, slot(at, &wills), self.1).unwrap();
        (c, request)
    }
    fn tell(&self, key: Address, at: u32, version: Version, fact: u64) -> Report {
        let mut source = Rumors::open(self.0, key, 9, -2000, self.1).unwrap();
        let event = Observation {
            at: 301,
            fact,
            occurrence: Some(key.proposition),
            version,
            fidelity: 10000,
        };
        source.observe(self.0, event, self.1).unwrap();
        let mut c = Conversation::open(self.0, scene(at), &CAST, self.1).unwrap();
        let mut wills = CAST.map(Will::idle);
        let author = wills.iter_mut().find(|w| w.person == key.observer).unwrap();
        author.intent = Intention::Tell {
            about: 7,
            listener: Some(9),
        };
        author.urgency = 7200;
        let capture = Capture::advance(self.0, &mut c, slot(at, &wills), self.1).unwrap();
        Report::speak(
            self.0,
            &capture,
            source.memory(1).unwrap(),
            Style::Quote,
            self.1,
        )
        .unwrap()
    }
    fn decision(&self, news: &Rumors) -> Reply {
        let (mut c, request) = self.ask(320, 700);
        let mut wills = [7, 9].map(Will::idle);
        wills[1].resources = 10;
        let input = slot(322, &wills);
        let opportunity = Opportunity {
            input,
            slot: 1,
            request: &request,
            news,
        };
        Reply::answer(self.0, &mut c, opportunity, self.1).unwrap()
    }
    pub(super) fn later(&self, news: &Rumors) {
        let day = 7 * 86400 + 330;
        let (mut c, request) = self.ask(day, day + 700);
        let mut wills = [7, 9].map(Will::idle);
        wills[1].resources = 10;
        let turn = |slot_index| Opportunity {
            input: slot(day + 2, &wills),
            slot: slot_index,
            request: &request,
            news,
        };
        let before = c.save();
        assert_eq!(
            Reply::answer(self.0, &mut c, turn(0), self.1).err(),
            Some(Error::Scope)
        );
        assert_eq!(before, c.save());
        let reply = Reply::answer(self.0, &mut c, turn(1), self.1).unwrap();
        assert_eq!(reply.capture().turn().act, Act::Ask);
        assert_eq!(reply.turn().in_reply_to, Some(request.turn().id));
    }
    pub(super) fn discussion(&self, proposition: u64) -> (Rumors, Reply) {
        let key = Address {
            observer: 9,
            evaluated: 7,
            proposition,
        };
        let how = Reception {
            target: None,
            trust: 6000,
        };
        let mut news = Rumors::open(self.0, key, 9, -2000, self.1).unwrap();
        let left = self.tell(Address { observer: 1, ..key }, 310, Version::Missed, 60);
        news.hear(self.0, &left, how, self.1).unwrap();
        let decision = self.decision(&news);
        let right = self.tell(Address { observer: 3, ..key }, 330, Version::Kept, 61);
        news.hear(self.0, &right, how, self.1).unwrap();
        assert_eq!(news.state().accepted, None);
        (news, decision)
    }
}
