//! Ancestors form a directed acyclic graph. Parents can have larger ids
//! than their children. Derive sensitivities in dependency order.
use super::*;
pub(super) struct Graph<'a> {
    pub calendar: &'a Calendar,
    pub n: u32,
    pub dates: [i64; 32],
    pub parents: [u32; 32],
    edges: [u32; 32],
}
impl Graph<'_> {
    pub fn edge(&mut self, a: u32, b: u32) -> Check {
        let mut todo = 1u32 << b;
        let mut seen = 0;
        while todo != 0 {
            let i = todo.trailing_zeros();
            require(i != a, Fault::Cycle)?;
            seen |= 1 << i;
            todo = (todo | self.edges[i as usize]) & !seen
        }
        self.edges[a as usize] |= 1 << b;
        Ok(())
    }
    pub fn adult(&self, id: u32, t: i64) -> Check {
        let born = self.dates[id as usize];
        require(t != UNKNOWN && born != UNKNOWN, Fault::Denied)?;
        require(position(self.calendar, born, t, NONE)? >= 7, Fault::Denied)
    }
    fn ancestry(&mut self, links: List) -> Check {
        for i in 0..links.n {
            let (a, b) = (links.at(i, 0), links.at(i, 1));
            require(a < self.n && b < self.n, Fault::Missing)?;
            let p = self.parents[b as usize];
            require(p & (1 << a) == 0, Fault::Duplicate)?;
            require(p.count_ones() < 2, Fault::Capacity)?;
            self.edge(a, b)?;
            self.parents[b as usize] = p | (1 << a)
        }
        for i in 0..links.n {
            self.adult(links.at(i, 0), self.dates[links.at(i, 1) as usize])?
        }
        Ok(())
    }
    fn axis(&self, c: &mut Call, id: u32, key: Key, tag: u32) -> Check {
        let mut values = [0u32; 32];
        let mut pending = mask(self.n);
        while pending != 0 {
            let i = members(pending)
                .find(|&j| self.parents[j as usize] & pending == 0)
                .ok_or(Fault::Cycle)?;
            let mut parents = members(self.parents[i as usize]).map(|p| values[p as usize]);
            let origin = (parents.next().unwrap_or(5000) + parents.next().unwrap_or(5000)) / 2;
            let t = self.dates[i as usize].max(0) as u32;
            let r = key
                .draw([0x40000001, tag, i, t], 10001, 64)
                .ok_or(Fault::Rejected)?;
            let result = (origin + r.value) / 2;
            if i == id {
                return c.emit([origin, r.word, r.attempt, r.value, result]);
            }
            values[i as usize] = result;
            pending &= !(1 << i)
        }
        Err(Fault::Missing)
    }
}
pub(super) fn run(c: &mut Call, calendar: &Calendar, key: Key, since: u32, until: u32) -> Check {
    let at = c.next()?;
    let id = c.next()?;
    let born = c.table(2)?;
    require((1..=32).contains(&born.n), Fault::Capacity)?;
    require(id < born.n && at >= since && at <= until, Fault::Missing)?;
    let mut g = Graph {
        calendar,
        n: born.n,
        dates: [0; 32],
        parents: [0; 32],
        edges: [0; 32],
    };
    for i in 0..born.n {
        g.dates[i as usize] = birth(born, i, until)?
    }
    require(g.dates[id as usize] <= at as i64, Fault::Missing)?;
    g.ancestry(c.table(2)?)?;
    let events = c.table(5)?;
    let mut view = roles::at(&mut g, events, [since, at, until], id)?;
    view[0] = g.parents[id as usize];
    for i in 0..born.n {
        if g.parents[i as usize] & (1 << id) != 0 && g.dates[i as usize] <= at as i64 {
            view[1] |= 1 << i
        }
    }
    c.emit(view)?;
    g.axis(c, id, key, 40)?;
    g.axis(c, id, key, 41)
}
