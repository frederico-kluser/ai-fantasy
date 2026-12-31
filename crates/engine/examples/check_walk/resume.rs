//! Reopen fresh sessions from private, synchronized HCW1 files.
use super::*;

const ARRIVAL: WalkOutcome = WalkOutcome::Arrived { at: NOW + 45 };

impl Probe<'_> {
    pub(super) fn read_pending(&self, source: WalkOrigin<'_>, file: &Path) -> WalkSession {
        let w = self.width;
        self.damage(source, file);
        let read = |origin: WalkOrigin<'_>| {
            WalkSession::reopen(self.gpu, origin, File::open(file).unwrap(), w)
        };
        let other = ActionKey { branch: 7, ..KEY };
        assert_eq!(
            read(WalkOrigin {
                key: other,
                ..source
            }),
            Err(WalkFailure::Origin)
        );
        let roads = [
            TRIP[0],
            Route {
                seconds: 21,
                ..TRIP[1]
            },
        ];
        let changed = self.plan(source.person, &roads);
        assert_eq!(
            read(WalkOrigin {
                plan: &changed,
                ..source
            }),
            Err(WalkFailure::Origin)
        );
        let pending = read(source).unwrap();
        assert_eq!(pending.request().key(), KEY);
        assert_eq!(pending.outcome(), None);
        assert_eq!(bytes(&pending), fs::read(file).unwrap());
        println!(
            "reopen width={w} pending=true rejected=checksum,branch,route,revision,id,early,retrograde"
        );
        pending
    }

    fn damage(&self, source: WalkOrigin<'_>, file: &Path) {
        let w = self.width;
        let mut damaged = fs::read(file).unwrap();
        damaged[15] ^= 1;
        assert_eq!(
            WalkSession::reopen(self.gpu, source, &damaged[..], w),
            Err(WalkFailure::Format)
        );
    }

    pub(super) fn finish(&self, mut s: WalkSession) -> PathBuf {
        let w = self.width;
        assert_eq!(
            s.advance(self.gpu, NOW + 90, NOW + 90, w),
            Ok(Pause::AwaitingGame)
        );
        assert_eq!(s.journal().latest().clock.now, NOW + 30);
        let waiting = bytes(&s);
        assert_eq!(
            s.advance(self.gpu, NOW + 120, NOW + 120, w),
            Ok(Pause::AwaitingGame)
        );
        assert_eq!(bytes(&s), waiting);
        let result = s.confirm(self.gpu, report(KEY, ARRIVAL), w).unwrap();
        assert_eq!(result.intent(), Intent::EatAtHome);
        assert!(result.has_portion() && !result.locked());
        assert_eq!(result.hunger(), need(1503, 450));
        assert_eq!(s.person().body().fatigue, need(1803, 2700));
        let end = s.journal().latest();
        assert_eq!(s.journal().revision(), 4);
        assert_eq!((end.clock.now, end.clock.cursor), (NOW + 45, 8));
        assert_eq!(end.clock.events, [OTHER]);
        assert_eq!(end.resolved.len(), 1);
        assert_eq!(end.resolved[0].event.id, KEY.id);
        assert_eq!(end.resolved[0].event.due, NOW + 45);
        let before = bytes(&s);
        s.confirm(self.gpu, report(KEY, ARRIVAL), w).unwrap();
        assert_eq!(bytes(&s), before);
        let file = self.dir.join(format!("resolved-{w}.hcw"));
        s.publish(&file).unwrap();
        println!(
            "arrival width={w} observed=45 delay=15 revision=4 cursor=8 fatigue=1803+2700/3600 hunger=1503+450/3600 portion=held"
        );
        file
    }

    pub(super) fn read_resolved(&self, source: WalkOrigin<'_>, file: &Path) -> Vec<u8> {
        let w = self.width;
        let mut s = WalkSession::reopen(self.gpu, source, File::open(file).unwrap(), w).unwrap();
        let before = fs::read(file).unwrap();
        assert_eq!(bytes(&s), before);
        assert_eq!(s.outcome(), Some(ARRIVAL));
        let expected = s.plan().clone();
        assert_eq!(s.confirm(self.gpu, report(KEY, ARRIVAL), w), Ok(&expected));
        let changed = WalkOutcome::DoorLocked { at: NOW + 45 };
        let late = WalkOutcome::Arrived { at: NOW + 46 };
        assert_eq!(
            s.confirm(self.gpu, report(KEY, changed), w),
            Err(refused(Refusal::Conflict))
        );
        assert_eq!(
            s.confirm(self.gpu, report(KEY, late), w),
            Err(refused(Refusal::Conflict))
        );
        assert_eq!(
            s.advance(self.gpu, NOW + 60, NOW + 50, w),
            Err(WalkFailure::Closed)
        );
        assert_eq!(bytes(&s), before);
        println!("replay width={w} resolved=true unchanged=true conflict=outcome,time");
        before
    }

    pub(super) fn obstacles(&self, source: WalkOrigin<'_>) {
        let w = self.width;
        let mut early = alternative(source, 6);
        let blocked = WalkOutcome::Blocked { at: NOW + 12 };
        let road = early
            .confirm(self.gpu, report(early.request().key(), blocked), w)
            .unwrap();
        assert_eq!(
            (road.intent(), road.place(), road.locked()),
            (Intent::SeekFood, 42, false)
        );
        assert_eq!(road.hunger(), need(1500, 3000));
        let mut late = alternative(source, 7);
        let delayed = WalkOutcome::Blocked { at: NOW + 37 };
        let stalled = late
            .confirm(self.gpu, report(late.request().key(), delayed), w)
            .unwrap();
        assert_eq!((stalled.place(), stalled.locked()), (42, false));
        self.door(source);
    }

    fn door(&self, source: WalkOrigin<'_>) {
        let w = self.width;
        let mut door = alternative(source, 8);
        let locked = WalkOutcome::DoorLocked { at: NOW + 37 };
        let closed = door
            .confirm(self.gpu, report(door.request().key(), locked), w)
            .unwrap();
        assert_eq!(
            (closed.intent(), closed.place(), closed.locked()),
            (Intent::SeekFood, 5, true)
        );
        assert_eq!(closed.hunger(), need(1502, 2050));
        assert!(closed.has_portion() && closed.walk().is_none());
        let mut too_soon = alternative(source, 9);
        let reply = report(
            too_soon.request().key(),
            WalkOutcome::DoorLocked { at: NOW + 29 },
        );
        assert_eq!(
            too_soon.confirm(self.gpu, reply, w),
            Err(refused(Refusal::Time))
        );
        println!(
            "obstacles width={w} road=42 late_road=42 locked_door=5 hunger=1502+2050/3600 early_door=Time"
        );
    }
}

fn alternative(source: WalkOrigin<'_>, branch: u64) -> WalkSession {
    let key = ActionKey {
        branch,
        ..source.key
    };
    WalkSession::issue(WalkOrigin { key, ..source }).unwrap()
}
