//! The immutable prefix replays from booking. A missing hold, refusal
//! or a material private update closes the plan without a new charge.
use super::*;
pub(super) struct Run {
    pub who: Owner,
    pub goal: u32,
    pub deadline: u32,
    pub steps: List,
    pub at: u32,
    pub status: u32,
    pub paid: u32,
    pub n: u32,
    pub success: [[u32; 5]; 3],
    pub holds: [[u32; 5]; 4],
    pub held: usize,
    pub prior: Option<[u32; 8]>,
}
struct Attempt {
    kind: u32,
    t: u32,
    op: u32,
    from: u32,
    until: u32,
    terms: [u32; 3],
    access: u32,
    trained: bool,
    removed: [u32; 3],
    views: List,
}
fn check_time(c: &mut Call, owner: u32, now: u32) -> Check<(u32, u32)> {
    require(c.next()? == owner, Fault::Time)?;
    let t = c.next()?;
    require(t >= now, Fault::Time)?;
    let base = c.range(0, NONE - 4)?;
    Ok((t, base))
}
impl Attempt {
    fn read(c: &mut Call, r: &Run, stock: &Stock) -> Check<Self> {
        require(r.status == 0 && r.n < r.steps.n, Fault::Time)?;
        let kind = c.range(0, 2)?;
        let (t, op) = check_time(c, r.who.id, r.at.max(stock.time))?;
        require(
            [c.next()?, c.next()?] == fingerprint::digest(r),
            Fault::Time,
        )?;
        let step = c.next()?;
        require(kind != 0 || step == r.steps.at(r.n, 0), Fault::Time)?;
        let (from, until) = (c.next()?, c.next()?);
        let terms = [c.next()?, c.next()?, c.next()?];
        let (access, trained) = (c.range(0, 3)?, c.range(0, 1)? == 1);
        let removed = [c.next()?, c.next()?, c.next()?];
        Ok(Self {
            kind,
            t,
            op,
            from,
            until,
            terms,
            access,
            trained,
            removed,
            views: c.table(6)?,
        })
    }
    fn news(&self, r: &Run) -> Check<Option<(u32, u32, u32)>> {
        let l = self.views;
        for i in r.n..r.steps.n {
            let topic = r.steps.at(i, 3);
            if topic == 0 {
                continue;
            }
            let mut matches = (0..l.n).filter(|&j| l.at(j, 0) == topic);
            let j = matches.next().ok_or(Fault::Denied)?;
            require(
                matches.next().is_none() && l.at(j, 1) == r.who.id,
                Fault::Denied,
            )?;
            require(l.at(j, 2) == self.t && l.at(j, 5) <= self.t, Fault::Denied)?;
            let v = l.at(j, 3);
            if v == NONE || v == r.steps.at(i, 4) {
                continue;
            }
            let latest = l.at(j, 4);
            require(latest != NONE && latest <= l.at(j, 5), Fault::Denied)?;
            if latest > r.who.at {
                return Ok(Some((i, 7, v)));
            }
        }
        Ok(None)
    }
    fn refusal(&self, r: &Run, stock: &Stock) -> Option<u32> {
        if self.access != 0 {
            return Some(self.access + 3);
        }
        if !self.trained {
            return Some(3);
        }
        let terms = core::array::from_fn(|k| r.steps.at(r.n, 7 + k as u32));
        if terms != self.terms || terms[1] != NONE && stock.account(terms[1]).is_none() {
            return Some(2);
        }
        let before = if r.n == 0 {
            r.who.at
        } else {
            r.success[r.n as usize - 1][0]
        };
        let elapsed = self.t.checked_sub(self.from);
        if self.from < before || self.t > self.until || elapsed != Some(r.steps.at(r.n, 1)) {
            return Some(1);
        }
        None
    }
    fn stop(&self, r: &Run, stock: &Stock, missing: bool) -> Check<Option<(u32, u32, u32)>> {
        let here = |why| Some((r.n, why, NONE));
        if missing {
            return Ok(here(0));
        }
        if self.kind == 2 {
            return Ok(here(8));
        }
        let start = r.n + u32::from(self.kind == 0);
        let time = (start..r.steps.n)
            .map(|i| u64::from(r.steps.at(i, 1)))
            .sum::<u64>();
        if time + u64::from(self.t) > u64::from(r.deadline) {
            return Ok(here(1));
        }
        let news = self.news(r)?;
        if news.is_some() || self.kind != 0 {
            return Ok(news);
        }
        Ok(self.refusal(r, stock).and_then(here))
    }
}
impl Run {
    fn read(c: &mut Call) -> Check<Self> {
        let who = Owner {
            id: c.next()?,
            at: c.next()?,
            account: c.next()?,
            coin: c.next()?,
        };
        let (goal, deadline, steps) = (c.next()?, c.next()?, c.table(16)?);
        require((1..=3).contains(&steps.n), Fault::Invalid)?;
        who.validate(steps)?;
        Self::check_links(goal, steps)?;
        let prior = if c.range(0, 1)? == 0 {
            None
        } else {
            let mut row = [0; 8];
            for word in &mut row {
                *word = c.next()?
            }
            require(row[5] <= 8, Fault::Invalid)?;
            Some(row)
        };
        Ok(Self {
            who,
            goal,
            deadline,
            steps,
            at: who.at,
            status: 0,
            paid: 0,
            n: 0,
            success: [[0; 5]; 3],
            holds: [[0; 5]; 4],
            held: 0,
            prior,
        })
    }

