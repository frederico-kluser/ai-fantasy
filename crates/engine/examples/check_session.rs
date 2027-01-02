//! UNI-03. A trusted world owner and a reconnecting game consumer.
use hermeneutic_core::{
    LocalGpu, Refusal,
    appraisal::Mind,
    clock::{Clock, Event},
    delegation::{self, Control, Filter, Origin, Reason},
    game::{
        ActionKey, WalkOutcome, WalkReply,
        session::{
            Audience, Cause, Client, Condition, Cursor, Focus, Kind, MEAL, Message, Service,
            Session,
        },
    },
    goals::{
        Alternative, Evidence, Exclusion, Goal, Method, Observed, Outcome, Permit, Reservation,
        Situation, View,
    },
    pickup::{Account, Action, Ledger, Offer, Operation, Stage},
    resident::Need,
    society::{Program, SocietyError},
    staging::Viewer,
    trade::Terms,
    world_map::{
        Route, Scenario, WorldMap,
        authored::{AuthoredVillage, services::Visit},
    },
};

#[path = "check_services/map.rs"]
mod map;
#[path = "check_session/market.rs"]
mod market;
#[path = "check_delegation/input.rs"]
mod paid;

const KEY: ActionKey = ActionKey {
    branch: 5,
    revision: 80,
    id: 400,
};
const PRESENT: Audience = Audience {
    viewer: Viewer::Presenter,
    focus: Focus {
        player: 3,
        active: Some(1),
    },
};
const REMOTE: Focus = Focus {
    player: 1,
    active: Some(3),
};
const DENIED: SocietyError = SocietyError::Refused(Refusal::Denied);
const CONFLICT: SocietyError = SocietyError::Refused(Refusal::Conflict);

struct Probe<'a>(&'a LocalGpu, u32);

fn departure(client: &Client<'_, '_>) -> Message {
    let first = client.since(None).unwrap().unwrap();
    let n = &first.notice;
    assert_eq!(
        (n.kind, n.actor, n.at, n.place),
        (Kind::Departure, 7, 111, 3)
    );
    let route = n.route.as_ref().unwrap();
    assert_eq!(
        (route.destination, route.duration, route.deadline),
        (1, 8, 119)
    );
    assert_eq!(route.edges, [3]);
    assert_eq!(client.since(Some(first.cursor)), Ok(None));
    first.clone()
}

fn final_event(client: &Client<'_, '_>, cursor: Cursor) -> Message {
    let m = client.since(Some(cursor)).unwrap().unwrap();
    assert_eq!(client.since(Some(m.cursor)), Ok(None));
    assert_eq!((m.notice.actor, m.notice.at), (7, 119));
    assert!(m.notice.route.is_none());
    m.clone()
}

fn arrived(key: ActionKey) -> WalkReply {
    WalkReply {
        key,
        outcome: WalkOutcome::Arrived { at: 119 },
    }
}

