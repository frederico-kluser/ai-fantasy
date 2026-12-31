//! One lane owns a turn. Local slots are indices into a cast of at most eight.
use crate::rules::{Call, Check, Fault, List, require};

const NONE: u32 = u32::MAX;
const SPOKEN: u32 = 1;
const STOP: u32 = 2;
const WARM: u32 = 0;
const NEUTRAL: u32 = 1;
const AGGRESSIVE: u32 = 5;

#[inline(always)]
fn pair(low: u32, high: u32) -> u64 {
    low as u64 | ((high as u64) << 32)
}

#[inline(always)]
fn event_id(events: List, i: u32) -> u64 {
    pair(events.at(i, 0), events.at(i, 1))
}

// Global ID, location, position in metres, meal intent, helper, hunger,
// anger, fear and signed trust. Zero remains a valid resident or helper.
#[inline(always)]
fn validate_cast(cast: List) -> Check {
    require(cast.n > 0, Fault::Missing)?;
    require(cast.n <= 8, Fault::Capacity)?;
    for i in 0..cast.n {
        let get = |k| cast.at(i, k);
        for j in 0..i {
            require(get(0) != cast.at(j, 0), Fault::Duplicate)?;
        }
        require(get(3) <= 4, Fault::Range)?;
        if get(3) == 3 {
            require(get(4) != get(0), Fault::Invalid)?;
        } else {
            require(get(4) == 0, Fault::Invalid)?;
        }
        require(
            get(5) <= 10000 && get(6) <= 10000 && get(7) <= 10000,
            Fault::Range,
        )?;
        require((get(8) as i32).unsigned_abs() <= 10000, Fault::Range)?;
    }
    Ok(())
}

struct Scene {
    place: u32,
    floor: u32,
    alarm: u32,
    cast: List,
    events: List,
}

#[inline(always)]
fn validate_events(scene: &Scene, now: u64) -> Check {
    let list = scene.events;
    require(list.n <= 16, Fault::Capacity)?;
    for i in 0..list.n {
        for j in 0..i {
            require(event_id(list, i) != event_id(list, j), Fault::Duplicate)?;
        }
        require(list.at(i, 5) <= 1, Fault::Range)?;
        let at = pair(list.at(i, 6), list.at(i, 7));
        require(at <= now, Fault::Time)?;
        let phase = list.at(i, 3);
        if phase == scene.floor || phase == scene.alarm {
            require(at == now, Fault::Time)?;
        }
    }
    Ok(())
}

impl Scene {
    // A whispered request needs its intended helper within direct reach.
    // A public inquiry needs at least one other resident in earshot.
    #[inline(always)]
    fn targets(&self, speaker: u32) -> u32 {
        let cast = self.cast;
        let private = cast.at(speaker, 3) == 3;
        for i in 0..cast.n {
            if i == speaker || cast.at(i, 1) != self.place {
                continue;
            }
            let d = cast.at(i, 2).abs_diff(cast.at(speaker, 2));
            if private && d <= 1 && cast.at(i, 0) == cast.at(speaker, 4) {
                return 1 << i;
            }
            if !private && d <= 3 {
                return 0;
            }
        }
        NONE
    }

    #[inline(always)]
    fn speaker(&self, actor: u32) -> u32 {
        for i in 0..self.cast.n {
            let present = self.cast.at(i, 1) == self.place;
            let wants = self.cast.at(i, 3) >= 3;
            if present && wants && self.cast.at(i, 0) == actor {
                return i;
            }
        }
        NONE
    }

    #[inline(always)]
    fn precedes(&self, event: u32, speaker: u32, prior: &Turn) -> bool {
        let bids = self.events;
        let cast = self.cast;
        let priority = bids.at(event, 4);
        if priority != prior.priority {
            return priority > prior.priority;
        }
        let hunger = cast.at(speaker, 5);
        if hunger != cast.at(prior.author, 5) {
            return hunger > cast.at(prior.author, 5);
        }
        if speaker != prior.author {
            return cast.at(speaker, 0) < cast.at(prior.author, 0);
        }
        event_id(bids, event) < prior.event
    }

    #[inline(always)]
    fn resolve(&self) -> Turn {
        let mut best = Turn::quiet(0, 0);
        for i in 0..self.events.n {
            if self.events.at(i, 5) == 0 {
                continue;
            }
            let phase = self.events.at(i, 3);
            if phase == self.alarm {
                let id = event_id(self.events, i);
                if best.kind != STOP || id < best.event {
                    best = Turn::quiet(STOP, id);
                }
            } else if phase == self.floor && best.kind != STOP {
                self.consider(i, &mut best);
            }
        }
        best
    }

