//! Bind work IDs to admitted stays and sponsors, keeping payment IDs
//! distinct from every later material operation.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Job {
    pub work: u32,
    pub recipe: u32,
    pub requested: u32,
    pub output: u32,
    pub resume: u32,
    pub loss: u32,
    pub input: u32,
    pub tool: u32,
    pub from: u32,
    pub until: u32,
    pub fast: bool,
    #[cfg(feature = "milling")]
    pub completed: u32,
    pub worker: u32,
    pub place: u32,
    pub account: u32,
    pub reserved: u32,
    pub capacity: u32,
    pub carried: u32,
    pub active: bool,
    pub progress: u32,
    pub operations: [u32; 5],
    pub num: usize,
}
impl Job {
    pub const fn empty() -> Self {
        Self {
            work: 0,
            recipe: 0,
            requested: 0,
            output: 0,
            resume: NONE,
            loss: 0,
            input: 0,
            tool: NONE,
            from: 0,
            until: 0,
            fast: false,
            #[cfg(feature = "milling")]
            completed: 0,
            worker: 0,
            place: 0,
            account: 0,
            reserved: 0,
            capacity: 0,
            carried: 0,
            active: false,
            progress: 0,
            operations: [0; 5],
            num: 0,
        }
    }
    fn new(orders: List, i: u32, stays: List, source: u32) -> Check<Self> {
        let work = orders.at(i, 0);
        let k = find(stays, work).map_err(|_| Fault::Denied)?;
        let recipe = orders.at(i, 1);
        let from = stays.at(k, 1);
        let stop = orders.at(i, 5);
        let until = if stop == NONE { stays.at(k, 2) } else { stop };
        require(from < until && until <= stays.at(k, 2), Fault::Denied)?;
        require(orders.at(i, 2) > 0 && recipe <= 2, Fault::Invalid)?;
        require(stop != NONE || orders.at(i, 6) == 0, Fault::Invalid)?;
        let input = if recipe == 0 { source } else { orders.at(i, 7) };
        Ok(Self {
            work,
            recipe,
            requested: orders.at(i, 2),
            output: orders.at(i, 3),
            resume: orders.at(i, 4),
            loss: orders.at(i, 6),
            input,
            tool: orders.at(i, 8),
            from,
            until,
            worker: stays.at(k, 3),
            place: stays.at(k, 4),
            account: stays.at(k, 5),
            ..Self::empty()
        })
    }
    pub fn group(&self) -> (u32, u32, u32) {
        (self.from, self.account, self.recipe)
    }
    pub fn minimum(&self) -> u32 {
        if self.recipe == 2 { 8 } else { 10 }
    }
    pub fn minutes(&self) -> u32 {
        if self.recipe == 1 && !self.fast {
            60
        } else {
            30
        }
    }
    fn outputs(&self) -> Check<core::ops::RangeInclusive<u32>> {
        let end = self
            .output
            .checked_add(u32::from(self.recipe == 1))
            .ok_or(Fault::Invalid)?;
        Ok(self.output..=end)
    }
}
impl Workshop {
    fn offers(&mut self, t: List, prior: List, blocked: List) -> Check {
        for i in 0..prior.n {
            self.operation = self.operation.max(1 + u64::from(prior.at(i, 0)))
        }
        for i in 0..t.n {
            let (id, op) = (t.at(i, 0), t.at(i, 1));
            require(t.at(i, 2) == (self.day + 1) * 86400, Fault::Denied)?;
            require(
                find(blocked, id).is_err() && find(prior, op).is_err(),
                Fault::Denied,
            )?;
            require(
                !(0..i).any(|j| t.at(j, 0) == id || t.at(j, 1) == op),
                Fault::Denied,
            )?;
            self.operation = self.operation.max(1 + u64::from(op))
        }
        Ok(())
    }
    fn validate_stays(&self, s: List, offers: List) -> Check {
        for i in 0..s.n {
            let (from, until) = (s.at(i, 1), s.at(i, 2));
            require(
                (self.hired || find(offers, s.at(i, 0)).is_ok()) && find(s, s.at(i, 0))? == i,
                Fault::Denied,
            )?;
            require(
                from >= self.start && until <= (self.day + 1) * 86400 && from < until,
                Fault::Denied,
            )?;
            let overlap = |j| s.at(j, 3) == s.at(i, 3) && s.at(j, 1) < until && s.at(j, 2) > from;
            require(!(0..i).any(overlap), Fault::Denied)?;
        }
        Ok(())
    }
    fn insert(&mut self, j: Job, taken: List) -> Check {
        for id in j.outputs()? {
            require(find(taken, id).is_err(), Fault::Conflict)?;
            for prev in &self.jobs[..self.n] {
                require(!prev.outputs()?.contains(&id), Fault::Conflict)?
            }
        }
        require(
            !self.jobs[..self.n].iter().any(|p| p.work == j.work),
            Fault::Denied,
        )?;
        let mut k = self.n;
        while k > 0 {
            let prev = self.jobs[k - 1];
            if (prev.group(), prev.work) < (j.group(), j.work) {
                break;
            }
            self.jobs[k] = prev;
            k -= 1
        }
        self.jobs[k] = j;
        self.n += 1;
        Ok(())
    }
    pub(super) fn bind(&mut self, c: &mut Call, _study: Option<&Study>) -> Check {
        let prior = c.table(1)?;
        let taken = c.table(1)?;
        let blocked = c.table(1)?;
        self.open(c, taken)?;
        let offers = c.table(3)?;
        let stays = c.table(6)?;
        let orders = c.table(9)?;
        require(orders.n <= JOBS as u32, Fault::Capacity)?;
        if self.hired {
            require(offers.n == 0 && orders.n == stays.n, Fault::Invalid)?;
        }
        #[cfg(feature = "milling")]
        if let Some(input) = _study {
            self.distinct(input, offers, prior)?
        }
        self.offers(offers, prior, blocked)?;
        self.validate_stays(stays, offers)?;
        for i in 0..orders.n {
            self.insert(Job::new(orders, i, stays, self.source.id)?, taken)?
        }
        Ok(())
    }
}
