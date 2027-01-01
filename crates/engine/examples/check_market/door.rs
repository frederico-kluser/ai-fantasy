//! Reopen the same interruption on two branches of the physical action.
use super::{
    BUYER, Chronicle, DELIVERY, FoodSupply, Game, Intent, MealPlan, NOW, WalkOutcome,
    first_difference, saved,
};
use hermeneutic_core::{
    Refusal,
    game::{ActionKey, WalkError, WalkReply},
    journal::Journal,
    resident::Resident,
    walk::{Pause, WalkFailure, WalkOrigin, WalkSession},
    world_map::RouteError,
};

struct Save {
    world: Vec<u8>,
    supply: FoodSupply,
    key: ActionKey,
    walk: Vec<u8>,
}

// Compare what happened. Branch identifiers are deliberately different.
#[derive(PartialEq, Eq)]
struct Cut {
    journal: Journal,
    person: Resident,
    plan: MealPlan,
    fact: Option<WalkOutcome>,
}

impl From<&WalkSession> for Cut {
    fn from(session: &WalkSession) -> Self {
        Self {
            journal: session.journal().clone(),
            person: session.person().clone(),
            plan: session.plan().clone(),
            fact: session.outcome(),
        }
    }
}

pub(super) struct History {
    cuts: [Cut; 4],
    file: Vec<u8>,
}

fn bytes(session: &WalkSession) -> Vec<u8> {
    let mut data = Vec::new();
    session.save(&mut data).unwrap();
    data
}

fn origin<'a>(world: &'a Chronicle, plan: &'a MealPlan, key: ActionKey) -> WalkOrigin<'a> {
    WalkOrigin {
        key,
        journal: world.journal(),
        person: &world.current().residents()[BUYER],
        plan,
    }
}

impl Game<'_> {
    fn pause(&self, world: &Chronicle, branch: u64) -> (Cut, Cut, Save) {
        let plan = self.refreshed(world, DELIVERY);
        let key = ActionKey {
            branch,
            revision: 15,
            id: 32,
        };
        let mut walk = WalkSession::issue(origin(world, &plan, key)).unwrap();
        let req = walk.request();
        assert_eq!(
            (req.actor(), req.destination(), req.departure()),
            (7, 77, NOW)
        );
        assert_eq!(req.expected_duration(), 30);
        let departure = Cut::from(&walk);
        assert_eq!(
            walk.advance(self.gpu, NOW + 60, NOW + 10, self.width),
            Ok(Pause::Condition)
        );
        assert_eq!(walk.journal().latest().clock.now, NOW + 10);
        assert_eq!(walk.outcome(), None);
        let save = Save {
            world: saved(world),
            supply: DELIVERY,
            key,
            walk: bytes(&walk),
        };
        (departure, Cut::from(&walk), save)
    }

    fn resume(&self, save: &Save) -> WalkSession {
        let mut input = &save.world[..];
        let world = Chronicle::reopen(self.gpu, &mut input, self.width).unwrap();
        assert_eq!(saved(&world), save.world);
        let plan = self.refreshed(&world, save.supply);
        let source = origin(&world, &plan, save.key);
        let walk = WalkSession::reopen(self.gpu, source, &save.walk[..], self.width).unwrap();
        assert_eq!(bytes(&walk), save.walk);
        walk
    }

    pub(super) fn attempt(&self, world: &Chronicle, branch: u64, outcome: WalkOutcome) -> History {
        let (departure, pause, save) = self.pause(world, branch);
        let mut walk = self.resume(&save);
        assert!(Cut::from(&walk) == pause);
        assert_eq!(
            walk.advance(self.gpu, NOW + 60, u64::MAX, self.width),
            Ok(Pause::AwaitingGame)
        );
        let barrier = Cut::from(&walk);
        assert_eq!(barrier.fact, None);
        assert_eq!(barrier.journal.latest().clock.now, NOW + 30);
        assert_eq!(barrier.journal.latest().clock.cursor, 5);
        let reply = WalkReply {
            key: save.key,
            outcome,
        };
        walk.confirm(self.gpu, reply, self.width).unwrap();
        let file = self.check_replies(&mut walk, reply);
        assert_eq!(saved(world), save.world);
        History {
            cuts: [departure, pause, barrier, Cut::from(&walk)],
            file,
        }
    }

    fn check_replies(&self, walk: &mut WalkSession, reply: WalkReply) -> Vec<u8> {
        let snapshot = bytes(walk);
        let plan = walk.plan().clone();
        assert_eq!(walk.confirm(self.gpu, reply, self.width), Ok(&plan));
        assert_eq!(bytes(walk), snapshot);
        let outcome = match reply.outcome {
            WalkOutcome::Arrived { at } => WalkOutcome::DoorLocked { at },
            WalkOutcome::DoorLocked { at } => WalkOutcome::Arrived { at },
            _ => unreachable!(),
        };
        let conflict = WalkReply { outcome, ..reply };
        let reason = WalkFailure::Decision(RouteError::Refused(Refusal::Conflict));
        assert_eq!(walk.confirm(self.gpu, conflict, self.width), Err(reason));
        let mut foreign = reply;
        foreign.key.branch = 3 - reply.key.branch;
        assert_eq!(
            walk.confirm(self.gpu, foreign, self.width),
            Err(WalkFailure::Action(WalkError::WrongBranch))
        );
        assert_eq!(bytes(walk), snapshot);
        snapshot
    }
}

pub(super) fn compare(open: History, locked: History) -> [Vec<u8>; 2] {
    let first = first_difference(&open.cuts, &locked.cuts).unwrap();
    assert_eq!(first, 3);
    let (a, b) = (&open.cuts[first], &locked.cuts[first]);
    let at = a.journal.latest().clock.now;
    assert_eq!(at, NOW + 30);
    assert_eq!(a.fact, Some(WalkOutcome::Arrived { at }));
    assert_eq!(b.fact, Some(WalkOutcome::DoorLocked { at }));
    assert_eq!(a.journal, b.journal);
    assert_eq!(a.person, b.person);
    assert_eq!(a.journal.revision(), 18);
    let tick = a.journal.latest();
    assert_eq!(tick.clock.cursor, 6);
    assert_eq!(
        tick.clock.events,
        open.cuts[0].journal.latest().clock.events
    );
    assert_eq!(tick.resolved.len(), 1);
    assert_eq!(tick.resolved[0].event.id, 32);
    assert!(tick.resolved[0].granted);
    assert_eq!(a.person.body().hunger.points, 10_000);
    assert_eq!(a.person.body().hunger, open.cuts[0].person.body().hunger);
    assert_eq!((a.plan.place(), b.plan.place()), (77, 77));
    assert!(a.plan.has_portion() && b.plan.has_portion());
    assert_eq!((a.plan.locked(), b.plan.locked()), (false, true));
    assert_eq!(
        (a.plan.intent(), b.plan.intent()),
        (Intent::EatAtHome, Intent::SeekFood)
    );
    [open.file, locked.file]
}
