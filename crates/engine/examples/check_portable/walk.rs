//! A separate physical branch starts from day 15. The monthly continuation
//! retains its original food supply and never receives the door observation.
use super::{Chronicle, Game, invalid, io};
use hermeneutic_core::{
    Refusal,
    game::{ActionKey, WalkOutcome, WalkReply},
    planning::{Intent, MealContext, MealPlan},
    walk::{Pause, WalkFailure, WalkOrigin, WalkSession},
    world_map::{FoodSupply, Residence, RouteError},
};

const NOW: u64 = 15 * 86_400;
const KEY: ActionKey = ActionKey {
    branch: 2,
    revision: 15,
    id: 32,
};
const DELIVERY: FoodSupply = FoodSupply {
    place: 42,
    portions: 8,
};

pub(super) fn saved(session: &WalkSession) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    session.save(&mut bytes).map_err(invalid)?;
    Ok(bytes)
}

impl Game<'_> {
    // Reissue the external delivery on both hosts. Derive the authorized
    // origin through the device even when the walk file already exists.
    fn plan(&self, world: &Chronicle) -> io::Result<MealPlan> {
        let map = world.map().map_err(invalid)?;
        let homes = self
            .gpu
            .occupy(map, DELIVERY, self.width)
            .map_err(invalid)?;
        let original = world.occupation();
        assert_eq!(original.distributed, 1);
        assert!(homes.is_ready());
        assert_eq!(homes.supply, DELIVERY);
        assert_eq!(
            (homes.distributed, homes.remaining, homes.shortage),
            (8, 0, 92)
        );
        assert_eq!(
            homes.homes,
            [Residence {
                portions: 8,
                ..original.homes[0]
            }]
        );
        let context = MealContext {
            map,
            occupation: &homes,
            place: 42,
        };
        let buyer = &world.current().residents()[7];
        let plan = self
            .gpu
            .plan_meal(buyer, context, self.width)
            .map_err(invalid)?;
        assert_eq!(plan.intent(), Intent::WalkHome);
        assert_eq!(
            (plan.actor(), plan.place(), plan.home(), plan.at()),
            (7, 42, 77, NOW)
        );
        assert_eq!(plan.walk().unwrap().routes, [1]);
        Ok(plan)
    }

    pub(super) fn pause(&self, world: &Chronicle, input: Option<&[u8]>) -> io::Result<WalkSession> {
        let plan = self.plan(world)?;
        let origin = WalkOrigin {
            key: KEY,
            person: &world.current().residents()[7],
            journal: world.journal(),
            plan: &plan,
        };
        let walk = if let Some(bytes) = input {
            WalkSession::reopen(self.gpu, origin, bytes, self.width).map_err(invalid)?
        } else {
            let mut walk = WalkSession::issue(origin).map_err(invalid)?;
            let stop = walk
                .advance(self.gpu, NOW + 60, NOW + 10, self.width)
                .map_err(invalid)?;
            assert_eq!(stop, Pause::Condition);
            walk
        };
        let clock = &walk.journal().latest().clock;
        if clock.now != NOW + 10 || walk.outcome().is_some() || walk.journal().revision() != 16 {
            return Err(invalid("wrong walking cut"));
        }
        assert_eq!(clock.cursor, 5);
        assert!(clock.events == world.journal().latest().clock.events);
        assert_eq!(walk.request().expected_duration(), 30);
        Ok(walk)
    }

    pub(super) fn close(&self, walk: &mut WalkSession) -> io::Result<Vec<u8>> {
        let pending = walk.journal().latest().clock.events.clone();
        let barrier = walk
            .advance(self.gpu, NOW + 60, u64::MAX, self.width)
            .map_err(invalid)?;
        assert_eq!(barrier, Pause::AwaitingGame);
        let at = NOW + 30;
        assert_eq!(walk.journal().latest().clock.now, at);
        assert!(walk.outcome().is_none());
        let reply = WalkReply {
            key: KEY,
            outcome: WalkOutcome::DoorLocked { at },
        };
        let next = walk
            .confirm(self.gpu, reply, self.width)
            .map_err(invalid)?
            .clone();
        assert_eq!(next.intent(), Intent::SeekFood);
        assert!(next.locked() && next.has_portion());
        assert_eq!(walk.outcome(), Some(reply.outcome));
        assert_eq!(walk.person().body().hunger.points, 10_000);
        let tick = walk.journal().latest();
        assert_eq!((walk.journal().revision(), tick.clock.cursor), (18, 6));
        assert!(tick.clock.events == pending);
        assert_eq!(tick.resolved.len(), 1);
        assert!(tick.resolved[0].granted && tick.resolved[0].event.id == KEY.id);

        self.replies(walk, reply, &next)
    }

    fn replies(
        &self,
        walk: &mut WalkSession,
        reply: WalkReply,
        next: &MealPlan,
    ) -> io::Result<Vec<u8>> {
        let bytes = saved(walk)?;
        assert!(walk.confirm(self.gpu, reply, self.width) == Ok(next));
        assert!(saved(walk)? == bytes);
        let conflict = WalkReply {
            key: KEY,
            outcome: WalkOutcome::Arrived { at: NOW + 30 },
        };
        let reason = WalkFailure::Decision(RouteError::Refused(Refusal::Conflict));
        assert!(walk.confirm(self.gpu, conflict, self.width) == Err(reason));
        assert!(saved(walk)? == bytes);
        Ok(bytes)
    }
}
