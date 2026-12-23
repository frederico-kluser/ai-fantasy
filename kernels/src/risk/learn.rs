//! Only the first direct trial of each cause can be recalled.
use super::*;
pub(super) struct Past {
    rows: List,
    order: [u32; 48],
    n: usize,
}
#[derive(Default)]
pub(super) struct Estimate {
    topic: u32,
    version: u32,
    prior: u32,
    chance: u32,
    hits: u32,
    causes: [u32; 16],
    n: usize,
}
impl Estimate {
    pub fn write(self, c: &mut Call) -> Check {
        if self.topic == 0 {
            return c.put(0);
        }
        c.emit([
            1,
            self.topic,
            self.version,
            self.prior,
            self.chance,
            self.hits,
            self.n as u32,
        ])?;
        for &cause in &self.causes[..self.n] {
            c.put(cause)?
        }
        Ok(())
    }
}
impl Past {
    pub fn read(c: &mut Call, p: &Policy) -> Check<Self> {
        let l = c.table(5)?;
        let mut s = Self {
            rows: l,
            order: [0; 48],
            n: 0,
        };
        let key = |i| (l.at(i, 0), l.at(i, 1));
        for i in 0..l.n {
            if l.at(i, 4) != 1 || l.at(i, 0) > p.at || (1..4).any(|k| l.at(i, k) == 0) {
                continue;
            }
            let mut j = s.n;
            require(j < s.order.len(), Fault::Capacity)?;
            while j > 0 && key(s.order[j - 1]) > key(i) {
                s.order[j] = s.order[j - 1];
                j -= 1
            }
            s.order[j] = i;
            s.n += 1
        }
        s.dedup()?;
        Ok(s)
    }
    fn dedup(&mut self) -> Check {
        let l = self.rows;
        let mut n = 0;
        for j in 0..self.n {
            let i = self.order[j];
            let known = self.order[..n].iter().find(|&&k| l.at(k, 1) == l.at(i, 1));
            if let Some(&k) = known {
                require(
                    l.at(k, 2) == l.at(i, 2) && l.at(k, 3) == l.at(i, 3),
                    Fault::Denied,
                )?
            } else {
                self.order[n] = i;
                n += 1
            }
        }
        self.n = n;
        Ok(())
    }
    fn estimate(&self, query: [u32; 3], limit: u32) -> Estimate {
        let [topic, version, prior] = query;
        let mut e = Estimate {
            topic,
            version,
            prior,
            ..Estimate::default()
        };
        let l = self.rows;
        for &i in self.order[..self.n].iter().rev() {
            if l.at(i, 2) != topic {
                continue;
            }
            e.causes[e.n] = l.at(i, 1);
            e.n += 1;
            e.hits += u32::from(l.at(i, 3) == version);
            if e.n as u32 == limit {
                break;
            }
        }
        if e.n == 0 && prior == NONE {
            return Estimate::default();
        }
        e.chance = if e.n == 0 {
            prior
        } else {
            10000 * (e.hits + 1) / (e.n as u32 + 2)
        };
        e
    }
    fn question(a: &Action, p: &Policy) -> Option<[u32; 3]> {
        if a.source == WAIT {
            return (p.wait[0] > 0).then_some([p.wait[0], p.wait[1], NONE]);
        }
        let g = a.gates;
        let binary = a.n == 2 && a.events[0][1] == 1 && a.events[1][1] == 2;
        if g.n != 1 || !binary || g.at(0, 3) != 0 {
            return None;
        }
        Some([g.at(0, 0), g.at(0, 1), g.at(0, 2)])
    }
    pub fn learn(&self, a: &mut Action, p: &Policy) -> Check<Estimate> {
        if a.score == EMPTY {
            return Ok(Estimate::default());
        }
        let e = Self::question(a, p)
            .map(|q| self.estimate(q, p.recall))
            .unwrap_or_default();
        if e.topic != 0 && a.source == WAIT {
            let loss = (a.score as i32)
                .checked_add(p.wait[2] as i32)
                .ok_or(Fault::Range)? as u32;
            a.events[0] = [0, 1, 10000 - e.chance, loss, loss, 0];
            a.events[1] = [0, 2, e.chance, a.score, a.score, 0];
            a.n = 2
        } else if e.topic != 0 {
            a.events[0][2] = 10000 - e.chance;
            a.events[1][2] = e.chance
        } else if a.n == 0 {
            a.events[0] = [0, 0, 10000, a.score, a.score, 0];
            a.n = 1
        }
        Ok(e)
    }
}
