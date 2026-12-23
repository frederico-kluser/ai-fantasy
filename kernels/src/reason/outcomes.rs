//! The agenda keeps its original order. Only expansion priority uses
//! score, deadline and position, so stable ties survive projection.
use super::*;
use project::{Path, Reader};
const EMPTY: u32 = i32::MIN as u32;
const N: usize = 32;
struct Search {
    r: Reader,
    until: u32,
    depth: u32,
    width: u32,
    detail: bool,
    prior: u32,
    b: Budget,
}
impl Search {
    fn read(c: &mut Call) -> Check<Self> {
        let (id, t, until) = (c.next()?, c.next()?, c.next()?);
        let person = Person::read(c, id, t)?;
        let capacity = person
            .intelligence
            .min(c.range(0, 10000)?)
            .saturating_sub(c.range(0, 10000)?);
        let depth = 1 + u32::from(capacity >= 3500) + u32::from(capacity >= 7000);
        let width = 2 + capacity * 4 / 10000;
        let b = Budget::new(person.limit.min(4 + capacity * 60 / 10000));
        let detail = c.range(0, 1)? == 1;
        let prior = c.next()?;
        require(t <= until && (prior == NONE || prior < t), Fault::Denied)?;
        let r = Reader {
            person,
            topics: c.table(2)?,
            cues: c.table(7)?,
        };
        Ok(Self {
            r,
            until,
            depth,
            width,
            b,
            detail,
            prior,
        })
    }
}
struct Options {
    scores: List,
    rows: [[u32; 2]; N],
    steps: [Option<List>; N],
    order: [u32; N],
    spent: [u32; N],
    n: usize,
}
impl Options {
    fn read(c: &mut Call, search: &Search) -> Check<Self> {
        let scores = c.table(5)?;
        require(scores.n <= N as u32, Fault::Capacity)?;
        let mut s = Self {
            scores,
            rows: [[0; 2]; N],
            steps: [None; N],
            order: [0; N],
            spent: [0; N],
            n: 0,
        };
        for i in 0..scores.n {
            let v = scores.at(i, 2);
            require(
                v == EMPTY || (v as i32).unsigned_abs() < 2_000_000_000,
                Fault::Range,
            )?;
            require(
                scores.at(i, 0) <= 8 && scores.at(i, 4) <= search.until,
                Fault::Invalid,
            )?;
            s.rows[i as usize] = [if v == EMPTY { 7 } else { 6 }, v];
        }
        let n = c.range(0, 64)?;
        for _ in 0..n {
            let (src, id, steps) = (c.next()?, c.next()?, c.table(7)?);
            require(src <= 2, Fault::Invalid)?;
            let i = (0..scores.n)
                .find(|&i| scores.at(i, 0) == src && scores.at(i, 1) == id)
                .ok_or(Fault::Invalid)?;
            project::validate(steps, search.r.person, scores.at(i, 3))?;
            require(s.steps[i as usize].replace(steps).is_none(), Fault::Invalid)?;
            if scores.at(i, 2) != EMPTY {
                s.insert(i)
            }
        }
        Ok(s)
    }
    fn key(&self, i: u32) -> (i32, u32, u32) {
        (-(self.scores.at(i, 2) as i32), self.scores.at(i, 4), i)
    }
    fn insert(&mut self, i: u32) {
        let mut j = self.n;
        while j > 0 && self.key(i) < self.key(self.order[j - 1]) {
            self.order[j] = self.order[j - 1];
            j -= 1
        }
        self.order[j] = i;
        self.n += 1
    }
    fn best(&self) -> Check<[u32; 3]> {
        let l = self.scores;
        let mut best = [0, 0, EMPTY];
        for i in 0..l.n {
            let value = self.rows[i as usize][1];
            if value as i32 > best[2] as i32 {
                best = [l.at(i, 0), l.at(i, 1), value]
            }
        }
        require(best[2] != EMPTY, Fault::Denied)?;
        Ok(best)
    }
    fn forecast(&mut self, s: &mut Search, select: u32) -> Check<Path> {
        let mut projection = Path::default();
        let l = self.scores;
        for j in 0..self.n {
            let i = self.order[j];
            let k = i as usize;
            if j as u32 >= s.width - 1 {
                self.rows[k][0] = 8;
                continue;
            }
            let steps = self.steps[k].ok_or(Fault::Invalid)?;
            let base = s.b.used();
            let option = [l.at(i, 2), l.at(i, 4)];
            match Path::explore(s.r, &mut s.b, steps, s.depth, option) {
                Ok(path) => {
                    self.rows[k] = path.estimate();
                    if i == select {
                        projection = path
                    }
                }
                Err(INVALID) => return Err(Fault::Denied),
                Err(reason) => {
                    s.b.discarded += 1;
                    self.rows[k][0] = reason
                }
            }
            self.spent[k] = s.b.used() - base;
        }
        Ok(projection)
    }
    fn write(&self, c: &mut Call, detail: bool) -> Check {
        let l = self.scores;
        c.put(l.n)?;
        for row in &self.rows[..l.n as usize] {
            c.emit(*row)?
        }
        if !detail {
            return c.put(0);
        }
        c.put(self.n as u32)?;
        for &i in &self.order[..self.n] {
            c.emit([
                l.at(i, 0),
                l.at(i, 1),
                l.at(i, 4),
                self.spent[i as usize],
                self.rows[i as usize][0],
            ])?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut s = Search::read(c)?;
    let mut options = Options::read(c, &s)?;
    let prior = c.table(7)?;
    let select = c.next()?;
    require(select == NONE || select < options.scores.n, Fault::Invalid)?;
    require(prior.n == 0 || s.prior != NONE, Fault::Denied)?;
    c.emit(options.best()?)?;
    let path = options.forecast(&mut s, select)?;
    c.emit(options.best()?)?;
    c.emit([s.depth, s.width, s.b.limit])?;
    s.b.write(c)?;
    options.write(c, s.detail)?;
    s.r.surprises(c, prior, s.prior)?;
    path.write(c)
}
