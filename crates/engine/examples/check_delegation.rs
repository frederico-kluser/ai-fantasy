//! FUT-13. A paid portion, an independent hold and a physical walk.
use hermeneutic_core::{
    LocalGpu, Refusal,
    appraisal::Mind,
    clock::{Clock, Event},
    delegation::{Control, Filter, Finding, Lock, Origin, Reason, Session},
    game::{ActionKey, WalkOutcome, WalkReply},
    goals::{
        Alternative, Evidence, Exclusion, Goal, Method, Observed, Outcome, Permit, Reservation,
        Situation, View,
    },
    pickup::{Account, Action, Ledger, Offer, Operation, Stage, Status},
    resident::Need,
    society::SocietyError,
    trade::Terms,
    world_map::{Route, Scenario, WorldMap},
};

const KEY: ActionKey = ActionKey {
    branch: 5,
    revision: 80,
    id: 400,
};
const LOCK: Lock = Lock {
    by: 9,
    place: 1,
    from: 116,
    through: 119,
};
#[path = "check_delegation/input.rs"]
mod input;
use input::{agenda, event, origin};

fn stage(s: &Session<'_>, order: u32) -> Stage {
    s.ledger().receipt(order).unwrap().claim.unwrap().stage
}

fn check(s: &Session<'_>, expected: Stage, points: u32) {
    let ledger = s.ledger();
    assert_eq!(stage(s, 30), expected);
    let actor = ledger.balance(7).unwrap().account;
    assert_eq!(
        (actor.cash, ledger.balance(9).unwrap().account.cash),
        (3, 12)
    );
    assert_eq!((actor.hunger.points, actor.hunger.remainder), (points, 17));
}

fn reply(key: ActionKey, at: u64) -> WalkReply {
    WalkReply {
        key,
        outcome: WalkOutcome::Arrived { at },
    }
}

struct Probe<'a>(&'a LocalGpu, u32);

