//! TEC-01. Two fully GPU stages share one private training record.
//! An idea does not grant mastery, and a learned method does not grant a mill.
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
#[derive(Clone, Copy, Default)]
pub(crate) struct Cost {
    pub event: u32,
    pub at: u32,
    pub account: u32,
    pub place: u32,
    pub material: u32,
    pub tool: u32,
    pub amount: u32,
}
pub(crate) struct Study {
    pub base: u32,
    pub alt: u32,
    pub offered: bool,
    pub switching: u32,
    pub worker: u32,
    pub work: u32,
    pub from: u32,
    pub until: u32,
    pub latest: u32,
    pub visits: List,
    pub cut: u32,
    pub ledger_at: u32,
    pub time: u32,
    pub cost: [Cost; 24],
    pub n: usize,
    pub method: u32,
    pub reason: u32,
    pub practice: u32,
    pub opening: Option<List>,
    pub prior: Option<List>,
}
impl Study {
    fn read(c: &mut Call) -> Check<Self> {
        let (base, alt) = (c.range(1, NONE - 1)?, c.range(1, NONE - 1)?);
        let (offered, switching) = (c.range(0, 1)? == 1, c.range(0, 1440)?);
        let (worker, work, from, until) = (c.next()?, c.next()?, c.next()?, c.next()?);
        let (latest, visits) = (c.next()?, c.table(4)?);
        require(base != alt && from < until, Fault::Invalid)?;
        for j in 0..visits.n {
            let v = |k| visits.at(j, k);
            require(v(2) < v(3), Fault::Invalid)?;
            require(
                v(0) != worker || v(2) >= until || v(3) <= from,
                Fault::Denied,
            )?
        }
        Ok(Self {
            base,
            alt,
            offered,
            switching,
            worker,
            work,
            from,
            until,
            latest,
            visits,
            cost: [Cost::default(); 24],
            n: 0,
            ledger_at: 0,
            cut: 0,
            time: 0,
            method: NONE,
            reason: 1,
            practice: NONE,
            opening: None,
            prior: None,
        })
    }
    pub fn publish(&self, c: &mut Call, used: bool) -> Check {
        let (version, minutes) = match self.method {
            NONE => (NONE, NONE),
            id if id == self.alt => (2, 30),
            _ => (1, 60),
        };
        c.emit([
            version,
            self.reason,
            minutes,
            self.practice,
            self.from,
            u32::from(self.offered),
            self.switching,
            self.worker,
            self.work,
            self.method,
            u32::from(used),
        ])
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Research => {
            let alt = c.range(1, NONE - 1)?;
            crate::skill::research(c, alt, None)
        }
        Rule::Milling => {
            let mut study = Study::read(c)?;
            crate::skill::research(c, study.alt, Some(&mut study))?;
            crate::factory::mill(c, &study)
        }
        _ => Err(Fault::Unknown),
    }
}
