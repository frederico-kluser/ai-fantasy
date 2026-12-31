//! One lane generates a map, prices a trip or checks a village occupation.
use crate::draws::{Key, philox};
use crate::rules::{Call, Check, Fault, List, require};

const SITES: u32 = 16;
const EDGES: u32 = 32;

fn join(low: u32, high: u32) -> u64 {
    low as u64 | ((high as u64) << 32)
}

pub(super) fn sites(c: &mut Call) -> Check<u32> {
    let n = c.next()?;
    require(n > 0, Fault::Range)?;
    require(n <= SITES, Fault::Capacity)?;
    Ok(n)
}

fn generate(c: &mut Call) -> Check {
    let key = Key(c.next()?, c.next()?);
    let n = sites(c)?;
    c.emit([0, n])?;
    for i in 0..n {
        c.put(i)?;
    }
    c.put(n)?;
    let first = philox([0; 4], key);
    c.emit([0, 0, 8 + (first[0] & 7)])?;
    for i in 1..n {
        let words = philox([i - 1, 0, 0, 0], key);
        c.emit([i, i, 8 + (words[1] & 7)])?;
    }
    c.put(2 * (n - 1))?;
    for i in 1..n {
        let [word, _, out, back] = philox([i - 1, 0, 0, 0], key);
        // Each new site links to an earlier one, with a distinct return route.
        let parent = ((word as u64 * i as u64) >> 32) as u32;
        let id = 2 * (i - 1);
        c.emit([id, parent, i, 30 + (out & 511), 0])?;
        c.emit([id + 1, i, parent, 30 + (back & 511), 0])?;
    }
    Ok(())
}

pub(super) fn validate(edges: List, n: u32) -> Check {
    require(edges.n <= EDGES, Fault::Capacity)?;
    for i in 0..edges.n {
        require(edges.at(i, 1) < n && edges.at(i, 2) < n, Fault::Missing)?;
        require(edges.at(i, 3) | edges.at(i, 4) != 0, Fault::Range)?;
        for j in 0..i {
            require(edges.at(i, 0) != edges.at(j, 0), Fault::Duplicate)?;
        }
    }
    Ok(())
}

fn distance(c: &Call, site: u32) -> u64 {
    join(c.output(3 * site), c.output(3 * site + 1))
}

fn improves(c: &Call, edges: List, i: u32, site: u32, new: u64) -> bool {
    let old = distance(c, site);
    if new != old {
        return new < old;
    }
    edges.at(i, 0) < edges.at(c.output(3 * site + 2), 0)
}

// A finite distance of u64::MAX is legal. Track reachability separately so
// an overflowing path cannot hide a finite alternative or mimic disconnection.
struct Labels {
    reached: u32,
    finite: u32,
}

impl Labels {
    fn relax(&mut self, c: &Call, edges: List, i: u32) {
        let from = edges.at(i, 1);
        let to = edges.at(i, 2);
        if self.reached & (1 << to) != 0 {
            self.reached |= 1 << from;
        }
        if self.finite & (1 << to) == 0 {
            return;
        }
        let cost = join(edges.at(i, 3), edges.at(i, 4));
        let Some(new) = distance(c, to).checked_add(cost) else {
            return;
        };
        let at = 3 * from;
        if self.finite & (1 << from) != 0 && !improves(c, edges, i, from, new) {
            return;
        }
        self.finite |= 1 << from;
        c.fill(at, new as u32);
        c.fill(at + 1, (new >> 32) as u32);
        c.fill(at + 2, i);
    }
}

fn solve(c: &mut Call, edges: List, n: u32, from: u32, to: u32) -> Check<u64> {
    // Reverse Bellman-Ford. Positive costs imply a simple optimum with at
    // most n - 1 edges. Equal optima choose the smallest first route ID.
    let mut labels = Labels {
        reached: 1 << to,
        finite: 1 << to,
    };
    for _ in 0..n {
        c.emit([0; 3])?;
    }
    for _ in 1..n {
        for i in 0..edges.n {
            labels.relax(c, edges, i);
        }
    }
    require(labels.reached & (1 << from) != 0, Fault::Missing)?;
    require(labels.finite & (1 << from) != 0, Fault::Range)?;
    Ok(distance(c, from))
}

fn route(c: &mut Call) -> Check {
    let mut from = c.next()?;
    let to = c.next()?;
    let start = join(c.next()?, c.next()?);
    let n = sites(c)?;
    require(from < n && to < n, Fault::Missing)?;
    let edges = c.table(5)?;
    validate(edges, n)?;
    let cost = solve(c, edges, n, from, to)?;
    let end = start.checked_add(cost).ok_or(Fault::Range)?;
    c.emit([
        1,
        start as u32,
        (start >> 32) as u32,
        end as u32,
        (end >> 32) as u32,
    ])?;
    for _ in 1..n {
        if from == to {
            break;
        }
        let edge = c.output(3 * from + 2);
        c.put(edges.at(edge, 0))?;
        from = edges.at(edge, 2);
    }
    require(from == to, Fault::Cycle)?;
    c.discard_prefix(3 * n);
    Ok(())
}

pub(super) fn apply(c: &mut Call) -> Check {
    match c.next()? {
        0 => generate(c),
        1 => route(c),
        2 => super::occupation::occupy(c),
        _ => Err(Fault::Invalid),
    }
}