    fn check_links(goal: u32, steps: List) -> Check {
        let mut needs = NONE;
        for i in 0..steps.n {
            require(
                steps.at(i, 13) == goal && steps.at(i, 14) == needs,
                Fault::Invalid,
            )?;
            needs = steps.at(i, 15);
            require((needs == NONE) == (i + 1 == steps.n), Fault::Invalid)?
        }
        Ok(())
    }
    pub fn abandon(&mut self, i: u32, reason: u32, observed: u32) {
        self.status = 2;
        self.prior = Some([
            self.at,
            self.goal,
            self.steps.at(0, 0),
            self.steps.at(i, 0),
            self.steps.at(i, 12),
            reason,
            observed,
            self.paid,
        ])
    }
    fn advance(&mut self, c: &mut Call, stock: &mut Stock) -> Check {
        let cmd = Attempt::read(c, self, stock)?;
        let [op, hold, quantity] = cmd.removed;
        let missing = stock.removed(self, op, hold, quantity)?;
        self.at = cmd.t;
        if let Some((i, why, observed)) = cmd.stop(self, stock, missing)? {
            self.abandon(i, why, observed);
            stock.settle(self, cmd.op, 0)?;
        } else if cmd.kind == 0 {
            self.status = u32::from(self.n + 1 == self.steps.n);
            let price = self.steps.at(self.n, 7);
            let paid = stock.settle(self, cmd.op, price)?;
            self.success[self.n as usize] =
                [self.at, cmd.from, self.steps.at(self.n, 0), price, paid];
            self.paid = self.paid.checked_add(price).ok_or(Fault::Range)?;
            self.n += 1
        }
        Ok(())
    }
    fn write(&self, c: &mut Call) -> Check {
        c.emit([self.status, self.at, self.paid])?;
        c.emit(fingerprint::digest(self))?;
        c.put(self.held as u32)?;
        for &hold in &self.holds[..self.held] {
            c.emit(hold)?
        }
        c.put(self.n)?;
        for &event in &self.success[..self.n as usize] {
            c.emit(event)?
        }
        if let Some(row) = self.prior {
            c.put(1)?;
            c.emit(row)
        } else {
            c.put(0)
        }
    }
}
pub(super) fn execute(c: &mut Call) -> Check {
    let mut run = Run::read(c)?;
    let revision = [c.next()?, c.next()?];
    let mut stock = Stock::read(c, &run)?;
    let (t, base) = check_time(c, run.who.id, stock.time)?;
    require(
        t == run.at && [c.next()?, c.next()?] == revision,
        Fault::Time,
    )?;
    stock.reserve(&mut run, base)?;
    let n = c.range(0, 13)?;
    for _ in 0..n {
        run.advance(c, &mut stock)?
    }
    run.write(c)?;
    stock.write(c)
}
