//! VIL-02 in the annual profile. Birth links are directed parent -> child.
//! Only the first attendee has a task due, with the first absent adult or child.
//! All positive local options remain sorted by the stable resident id.
use super::{NONE, SECOND, World, journal, person};

const EMPTY: u32 = 511;
const PARTNER: u32 = 21;
const LEADS: u32 = 1 << 20;

#[derive(Clone, Copy)]
struct Group {
    lost: u32,
    live: u32,
    start: u32,
    wrap: u32,
    n: u32,
}

impl Group {
    fn new(w: World, day: u32) -> Self {
        let p = journal(day);
        let live = w.alive(day);
        let start = w.r.get(p) % live;
        let n = w.r.get(p + 2);
        Self {
            lost: w.lost(day),
            live,
            start,
            wrap: (start + n).saturating_sub(live),
            n,
        }
    }
    fn at(self, index: u32) -> u32 {
        let rank = if index < self.wrap {
            index
        } else {
            self.start + index - self.wrap
        };
        self.lost + rank
    }
    fn outsider(self) -> u32 {
        self.lost + if self.start == 0 { self.n } else { self.wrap }
    }
    fn position(self, id: u32) -> u32 {
        if id < self.lost || id == NONE {
            return NONE;
        }
        let relative = (id - self.lost + self.live - self.start) % self.live;
        if relative >= self.n {
            return NONE;
        }
        (relative + self.wrap) % self.n
    }

    fn select(self, actor: u32, child: u32, task: u32, mut value: u32) -> u32 {
        if value == 0 {
            return EMPTY;
        }
        let mut pending = task != NONE;
        for i in 0..self.n {
            let other = self.at(i);
            if pending && task < other {
                let weight = 5 + 2 * u32::from(child == task);
                if value <= weight {
                    return task;
                }
                value -= weight;
                pending = false;
            }
            if other == actor {
                continue;
            }
            let weight = 2 + 2 * u32::from(other == child);
            if value <= weight {
                return other;
            }
            value -= weight;
        }
        assert!(pending);
        task
    }
}

fn choose(w: World, day: u32, slot: u32) {
    let g = Group::new(w, day);
    let actor = g.at(slot);
    let child = w.r.get(person(actor) + 4);
    let task = if slot == 0 { g.outsider() } else { NONE };
    let known = child != NONE;
    let absent = known && child != task && g.position(child) == NONE;
    let base = 1 + 2 * (g.n - 1) + 5 * u32::from(slot == 0);
    let bound = base + 2 * u32::from(known && !absent);
    let draw = w.key.direct(day << 8 | 74, actor, day * SECOND, bound);
    let to = g.select(actor, child, task, draw.value);
    let kind = if to == EMPTY {
        0
    } else if to == task {
        1
    } else {
        2
    };
    let word = actor
        | (to << 9)
        | (kind << 18)
        | (EMPTY << PARTNER)
        | (u32::from(known) << 30)
        | (u32::from(absent) << 31);
    w.r.put(journal(day) + 36 + slot, word);
}

pub(super) fn select(w: World) {
    w.each((w.days - w.start) * 60, |i| {
        let day = w.start + i / 60;
        let slot = i % 60;
        if slot < w.r.get(journal(day) + 2) {
            choose(w, day, slot)
        }
    });
    w.r.sync();
}

fn match_day(w: World, day: u32) {
    let group = Group::new(w, day);
    let p = journal(day);
    if group.n == 0 {
        return;
    }
    let mut free = u64::MAX;
    let mut inspected = group.n * group.n + 1;
    let mut rejected = 0;
    for i in 0..group.n {
        let at = p + 36 + i;
        let c = w.r.get(at);
        inspected += (c >> 30) & 1;
        rejected += c >> 31;
        if (c >> 18) & 3 != 2 {
            continue;
        }
        let other = (c >> 9) & 511;
        let partner = group.position(other);
        assert!(partner < group.n);
        let slots = 1u64 << i | 1u64 << partner;
        if slots & free != slots {
            continue;
        }
        free &= !slots;
        let dst = p + 36 + partner;
        let mask = !(EMPTY << PARTNER);
        w.r.put(at, (c & mask) | LEADS | (other << PARTNER));
        w.r.put(dst, (w.r.get(dst) & mask) | ((c & 511) << PARTNER));
    }
    w.r.put(p + 4, inspected);
    w.r.put(p + 5, rejected);
    w.r.put(p + 6, free.count_zeros() / 2);
}

/// One writer per day's independent conflict set. Within a set, the first
/// accepted pair reserves the attention of both actors.
pub(super) fn arbitrate(w: World) {
    w.each(w.days - w.start, |day| match_day(w, w.start + day));
    w.r.sync();
}

pub(super) fn met(w: World, day: u32, i: u32) -> Option<u32> {
    let p = journal(day);
    if w.r.get(p + 2) == 0 {
        return None;
    }
    let position = Group::new(w, day).position(i);
    if position == NONE {
        return None;
    }
    let peer = (w.r.get(p + 36 + position) >> PARTNER) & 511;
    (peer != EMPTY).then_some(peer)
}
