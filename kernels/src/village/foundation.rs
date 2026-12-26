//! VIL-01. Same bounded quotas, conditional ages and household rotation
//! as population-{request,allocation,books}. No precomputed population.
use super::{CRISIS, Key, NONE, Row, World, home, person, shop};

pub(super) fn open(r: Row) -> Option<World> {
    let (n, density, days) = (r.arg(0), r.arg(1), r.arg(4));
    if !(100..=300).contains(&n) || density > CRISIS || days > 365 {
        return None;
    }
    let preset = r.arg(5) == 0;
    let value = |i, def| if preset { def } else { r.arg(i) };
    let workers = value(13, n / 2);
    if workers > n {
        return None;
    }
    let w = World {
        r,
        n,
        density,
        days,
        start: if r.resuming() { r.prior(44) } else { 0 },
        key: Key(r.arg(2), r.arg(3)),
        workers,
        homes: value(5, n.div_ceil(4)),
        children: value(6, n / 4),
        shops: value(14, workers.div_ceil(25)),
    };
    if preset {
        return (5..24).all(|i| r.arg(i) == 0).then_some(w);
    }
    (quotas(w) && resources(w) && ages(w)).then_some(w)
}

fn quotas(w: World) -> bool {
    let (parents, seats, places) = (w.r.arg(7), w.r.arg(8), w.r.arg(15));
    let reserved = if w.density == CRISIS { 10 } else { 6 };
    if !(reserved..=w.n).contains(&w.homes) || w.children > w.homes {
        return false;
    }
    if !(1..=2).contains(&parents) || !(1..=300).contains(&seats) {
        return false;
    }
    if w.n < w.homes + w.children * parents || w.n > w.homes * seats {
        return false;
    }
    if w.children > 0 && seats <= parents {
        return false;
    }
    (1..=300).contains(&places)
        && (1..=w.workers).contains(&w.shops)
        && w.workers <= w.n - w.children
        && w.workers <= w.shops * places
}

fn resources(w: World) -> bool {
    let r = w.r;
    (1..=16).contains(&r.arg(16))
        && r.arg(18) < r.arg(17)
        && (17..24).all(|i| i == 18 || (1..=1_000_000).contains(&r.arg(i)))
}

fn ages(w: World) -> bool {
    let r = w.r;
    (18..=64).contains(&r.arg(9))
        && (r.arg(9)..=64).contains(&r.arg(10))
        && (1..=17).contains(&r.arg(11))
        && (r.arg(11)..=17).contains(&r.arg(12))
        && (w.children == 0 || r.arg(10) >= r.arg(12) + 18)
}

fn sample(w: World, cause: u32, entity: u32, bound: u32) -> u32 {
    w.key.direct((cause << 8) | 70, entity, 0, bound).value
}

fn cash(w: World, i: u32) -> u32 {
    let base = w.option(17, 80);
    let spread = w.option(18, 10);
    if i & 1 == 0 && i + 1 == w.homes {
        return base;
    }
    let shift = sample(w, 3, i & !1, 2 * spread + 1);
    if i & 1 == 0 {
        base + shift - spread
    } else {
        base + spread - shift
    }
}

fn reserve(w: World, i: u32, offset: u32) {
    let first = (i + offset) % w.homes;
    let parents = w.option(7, 2);
    let count = if first < w.children { parents + 1 } else { 1 };
    let base = home(i);
    w.r.put(base, count);
    let initial = cash(w, i);
    w.r.put(base + 1, initial);
    w.r.put(base + 5, first);
    w.r.put(base + 6, NONE);
    w.r.put(base + 7, initial);
    w.r.put(person(first), i);
    if first < w.children {
        let child = w.n - w.children + first;
        w.r.put(person(child), i);
        if parents == 2 {
            w.r.put(person(w.homes + first), i)
        }
    }
}

