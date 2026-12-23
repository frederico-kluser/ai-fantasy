//! Count gross and net flows independently. Simultaneous events close
//! one interval only, so a temporary ordering cannot invent a census peak.
use super::{Call, Check, Fault, List, pair, require};
const MAX: usize = 63;
#[derive(Clone, Copy, Default)]
struct Exposure {
    count: u32,
    peak: u32,
    seconds: u64,
}
impl Exposure {
    fn close(&mut self, elapsed: u32) -> Check {
        let n = u64::from(self.count) * u64::from(elapsed);
        self.seconds = self.seconds.checked_add(n).ok_or(Fault::Range)?;
        require(self.seconds < 1 << 53, Fault::Range)?;
        self.peak = self.peak.max(self.count);
        Ok(())
    }
    fn write(self, c: &mut Call) -> Check {
        c.emit([self.count, self.peak])?;
        c.emit(pair(self.seconds))?;
        let days = u32::try_from(self.seconds / 86400).map_err(|_| Fault::Range)?;
        c.emit([days, (self.seconds % 86400) as u32])
    }
    fn change(&mut self, up: bool) -> Check {
        self.count = if up {
            self.count.checked_add(1)
        } else {
            self.count.checked_sub(1)
        }
        .ok_or(Fault::Range)?;
        Ok(())
    }
}
struct Census {
    first: u32,
    size: u32,
    at: u32,
    counts: [Exposure; 4],
    flow: [u32; 4],
    ids: [u32; MAX],
    state: [u32; MAX],
    len: usize,
}
fn mode(kind: u32, prior: u32) -> Check<u32> {
    match (kind, prior) {
        (0 | 2, 0) | (2, 4) | (5, 2) => Ok(1),
        (1, 1 | 2) => Ok(5),
        (3, 1 | 2) | (7, 3) => Ok(4),
        (4, 1) => Ok(2),
        (6, 0 | 4) => Ok(3),
        _ => Err(Fault::Conflict),
    }
}
impl Census {
    fn new(count: u32, first: u32) -> Self {
        let home = Exposure {
            count,
            peak: count,
            seconds: 0,
        };
        Self {
            size: count,
            first,
            at: 0,
            counts: [home, home, Exposure::default(), Exposure::default()],
            flow: [0; 4],
            ids: [0; MAX],
            state: [0; MAX],
            len: 0,
        }
    }
    fn close(&mut self, at: u32) -> Check {
        for r in &mut self.counts {
            r.close(at - self.at)?
        }
        self.at = at;
        Ok(())
    }
    fn update(&mut self, state: u32, up: bool) -> Check {
        if matches!(state, 1 | 2) {
            self.counts[0].change(up)?
        }
        if (1..=3).contains(&state) {
            self.counts[state as usize].change(up)?
        }
        Ok(())
    }
    fn record(&mut self, t: List, i: u32) -> Check {
        let (fact, at, id, kind) = (t.at(i, 0), t.at(i, 1), t.at(i, 2), t.at(i, 3));
        require(
            fact >= self.first && (0..i).all(|j| t.at(j, 0) != fact),
            Fault::Duplicate,
        )?;
        if self.at != at {
            self.close(at)?
        }
        let k = self.ids[..self.len]
            .iter()
            .position(|&p| p == id)
            .unwrap_or(self.len);
        if k == self.len {
            self.ids[k] = id;
            self.state[k] = u32::from(id < self.size);
            self.len += 1;
        }
        let prior = self.state[k];
        let next = mode(kind, prior)?;
        self.update(prior, false)?;
        self.update(next, true)?;
        self.state[k] = next;
        if kind < 4 {
            self.flow[kind as usize] += 1
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut s = Census::new(c.next()?, c.next()?);
    let until = c.next()?;
    let t = c.table(4)?;
    require(t.n <= MAX as u32, Fault::Capacity)?;
    let mut pending = (1u64 << t.n) - 1;
    while pending != 0 {
        let i = (0..t.n)
            .filter(|&i| pending & (1 << i) != 0)
            .min_by_key(|&i| (t.at(i, 1), t.at(i, 0)))
            .ok_or(Fault::Invalid)?;
        require(t.at(i, 1) <= until, Fault::Time)?;
        s.record(t, i)?;
        pending &= !(1 << i)
    }
    s.close(until)?;
    c.emit(s.flow)?;
    for e in s.counts {
        e.write(c)?
    }
    Ok(())
}
