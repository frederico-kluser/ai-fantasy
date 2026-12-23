//! CUL-01. Private decisions and witnessed acts use the same replay.
//! The witness never receives warnings, motives or group affiliations.
mod assessment;
mod decision;
mod evidence;
mod scope;

use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
const LIMIT: usize = 32;

struct Scope {
    who: u32,
    at: u32,
    people: u32,
    since: u32,
    practices: List,
    members: List,
    norms: List,
    occasions: List,
    departures: List,
    links: List,
    care: List,
    ends: List,
    meetings: List,
    history: List,
    trials: List,
    facts: List,
    news: List,
}

struct Index {
    order: [u32; LIMIT],
    n: usize,
}

impl Index {
    fn new() -> Self {
        Self {
            order: [0; LIMIT],
            n: 0,
        }
    }
    fn ordered(&self) -> &[u32] {
        &self.order[..self.n]
    }
    fn insert<K: Ord>(&mut self, i: u32, key: impl Fn(u32) -> K) -> Check {
        require(self.n < LIMIT, Fault::Capacity)?;
        let mut k = self.n;
        let value = key(i);
        while k > 0 && key(self.order[k - 1]) > value {
            self.order[k] = self.order[k - 1];
            k -= 1
        }
        self.order[k] = i;
        self.n += 1;
        Ok(())
    }
    fn emit(&self, c: &mut Call) -> Check {
        c.put(self.n as u32)?;
        for &x in self.ordered() {
            c.put(x)?
        }
        Ok(())
    }
}

impl Scope {
    fn read(c: &mut Call) -> Check<Self> {
        require(c.next()? == 1, Fault::Invalid)?;
        let (who, at, people) = (c.next()?, c.next()?, c.range(1, NONE - 1)?);
        let (cut, opening, end) = (c.next()?, c.next()?, c.next()?);
        let (family, arrival) = (c.next()?, c.next()?);
        let residents = c.table(1)?;
        let since = opening.max(arrival);
        require((since..=end).contains(&at) && at <= cut, Fault::Denied)?;
        require(
            who < family && who < people && find(residents, who).is_some(),
            Fault::Denied,
        )?;
        Ok(Self {
            who,
            at,
            people,
            since,
            practices: c.table(5)?,
            members: c.table(5)?,
            norms: c.table(7)?,
            occasions: c.table(5)?,
            departures: c.table(2)?,
            links: c.table(6)?,
            care: c.table(3)?,
            ends: c.table(2)?,
            meetings: c.table(4)?,
            history: c.table(11)?,
            trials: c.table(13)?,
            facts: c.table(9)?,
            news: c.table(28)?,
        })
    }

    fn replay(&self, c: &mut Call, reader: Option<(u32, u32)>) -> Check {
        let notes = self.notices()?;
        if reader.is_none() {
            c.emit([self.who, self.at])?;
            self.own(c)?;
            c.put(notes.n as u32)?;
            for &i in notes.ordered() {
                self.notice(c, i)?
            }
        }
        let mut acts = Index::new();
        for i in 0..self.occasions.n {
            if self.occasions.at(i, 1) <= self.at {
                acts.insert(i, |j| self.occasions.at(j, 1))?
            }
        }
        for &i in acts.ordered() {
            self.decide(c, i, &notes, reader)?
        }
        c.put(0)
    }
}

fn find(t: List, id: u32) -> Option<u32> {
    (0..t.n).find(|&j| t.at(j, 0) == id)
}
fn on(start: u32, end: u32, at: u32) -> bool {
    start <= at && (end == NONE || at < end)
}

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(
        matches!(code, Rule::Customs | Rule::Witnessed),
        Fault::Unknown,
    )?;
    let s = Scope::read(c)?;
    s.validate()?;
    let reader = if code == Rule::Witnessed {
        let (who, when) = (c.next()?, c.next()?);
        require(when <= s.at, Fault::Denied)?;
        Some((who, when))
    } else {
        None
    };
    s.replay(c, reader)
}
