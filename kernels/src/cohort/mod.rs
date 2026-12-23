//! VID-06 and VID-07. Exposure is monotone and independent of the
//! frequency of observations. Only one terminal event can be published.
mod census;
mod estate;
mod hazard;
mod notices;
mod risk;
use crate::{
    draws::Key,
    rules::{Call, Check, Fault, List, NONE, Rule, require},
};
use estate::Books;
const YEAR: u64 = 31536000;
const QUANTILES: u32 = 1 << 24;
fn pair(v: u64) -> [u32; 2] {
    [v as u32, (v >> 32) as u32]
}

struct Plan {
    n: u32,
    id: u32,
    start: u32,
    cut: u32,
    step: u32,
    key: Key,
    prior: List,
    transitions: List,
    episodes: List,
    shocks: List,
    dead: u32,
    offset: u32,
    witness: List,
    news: List,
    books: Books,
}
impl Plan {
    fn read(c: &mut Call) -> Check<Self> {
        let n = c.range(1, 32)?;
        let id = c.range(0, n - 1)?;
        let start = c.next()?;
        let cut = c.range(0, NONE - 1)?;
        require(start <= cut, Fault::Time)?;
        let step = c.range(0, 15)?;
        let key = Key(c.next()?, c.next()?);
        let fact = c.next()?;
        let first = c.next()?;
        let dead = c.next()?;
        require(dead & (1 << id) == 0 && fact >= first, Fault::Duplicate)?;
        let p = Self {
            n,
            id,
            start,
            cut,
            step,
            key,
            dead,
            offset: c.next()?,
            prior: c.table(1)?,
            transitions: c.table(2)?,
            episodes: c.table(5)?,
            shocks: c.table(3)?,
            witness: c.table(1)?,
            news: c.table(3)?,
            books: Books::read(c)?,
        };
        p.validate(fact, first)?;
        p.books.validate(id)?;
        p.validate_news()?;
        Ok(p)
    }
    fn validate(&self, fact: u32, first: u32) -> Check {
        let mut seen = [0; 84];
        let mut count = 0;
        let mut fresh = |x| {
            require(
                x >= first && x < NONE && !seen[..count].contains(&x),
                Fault::Duplicate,
            )?;
            require(
                !(0..self.prior.n).any(|i| self.prior.at(i, 0) == x),
                Fault::Duplicate,
            )?;
            require(count < seen.len(), Fault::Capacity)?;
            seen[count] = x;
            count += 1;
            Ok(())
        };
        fresh(fact)?;
        for l in [self.books.jobs, self.shocks, self.episodes] {
            for i in 0..l.n {
                fresh(l.at(i, 0))?
            }
        }
        self.validate_timeline()
    }

    fn validate_timeline(&self) -> Check {
        for i in 0..self.episodes.n {
            let f = |k| self.episodes.at(i, k);
            require(
                f(1) == self.id && (1..=3).contains(&f(2)) && f(3) < f(4),
                Fault::Invalid,
            )?
        }
        for i in 0..self.shocks.n {
            require(
                self.shocks.at(i, 1) >= self.start && matches!(self.shocks.at(i, 2), 4 | 5),
                Fault::Invalid,
            )?
        }
        let mut prev = (self.start, self.step);
        for i in 0..self.transitions.n {
            let next = (self.transitions.at(i, 0), self.transitions.at(i, 1));
            require(
                next.0 >= prev.0 && next.1 > prev.1 && next.1 < 16,
                Fault::Time,
            )?;
            prev = next
        }
        Ok(())
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Threshold => {
            let q = c.range(0, QUANTILES - 1)?;
            c.emit(pair(YEAR * u64::from(hazard::units(q))))
        }
        Rule::Thresholds => {
            let i = c.range(0, QUANTILES - 1)?;
            let n = c.range(1, 220.min(QUANTILES - i))?;
            for j in i..i + n {
                c.put(hazard::units(j))?
            }
            Ok(())
        }
        Rule::Census => census::run(c),
        Rule::Mortality => {
            let p = Plan::read(c)?;
            let end = p.expose(c)?;
            p.books.close(c, &p, end)?;
            p.publish(c, end)
        }
        _ => Err(Fault::Unknown),
    }
}
