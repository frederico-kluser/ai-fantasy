//! UNI-02. Walk the two directed MAP-02 paths and serve one paid-at-counter order.
use crate::{Check, Fault, Page, require};

const HEAD: u32 = 22;
const EDGE: u32 = 8;

fn layout(p: &Page) -> Check {
    require(p.len() >= HEAD, Fault::Invalid)?;
    let (out, back) = (p.get(16), p.get(17));
    require(out > 0 && back > 0, Fault::Missing)?;
    require(out <= 15 && back <= 15, Fault::Capacity)?;
    require(p.len() == HEAD + EDGE * (out + back), Fault::Invalid)?;
    require(p.get(14) <= 1 && p.get(18) <= 1, Fault::Invalid)?;
    require(p.get(15) > 0 && p.get(11) > 0, Fault::Range)?;
    require(p.get(20) <= p.get(21), Fault::Time)?;
    if p.get(18) == 0 {
        require(p.get(19) | p.get(20) | p.get(21) == 0, Fault::Invalid)?;
    }
    Ok(())
}

fn access(p: &Page) -> Check {
    require(p.get(0) != p.get(1) && p.get(1) == p.get(2), Fault::Denied)?;
    require(matches!(p.get(3), 1 | 2), Fault::Unknown)?;
    require(p.get(4) >= 2, Fault::Capacity)?;
    require(
        p.get(5) != p.get(6) && p.get(6) == p.get(7),
        Fault::Conflict,
    )?;
    require((1..=10000).contains(&p.get(12)), Fault::Range)?;
    require(p.get(13) == 1, Fault::Denied)
}

// Orthogonal street length in centimetres. Duration is authored independently.
fn distance(p: &Page, k: u32) -> Check<u32> {
    let dx = (p.get(k + 4) as i32).abs_diff(p.get(k + 6) as i32);
    let dy = (p.get(k + 5) as i32).abs_diff(p.get(k + 7) as i32);
    let units = dx.checked_add(dy).ok_or(Fault::Range)?;
    units.checked_mul(p.get(15)).ok_or(Fault::Range)
}

struct Journey {
    now: u32,
    place: u32,
    stopped: u32,
    since: u32,
    delay: u32,
}

impl Journey {
    // A closure is discovered at the entrance to the affected edge. The
    // resident waits there through the last closed second, without teleporting.
    fn wait(&mut self, p: &Page, route: u32) -> Check {
        if p.get(18) == 0 || route != p.get(19) {
            return Ok(());
        }
        if self.now >= p.get(20) && self.now <= p.get(21) {
            self.since = self.now;
            self.stopped = self.place;
            self.now = p.get(21).checked_add(1).ok_or(Fault::Time)?;
            self.delay = self.now - self.since;
        }
        Ok(())
    }

    fn walk(&mut self, p: &Page, first: u32, count: u32, target: u32) -> Check<u32> {
        let mut cm: u32 = 0;
        for i in first..first + count {
            let k = HEAD + EDGE * i;
            require(p.get(k + 1) == self.place, Fault::Conflict)?;
            require(p.get(k + 3) > 0, Fault::Time)?;
            self.wait(p, p.get(k))?;
            self.now = self.now.checked_add(p.get(k + 3)).ok_or(Fault::Time)?;
            cm = cm.checked_add(distance(p, k)?).ok_or(Fault::Range)?;
            self.place = p.get(k + 2);
        }
        require(self.place == target, Fault::Missing)?;
        Ok(cm)
    }
}

pub fn run(p: &mut Page) -> Check {
    layout(p)?;
    access(p)?;
    let start = p.get(8);
    let home = p.get(5);
    let counter = p.get(6);
    let mut journey = Journey {
        now: start,
        place: home,
        stopped: 0,
        since: 0,
        delay: 0,
    };
    let out = journey.walk(p, 0, p.get(16), counter)?;
    let arrival = journey.now;
    let meet = arrival.max(p.get(9));
    let end = meet.checked_add(p.get(11)).ok_or(Fault::Time)?;
    let pay = end.checked_add(1).ok_or(Fault::Time)?;
    require(pay <= p.get(10), Fault::Time)?;
    let collect = pay.checked_add(1).ok_or(Fault::Time)?;
    journey.now = collect;
    let back = journey.walk(p, p.get(16), p.get(17), home)?;
    let finish = journey.now;
    p.emit([p.get(0), p.get(1), home, counter, start])?;
    p.emit([arrival, meet, end, pay, collect, finish])?;
    p.emit([journey.delay, meet - arrival, finish - start, p.get(12)])?;
    p.emit([out, back, journey.stopped, journey.since])?;
    // Visibility is a projection of a completed visit, never a travel input.
    let shown = p.get(14);
    p.emit([shown, if shown == 1 { counter } else { 0 }])
}