// The order of the unreserved seats is the legacy round robin. One writer
// updates the cursor. The verified quotas prove termination within 300 rounds.
fn distribute(w: World) {
    let mut next = w.homes + w.children * (w.option(7, 2) - 1);
    let mut cursor = 0;
    while next < w.n - w.children {
        let at = home(cursor);
        let used = w.r.get(at);
        if used < w.option(8, 6) {
            w.r.put(person(next), cursor);
            w.r.put(at, used + 1);
            next += 1;
        }
        cursor = (cursor + 1) % w.homes;
    }
}

fn child_of(w: World, i: u32) -> u32 {
    if i < w.children {
        return w.n - w.children + i;
    }
    if w.option(7, 2) == 2 && (w.homes..w.homes + w.children).contains(&i) {
        return w.n - w.children + i - w.homes;
    }
    NONE
}

fn child_age(w: World, i: u32) -> u32 {
    let min = w.option(11, 1) * 365;
    min + sample(w, 4, i, (w.option(12, 17) + 1) * 365 - min)
}

fn years(w: World, i: u32, child: u32) -> u32 {
    if i >= w.n - w.children {
        return child_age(w, i);
    }
    let mut min = w.option(9, 18) * 365;
    if child != NONE {
        min = min.max(child_age(w, child) + 18 * 365)
    }
    min + sample(w, 4, i, (w.option(10, 64) + 1) * 365 - min)
}

fn founder(w: World, i: u32, rotation: u32) {
    let p = person(i);
    let child = child_of(w, i);
    let youth = i >= w.n - w.children;
    let job = (i + rotation) % (w.n - w.children);
    let works = !youth && job < w.workers;
    let workplace = if works { w.homes + job % w.shops } else { NONE };
    w.r.put(p + 1, sample(w, 5, i, w.option(16, 16)));
    w.r.put(p + 2, years(w, i, child));
    w.r.put(p + 3, workplace);
    w.r.put(p + 4, child);
    w.r.put(p + 5, u32::from(!youth) + u32::from(works));
    w.r.put(p + 11, NONE);
    if youth {
        let parent = i - (w.n - w.children);
        w.r.put(p + 13, parent);
        w.r.put(
            p + 14,
            if w.option(7, 2) == 2 {
                w.homes + parent
            } else {
                NONE
            },
        );
    }
}

fn resources_at(w: World, i: u32) {
    let h = home(i);
    w.r.put(h + 2, w.r.get(h) * w.option(19, 30));
    w.r.put(h + 3, w.r.get(h) * w.option(20, 45));
    // First adult after the disaster. Before it the buyer is the first
    // adult by resident id, which can differ from the titled owner.
    let mut before = NONE;
    let mut after = NONE;
    for j in 0..w.n - w.children {
        if w.r.get(person(j)) == i {
            before = before.min(j);
            if j >= 2 {
                after = j;
                break;
            }
        }
    }
    w.r.put(h + 6, after);
    w.r.put(8700 + i, before);
}

fn ownership(w: World, i: u32) {
    for j in 0..w.n - w.children {
        if w.r.get(person(j) + 3) == w.homes + i {
            w.r.put(shop(j), w.option(21, 900));
            w.r.put(shop(j) + 1, w.option(22, 300));
            w.r.put(shop(j) + 2, i + 1);
            break;
        }
    }
}

pub(super) fn generate(w: World) {
    let r = w.r;
    let offset = sample(w, 1, 0, w.homes);
    let rotation = sample(w, 2, 0, w.n - w.children);
    if r.lane == 0 {
        r.put(43, 1);
        r.put(44, w.days);
        r.put(45, w.n - u32::from(w.density == CRISIS && w.days > 120) * 2);
        r.put(46, w.homes);
        r.put(47, w.children);
        r.put(48, w.shops);
        r.put(49, offset);
        r.put(50, rotation);
        r.put(51, w.rotation(w.days).value);
        r.put(52, w.n - r.get(45));
    }
    w.each(w.homes, |i| reserve(w, i, offset));
    r.sync();
    if r.lane == 0 {
        distribute(w)
    }
    r.sync();
    w.each(w.n, |i| founder(w, i, rotation));
    w.each(w.homes, |i| resources_at(w, i));
    r.sync();
    w.each(w.shops, |i| ownership(w, i));
    r.sync();
}