    #[inline(always)]
    fn consider(&self, i: u32, best: &mut Turn) {
        let author = self.speaker(self.events.at(i, 2));
        if author == NONE || best.kind == SPOKEN && !self.precedes(i, author, best) {
            return;
        }
        let targets = self.targets(author);
        if targets != NONE {
            best.kind = SPOKEN;
            best.event = event_id(self.events, i);
            best.priority = self.events.at(i, 4);
            best.author = author;
            best.targets = targets;
            best.tone = delivery(self.cast, author, targets);
        }
    }
}

#[inline(always)]
fn delivery(cast: List, author: u32, targets: u32) -> u32 {
    if cast.at(author, 6) >= 5000 {
        return AGGRESSIVE;
    }
    if targets == 0 || cast.at(author, 7) >= 5000 {
        return NEUTRAL;
    }
    WARM
}

struct Turn {
    kind: u32,
    event: u64,
    priority: u32,
    author: u32,
    targets: u32,
    tone: u32,
}

impl Turn {
    #[inline(always)]
    fn quiet(kind: u32, event: u64) -> Self {
        Self {
            kind,
            event,
            priority: 0,
            author: 0,
            targets: 0,
            tone: 0,
        }
    }

    #[inline(always)]
    fn channel(&self, scene: &Scene, i: u32) -> u32 {
        if self.kind != SPOKEN || i == self.author || scene.cast.at(i, 1) != scene.place {
            return 0;
        }
        let d = scene.cast.at(i, 2).abs_diff(scene.cast.at(self.author, 2));
        let direct = if self.targets == 0 { 3 } else { 1 };
        if d <= direct {
            1
        } else {
            2 * (d == direct + 1) as u32
        }
    }

    #[inline(always)]
    fn publish(&self, c: &mut Call, scene: &Scene, food: u32) -> Check {
        c.emit([self.kind, self.event as u32, (self.event >> 32) as u32])?;
        c.emit([self.author, self.targets])?;
        if self.kind != SPOKEN {
            c.emit([0; 6])?;
        } else if self.targets == 0 {
            // Ask, normal volume, no object.
            c.emit([2, self.tone, food, 5000, 1, NONE])?;
        } else {
            // Request, whisper, help.
            c.emit([7, self.tone, food, 5000, 0, 0])?;
        }
        c.put(scene.cast.n)?;
        for i in 0..scene.cast.n {
            self.hearing(c, scene, food, i)?;
        }
        Ok(())
    }

    #[inline(always)]
    fn hearing(&self, c: &mut Call, scene: &Scene, food: u32, i: u32) -> Check {
        let cast = scene.cast;
        let channel = self.channel(scene, i);
        c.emit([cast.at(i, 0), channel])?;
        if channel == 1 {
            let guarded = cast.at(i, 7) >= 5000 || (cast.at(i, 8) as i32) <= -3000;
            let tone = if guarded { AGGRESSIVE } else { self.tone };
            // Perceived threat or surprise. No listener learns the actual motive.
            let signal = if tone == AGGRESSIVE { 0 } else { 10 };
            c.emit([tone, signal, cast.at(self.author, 0), food, 3000, 10000])?;
        } else {
            c.emit([0; 6])?;
        }
        if self.kind == SPOKEN && (i == self.author || channel != 0) {
            c.emit([5, 0])
        } else {
            c.emit([cast.at(i, 3), cast.at(i, 4)])
        }
    }
}

#[inline(always)]
pub(super) fn resolve(c: &mut Call) -> Check {
    require(c.next()? == 0, Fault::Unknown)?;
    let now = pair(c.next()?, c.next()?);
    let start = pair(c.next()?, c.next()?);
    let tick = now.checked_sub(start).ok_or(Fault::Time)?;
    require(tick <= u32::MAX as u64, Fault::Range)?;
    let fact = c.range(0, NONE - 1)?;
    let place = c.next()?;
    let food = c.range(0, NONE - 1)?;
    let floor = c.next()?;
    let alarm = c.next()?;
    require(floor != alarm, Fault::Conflict)?;
    let cast = c.table(9)?;
    validate_cast(cast)?;
    let events = c.table(8)?;
    let scene = Scene {
        place,
        floor,
        alarm,
        cast,
        events,
    };
    validate_events(&scene, now)?;
    let turn = scene.resolve();
    c.emit([0, now as u32, (now >> 32) as u32, tick as u32, fact])?;
    turn.publish(c, &scene, food)
}