impl Probe<'_> {
    fn focus(client: &mut Client<'_, '_>) -> Message {
        assert_eq!(client.now(), 111);
        let c = client.capabilities();
        assert_eq!(c.places, [3, 1]);
        assert!(c.advance && !c.report && c.service.is_none());
        assert_eq!(client.pending(), None);
        let first = departure(client);
        let bad = Focus {
            active: Some(99),
            ..REMOTE
        };
        assert_eq!(
            client.locate(bad),
            Err(SocietyError::Refused(Refusal::Missing))
        );
        assert_eq!(client.focus(), PRESENT.focus);
        client.locate(REMOTE).unwrap();
        first
    }

    fn automatic(&self, src: Origin<'_>) {
        let src = Origin {
            control: Control::Engine,
            ..src
        };
        let mut direct = delegation::Session::open(self.0, src, self.1).unwrap();
        let mut owner = Session::pickup(self.0, src, PRESENT, self.1).unwrap();
        let mut client = owner.connect();
        let first = Self::focus(&mut client);
        let cut = client.advance(500, Condition::Resident).unwrap();
        assert_eq!((cut.at, cut.reason), (112, Reason::Condition));
        assert_eq!(client.since(Some(first.cursor)), Ok(None));
        let done = client.advance(500, Condition::Arrival).unwrap();
        assert_eq!((done.at, done.reason), (119, Reason::Resolved));
        let n = final_event(&client, first.cursor).notice;
        assert_eq!(
            (n.place, n.kind, n.cause),
            (1, Kind::Arrival, Some(Cause::Collected))
        );
        assert_eq!(client.report(arrived(KEY)), Err(DENIED));
        direct
            .advance(self.0, 500, Filter::Actor(7), self.1)
            .unwrap();
        direct.advance(self.0, 500, Filter::None, self.1).unwrap();
        assert_eq!(owner.walk(), Some(&direct));
        self.witness(src, first.cursor);
        println!(
            "walk width={} departure=111 pause=112 arrival=119 focus=equal witness=filtered",
            self.1
        );
    }

    fn witness(&self, src: Origin<'_>, cursor: Cursor) {
        let viewer = Audience {
            viewer: Viewer::Witness(5),
            focus: REMOTE,
        };
        let mut owner = Session::pickup(self.0, src, viewer, self.1).unwrap();
        let mut game = owner.connect();
        assert_eq!(game.since(None), Ok(None));
        assert_eq!(game.since(Some(cursor)), Err(CONFLICT));
        assert_eq!(game.advance(119, Condition::Arrival), Err(DENIED));
        game.locate(Focus {
            player: 1,
            active: None,
        })
        .unwrap();
        owner.advance(500, Condition::Arrival).unwrap();
        let mut game = owner.connect();
        let local = game.since(None).unwrap().unwrap().clone();
        let seen = &local.notice;
        assert_eq!((seen.kind, seen.at, seen.place), (Kind::Arrival, 119, 1));
        assert_eq!((&seen.route, seen.cause), (&None, None));
        game.locate(PRESENT.focus).unwrap();
        assert_eq!(game.since(None), Ok(Some(&local)));
        assert_eq!(game.since(Some(local.cursor)), Ok(None));
        let delegated = Origin {
            control: Control::Delegated,
            ..src
        };
        assert_eq!(
            Session::pickup(self.0, delegated, viewer, self.1).err(),
            Some(DENIED)
        );
    }

    fn delegated(&self, src: Origin<'_>) {
        let mut owner = Session::pickup(self.0, src, PRESENT, self.1).unwrap();
        let first = departure(&owner.connect());
        let mut child = owner.fork(8).unwrap();
        let fresh = departure(&child.connect());
        let child_key = child.connect().pending().unwrap().key();
        assert_eq!(
            child_key,
            ActionKey {
                branch: 8,
                revision: 81,
                ..KEY
            }
        );
        assert_eq!(fresh.notice, first.notice);
        assert_eq!(owner.connect().since(Some(fresh.cursor)), Err(CONFLICT));
        assert_eq!(child.connect().since(Some(first.cursor)), Err(CONFLICT));
        assert_eq!(child.connect().report(arrived(KEY)), Err(CONFLICT));
        assert_eq!(owner.connect().report(arrived(child_key)), Err(CONFLICT));
        let wait = owner.connect().advance(500, Condition::Arrival).unwrap();
        assert_eq!((wait.at, wait.reason), (119, Reason::Awaiting));
        self.reconnect(&mut owner, first.cursor);
        let mut client = child.connect();
        let message = client.report(arrived(child_key)).unwrap().clone();
        assert_eq!(message, final_event(&client, fresh.cursor));
        assert_eq!(message.notice.cause, Some(Cause::Collected));
        assert_eq!(child.walk().unwrap().ledger().lot().carried, 1);
        self.review(&owner);
        println!(
            "resume width={} obstruction=1 replay=same conflict=refused crossed=refused child=arrived",
            self.1
        );
    }

    fn reconnect(&self, owner: &mut Session<'_>, cursor: Cursor) {
        let mut game = owner.connect();
        assert_eq!(game.now(), 119);
        assert_eq!(game.pending().unwrap().key(), KEY);
        assert_eq!(game.since(Some(cursor)), Ok(None));
        let hit = WalkReply {
            key: KEY,
            outcome: WalkOutcome::Blocked { at: 119 },
        };
        let first = game.report(hit).unwrap().clone();
        let mut next = owner.connect();
        assert_eq!(final_event(&next, cursor), first);
        assert_eq!(first.notice.kind, Kind::Stopped);
        assert_eq!(first.notice.cause, Some(Cause::Obstacle));
        assert_eq!(first.notice.place, 3);
        assert_eq!(next.report(hit), Ok(&first));
        assert_eq!(next.report(arrived(KEY)), Err(CONFLICT));
        assert_eq!(next.pending(), None);
        assert_eq!(next.since(Some(first.cursor)), Ok(None));
    }

    fn review(&self, owner: &Session<'_>) {
        let mut walk = owner.walk().unwrap().clone();
        assert_eq!(walk.ledger().receipts().len(), 4);
        assert_eq!(
            walk.ledger().receipt(30).unwrap().claim.unwrap().stage,
            Stage::Blocked
        );
        assert_eq!(
            walk.review().unwrap().assessments()[0].result,
            Err(Exclusion::Access)
        );
        let next = walk.follow(self.0, self.1).unwrap();
        assert_eq!((next.id, next.at), (41, 120));
        assert_eq!(walk.resumed().unwrap().history().len(), 1);
        assert_eq!(walk.ledger().lot().custody, 1);
        assert_eq!(walk.ledger().receipts().len(), 5);
    }

    fn isolated(&self) {
        let row = vec![
            2, 1, 1, 3, 1, 1, 0, 2, 3, 1, 0, 7, 3, 1, 111, 119, 111, 3, 1, 1, 3,
        ];
        let mut rows = vec![row; 5];
        rows[1][5] = 99;
        rows[2][1] = 2;
        rows[3][16] = 110;
        rows[4][3] = 1;
        let result = self.0.society(Program::Session, &rows, self.1).unwrap();
        assert_eq!(
            result,
            [
                Ok(vec![0, 7, 111, 3, 0, 0, 0, 0, 0, 0]),
                Err(Refusal::Missing),
                Err(Refusal::Denied),
                Err(Refusal::Time),
                Ok(vec![])
            ]
        );
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let probe = Probe(&gpu, width);
        let ledger = probe.paid();
        let agenda = paid::agenda();
        let src = paid::origin(&ledger, &agenda);
        let before = ledger.save();
        probe.automatic(src);
        probe.delegated(src);
        assert!(ledger.save() == before);
        probe.service();
        probe.isolated();
        println!(
            "service width={width} hidden=confirmed unknown=refused exit=10 back=34 equal=1 bad_rows=3"
        );
    }
}
