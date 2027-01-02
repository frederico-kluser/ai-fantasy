//! Only compare confirmed evidence. Never emit private bytes in diagnostics.
use super::*;
use hermeneutic_core::{
    pickup::Entry,
    recall::{CueV1, Topic},
};

const CONFLICT: world::Error = world::Error::Device(SocietyError::Refused(Refusal::Conflict));

fn package(parts: [&[u8]; 3]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for part in parts {
        assert!(part.len() <= world::LIMIT);
        bytes.extend((part.len() as u32).to_le_bytes());
        bytes.extend(part);
    }
    bytes
}

fn report(world: &World<'_>, outcome: WalkOutcome) -> WalkReply {
    WalkReply {
        key: world.pending().unwrap().key(),
        outcome,
    }
}

fn exercise(world: &mut World<'_>, reply: WalkReply, other: WalkReply, cause: Cause) {
    let cut = world.save().unwrap();
    let key = reply.key;
    let stale = ActionKey {
        revision: key.revision - 1,
        ..key
    };
    let foreign = ActionKey {
        id: key.id + 1,
        ..key
    };
    for key in [other.key, stale, foreign] {
        assert_eq!(
            world.answer(WalkReply { key, ..reply }).err(),
            Some(CONFLICT)
        );
    }
    assert!(world.save().unwrap() == cut);
    let cursor = world.since(None).unwrap().unwrap().cursor;
    let message = world.answer(reply).unwrap();
    assert_eq!(message.notice.cause, Some(cause));
    assert!(world.since(Some(cursor)).unwrap().as_ref() == Some(&message));
    assert!(world.since(Some(message.cursor)).unwrap().is_none());
    assert!(world.pending().is_none());
    let answered = world.save().unwrap();
    assert!(world.answer(reply).unwrap() == message);
    assert_eq!(
        world.answer(WalkReply { key, ..other }).err(),
        Some(CONFLICT)
    );
    assert!(world.save().unwrap() == answered);
}

fn identical(root: &mut World<'_>, a: &mut World<'_>, b: &mut World<'_>) {
    let first = root.since(None).unwrap().unwrap();
    assert!(first.notice.route.is_some());
    assert_eq!(a.since(Some(first.cursor)).err(), Some(CONFLICT));
    assert!(a.since(None).unwrap().unwrap().notice == first.notice);
    assert!(b.since(None).unwrap().unwrap().notice == first.notice);
    let (left, right) = (a.walk(), b.walk());
    assert_eq!(left.parent(), Some(KEY));
    assert_eq!(left.parent(), right.parent());
    assert!(left.ledger() == right.ledger());
    assert!(left.clock() == right.clock());
    assert!(left.next_draw() == right.next_draw());
    assert_eq!(left.revision(), right.revision());
    let x = a.pending().unwrap();
    let y = b.pending().unwrap();
    assert_eq!(x.actor(), y.actor());
    assert_eq!(x.destination(), y.destination());
    assert_eq!(x.departure(), y.departure());
    assert_eq!(x.expected_arrival(), y.expected_arrival());
    assert_eq!(x.expected_arrival(), ARRIVE);
    assert_eq!((x.key().branch, y.key().branch), (3, 4));
    assert_eq!(
        ActionKey {
            branch: 4,
            ..x.key()
        },
        y.key()
    );
}

fn closed(world: &World<'_>, at: u32, cursor: u64) {
    let month = world.month().unwrap();
    let ledger = month.ledger();
    let claim = ledger.receipt(HOLD).unwrap().claim.unwrap();
    assert_eq!((claim.stage, claim.changed_at), (Stage::Eaten, at));
    assert!(claim.pending.is_none());
    assert_eq!((ledger.lot().custody, ledger.lot().consumed), (0, 1));
    assert_eq!(
        ledger
            .receipts()
            .iter()
            .filter(|r| r.entry == Entry::Pay(HOLD))
            .count(),
        1
    );
    assert_eq!(month.clock().cursor, cursor);
    assert!(month.clock().events.is_empty());
    assert_eq!(month.clock().now, 30 * 86400 + 322);
    assert!(month.day(7, 16).unwrap().accounts()[0] == 2);
    assert!(month.day(9, 16).unwrap().accounts()[0] == 18);
}

fn histories(open: &World<'_>, blocked: &World<'_>) {
    closed(open, DAY + 409, 5);
    closed(blocked, DAY + 411, 7);
    let a = open.month().unwrap();
    let b = blocked.month().unwrap();
    assert!(a.grants().is_empty());
    assert_eq!(b.grants().len(), 2);
    assert_eq!(b.grants()[0].event.due, ARRIVE + 2);
    assert_eq!(b.grants()[1].event.due, ARRIVE + 3);
    for actor in 0..BASE.population {
        for day in 1..=30 {
            let row = a.day(actor, day).unwrap();
            assert!(Some(row) == b.day(actor, day));
            if day <= 15 {
                assert!(Some(row) == open.census().day(actor, day));
            }
        }
    }
}

impl Run<'_> {
    pub(super) fn reject(&self, bytes: &[u8]) {
        let read = |profile, part| Archive::read(self.0, profile, part, self.1).err();
        assert_eq!(read(PROFILE + 1, bytes), Some(world::Error::Rules));
        assert_eq!(
            read(PROFILE, &bytes[..bytes.len() - 1]),
            Some(world::Error::Format)
        );
    }

    fn private(&self, world: &World<'_>) {
        let cue = CueV1 {
            as_of: PAY,
            topic: Topic::Meal,
            person: Some(7),
            place: Some(3),
            commitment: Some(HOLD),
            limit: 1,
        };
        let [buyer, seller] = world.histories();
        let a = buyer.inspect(self.0, cue, self.1).unwrap();
        let b = seller.inspect(self.0, cue, self.1).unwrap();
        assert!(a.rows[0].amount == Some(3));
        assert!(b.rows[0].amount.is_none());
        assert!(a.rows[0].commitment == Some(HOLD) && b.rows[0].commitment == Some(HOLD));
    }

    pub(super) fn branches(&self, root: &mut World<'_>, order: Order) -> (Vec<u8>, Vec<u8>) {
        let original = root.save().unwrap();
        assert_eq!(root.pending().unwrap().key(), KEY);
        assert_eq!(root.walk().clock().now, ARRIVE - 1);
        assert_eq!(root.walk().clock().cursor, 3);
        assert_eq!(root.walk().ledger().lot().custody, 1);
        self.private(root);
        let mut a = root.fork(3).unwrap();
        let mut b = root.fork(4).unwrap();
        identical(root, &mut a, &mut b);
        let free = report(&a, WalkOutcome::Arrived { at: ARRIVE });
        let locked = report(&b, WalkOutcome::DoorLocked { at: ARRIVE });
        exercise(&mut a, free, locked, Cause::Collected);
        exercise(&mut b, locked, free, Cause::Door);
        assert_eq!(
            a.walk().receipt().unwrap().collection.status,
            Status::Applied
        );
        assert_eq!(
            b.walk().receipt().unwrap().collection.status,
            Status::Obstructed
        );
        assert!(a.walk().review().is_none() && b.walk().review().is_some());
        a.finish(order).unwrap();
        b.finish(order).unwrap();
        histories(&a, &b);
        self.private(&a);
        self.private(&b);
        let open = a.save().unwrap();
        let blocked = b.save().unwrap();
        assert!(open != blocked && root.save().unwrap() == original);
        (package([&original, &open, &blocked]), blocked)
    }
}