impl Probe<'_> {
    fn open<'a>(&self, source: Origin<'a>) -> Session<'a> {
        Session::open(self.0, source, self.1).unwrap()
    }

    fn engine(&self, source: Origin<'_>) {
        let src = Origin {
            control: Control::Engine,
            ..source
        };
        let mut direct = self.open(src);
        let mut seen = self.open(src);
        assert_eq!(direct.pending(), None);
        self.filtered(&direct);
        let before = seen.save();
        assert_eq!(seen.observe(self.0, 1, self.1).unwrap().person, None);
        assert_eq!(seen.save(), before);
        let end = direct.advance(self.0, 500, Filter::None, self.1).unwrap();
        assert_eq!(
            (end.reason, end.at, end.cursor),
            (Reason::Resolved, 119, 12)
        );
        assert_eq!(
            seen.advance(self.0, 500, Filter::None, self.1).unwrap(),
            end
        );
        assert_eq!(seen.observe(self.0, 1, self.1).unwrap().person, Some(7));
        assert_eq!(seen.next_draw(), direct.next_draw());
        assert_eq!(seen.resolutions(), direct.resolutions());
        assert_eq!(seen.save(), direct.save());
        assert_eq!(seen.clock(), direct.clock());
        assert_eq!(seen.ledger(), direct.ledger());
        assert_eq!(seen.receipt(), direct.receipt());
        check(&direct, Stage::Taken, 8000);
        self.eat(direct);
    }

    fn filtered(&self, source: &Session<'_>) {
        let mut direct = source.clone();
        let mut seen = source.clone();
        assert_eq!(seen.observe(self.0, 3, self.1).unwrap().person, Some(7));
        let err = Err(SocietyError::Refused(Refusal::Denied));
        assert_eq!(seen.reply(self.0, reply(KEY, 119), self.1), err);
        let first = direct.advance(self.0, 500, Filter::First, self.1).unwrap();
        assert_eq!(
            (first.reason, first.at, first.cursor),
            (Reason::Condition, 112, 10)
        );
        assert_eq!(
            seen.advance(self.0, 500, Filter::First, self.1).unwrap(),
            first
        );
        assert_eq!(seen, direct);
    }

    fn eat(&self, mut direct: Session<'_>) {
        let eaten = direct.follow(self.0, self.1).unwrap();
        assert_eq!(
            (eaten.id, eaten.status, eaten.at),
            (41, Status::Applied, 120)
        );
        check(&direct, Stage::Eaten, 6800);
        assert_eq!(direct.ledger().lot().consumed, 1);
        assert!(direct.follow(self.0, self.1).is_err());
        println!(
            "engine width={} arrived=119 observer=equal cursor=12 consumed=1 hunger=6800+17",
            self.1
        );
    }

    fn pause<'a>(&self, source: Origin<'a>) -> Session<'a> {
        let mut s = self.open(source);
        let p = s.pending().unwrap();
        assert_eq!((p.key(), p.actor(), p.destination()), (KEY, 7, 1));
        assert_eq!((p.departure(), p.expected_arrival()), (111, 119));
        let cut = s.advance(self.0, 999, Filter::Actor(5), self.1).unwrap();
        assert_eq!(
            (cut.reason, cut.at, cut.cursor),
            (Reason::Condition, 115, 11)
        );
        assert_eq!((cut.revision, cut.pending), (81, Some(p)));
        let wait = s.advance(self.0, 999, Filter::None, self.1).unwrap();
        assert_eq!(
            (wait.reason, wait.at, wait.revision),
            (Reason::Awaiting, 119, 82)
        );
        assert_eq!((s.clock().now, wait.cursor, wait.queued), (118, 11, 2));
        let bytes = s.save();
        assert_eq!(s.observe(self.0, 3, self.1).unwrap().person, None);
        assert_eq!(s.advance(self.0, 999, Filter::None, self.1).unwrap(), wait);
        assert_eq!(s.save(), bytes);
        let restored = Session::reopen(self.0, source, &bytes, self.1).unwrap();
        assert_eq!(restored.save(), bytes);
        assert_eq!(restored.pending(), Some(p));
        restored
    }

    fn blocked(&self, source: Origin<'_>) {
        let mut s = self.pause(source);
        let hit = WalkReply {
            key: KEY,
            outcome: WalkOutcome::Blocked { at: 119 },
        };
        let result = s.reply(self.0, hit, self.1).unwrap();
        assert_eq!((result.finding, result.place), (Finding::Obstacle, 3));
        assert_eq!(result.next.due, 120);
        assert_eq!(
            s.review().unwrap().assessments()[0].result,
            Err(Exclusion::Access)
        );
        check(&s, Stage::Blocked, 8000);
        let saved = s.save();
        assert_eq!(s.reply(self.0, hit, self.1).unwrap(), result);
        assert_eq!(
            s.reply(self.0, reply(KEY, 119), self.1),
            Err(SocietyError::Refused(Refusal::Conflict))
        );
        assert_eq!(s.save(), saved);
        self.retry(source, s, hit, result);
    }

    fn retry(
        &self,
        source: Origin<'_>,
        mut s: Session<'_>,
        hit: WalkReply,
        result: hermeneutic_core::delegation::Receipt,
    ) {
        let retry = s.follow(self.0, self.1).unwrap();
        assert_eq!(
            (retry.id, retry.status, retry.at),
            (41, Status::Applied, 120)
        );
        check(&s, Stage::Paid, 8000);
        assert_eq!(s.ledger().lot().custody, 1);
        assert_eq!(s.resumed().unwrap().history().len(), 1);
        assert_eq!(s.resumed().unwrap().situation().place, 3);
        assert_eq!(s.resumed().unwrap().situation().at, 120);
        assert_eq!(
            s.ledger()
                .receipt(30)
                .unwrap()
                .claim
                .unwrap()
                .pending
                .unwrap()
                .due,
            121
        );
        let mut done = Session::reopen(self.0, source, &s.save(), self.1).unwrap();
        assert_eq!(done.reply(self.0, hit, self.1).unwrap(), result);
        assert_eq!(done.save(), s.save());
        assert_eq!(done.ledger().receipts().len(), 5);
        println!(
            "blocked width={} condition=115 barrier=119 repeat=same retry=120 custody=1 hunger=8000+17",
            self.1
        );
    }

    fn branches(&self, source: Origin<'_>) {
        let mut a = self.open(source);
        let mut b = a.fork(self.0, 8, self.1).unwrap();
        let child = b.pending().unwrap().key();
        assert_eq!(
            child,
            ActionKey {
                branch: 8,
                revision: 81,
                ..KEY
            }
        );
        assert_eq!(b.parent(), Some(KEY));
        self.cross(&mut a, &mut b, child);
        assert_eq!(
            Session::reopen(self.0, source, &b.save(), self.1).unwrap(),
            b
        );
        b.lock(self.0, LOCK, self.1).unwrap();
        let door = b.reply(self.0, reply(child, 119), self.1).unwrap();
        assert_eq!((door.finding, door.place), (Finding::Door, 1));
        assert_eq!(door.report.key, child);
        check(&b, Stage::Blocked, 8000);
        let free = a.reply(self.0, reply(KEY, 119), self.1).unwrap();
        assert_eq!(free.finding, Finding::Collected);
        check(&a, Stage::Taken, 8000);
        println!(
            "branches width={} original=5:80:400 child=8:81:400 crossed=rejected left=taken right=door",
            self.1
        );
    }

    fn cross(&self, a: &mut Session<'_>, b: &mut Session<'_>, child: ActionKey) {
        let prior = a.save();
        let forked = b.save();
        let conflict = Err(SocietyError::Refused(Refusal::Conflict));
        assert_eq!(b.reply(self.0, reply(KEY, 119), self.1), conflict);
        assert_eq!(a.reply(self.0, reply(child, 119), self.1), conflict);
        assert_eq!(
            a.reply(
                self.0,
                reply(
                    ActionKey {
                        revision: 81,
                        ..KEY
                    },
                    119
                ),
                self.1
            ),
            conflict
        );
        assert_eq!(a.save(), prior);
        assert_eq!(b.save(), forked);
    }

    fn delays(&self, source: Origin<'_>) {
        let mut s = self.open(source);
        let before = s.save();
        assert!(s.lock(self.0, Lock { by: 7, ..LOCK }, self.1).is_err());
        assert!(s.lock(self.0, Lock { place: 3, ..LOCK }, self.1).is_err());
        assert!(s.lock(self.0, Lock { from: 120, ..LOCK }, self.1).is_err());
        assert_eq!(s.save(), before);
        s.lock(self.0, LOCK, self.1).unwrap();
        let mut exact = s.clone();
        let ok = exact.reply(self.0, reply(KEY, 123), self.1).unwrap();
        assert_eq!(ok.finding, Finding::Collected);
        let late = s.reply(self.0, reply(KEY, 130), self.1).unwrap();
        assert_eq!(late.finding, Finding::Expired);
        assert_eq!(s.clock().cursor, 13);
        assert_eq!(s.resolutions()[2].event.id, 102);
        assert_eq!(s.resolutions()[3].event.id, KEY.id);
        assert_eq!(stage(&s, 31), Stage::Expired);
        assert_eq!(
            s.ledger().receipt(31).unwrap().claim.unwrap().changed_at,
            121
        );
        assert_eq!(s.ledger().balance(8).unwrap().frozen, 0);
        check(&s, Stage::Blocked, 8000);
        println!(
            "late width={} through=123 expired=121 returned=130 cursor=13 custody=1",
            self.1
        );
    }

    fn opening(&self, source: Origin<'_>) {
        let foreign = Reservation {
            actor: 8,
            ..source.pass.unwrap()
        };
        let bad = Origin {
            pass: Some(foreign),
            ..source
        };
        assert_eq!(
            Session::open(self.0, bad, self.1),
            Err(SocietyError::Refused(Refusal::Denied))
        );
        let duplicate = Origin {
            operation: 32,
            ..source
        };
        assert_eq!(
            Session::open(self.0, duplicate, self.1),
            Err(SocietyError::Refused(Refusal::Duplicate))
        );
        self.closed_door(source);
    }

    fn closed_door(&self, source: Origin<'_>) {
        let mut clock = agenda();
        clock.events.push(Event {
            phase: 5,
            resource: 10,
            ..event(120, 8, 119)
        });
        let mut s = self.open(Origin {
            clock: &clock,
            ..source
        });
        let early = reply(KEY, 118);
        assert_eq!(
            s.reply(self.0, early, self.1),
            Err(SocietyError::Refused(Refusal::Time))
        );
        let door = WalkReply {
            key: KEY,
            outcome: WalkOutcome::DoorLocked { at: 119 },
        };
        assert_eq!(
            s.reply(self.0, door, self.1).unwrap().finding,
            Finding::Door
        );
        check(&s, Stage::Blocked, 8000);
        assert_eq!(s.resolutions()[2].event.resource, 0);
        assert_eq!(s.resolutions()[3].event.id, 120);
        assert!(s.resolutions()[3].granted);
    }

    fn conflict(&self, source: Origin<'_>) {
        let mut clock = agenda();
        clock.events.push(Event {
            phase: 5,
            resource: 10,
            priority: 1,
            ..event(120, 8, 119)
        });
        let mut s = self.open(Origin {
            clock: &clock,
            ..source
        });
        let result = s.reply(self.0, reply(KEY, 119), self.1).unwrap();
        assert_eq!(result.finding, Finding::Contested);
        let mut s = self.open(source);
        let cut = s.advance(self.0, 117, Filter::Event(102), self.1).unwrap();
        assert_eq!(cut.reason, Reason::Horizon);
        let before = s.save();
        let back = WalkReply {
            key: KEY,
            outcome: WalkOutcome::Blocked { at: 116 },
        };
        assert_eq!(
            s.reply(self.0, back, self.1),
            Err(SocietyError::Refused(Refusal::Time))
        );
        assert_eq!(s.save(), before);
        let mut corrupt = before.clone();
        corrupt[7] ^= 1;
        assert!(Session::reopen(self.0, source, &corrupt, self.1).is_err());
        let other = Origin {
            control: Control::Engine,
            ..source
        };
        assert!(Session::reopen(self.0, other, &before, self.1).is_err());
    }
}

fn main() {
    let worker = std::env::args_os().nth(1).expect("hc-guard");
    let gpu = LocalGpu::open(worker, "kernels/probe/reviewed").unwrap();
    for width in [64, 128, 256] {
        let p = Probe(&gpu, width);
        let ledger = p.paid();
        let clock = agenda();
        let source = origin(&ledger, &clock);
        p.engine(source);
        p.blocked(source);
        p.branches(source);
        p.delays(source);
        p.conflict(source);
        p.opening(source);
    }
}
