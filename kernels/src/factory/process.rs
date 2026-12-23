//! A reservation consumes availability immediately. Resumed minutes
//! transfer only after the new shift wins its resource.
use super::*;
impl Workshop {
    fn shuffle(&mut self, start: usize, end: usize) -> Check {
        let (at, entity, recipe) = self.jobs[start].group();
        for i in (start + 1..end).rev() {
            let pos = (end - 1 - i) as u32;
            let bound = (i - start + 1) as u32;
            let address = [
                0x40000004 | (pos << 8),
                ((recipe + 1) << 8) | 58,
                entity,
                at,
            ];
            let r = self.key.draw(address, bound, 64).ok_or(Fault::Rejected)?;
            self.draws[self.used] = [
                at,
                entity,
                recipe + 1,
                pos,
                bound,
                r.word,
                r.attempt,
                r.value,
            ];
            self.used += 1;
            self.jobs.swap(start + r.value as usize, i)
        }
        Ok(())
    }
    fn prior(&self, j: &Job) -> Check<Option<usize>> {
        require(j.loss <= j.requested, Fault::Range)?;
        if j.resume == NONE {
            return Ok(None);
        }
        let k = self.jobs[..self.n]
            .iter()
            .position(|p| p.work == j.resume && p.progress > 0)
            .ok_or(Fault::Time)?;
        let p = &self.jobs[k];
        require(
            p.recipe == j.recipe && p.account == j.account && p.worker == j.worker,
            Fault::Time,
        )?;
        require(
            j.recipe == 0 || p.input == j.input && p.tool == j.tool,
            Fault::Time,
        )?;
        Ok(Some(k))
    }
    fn held(&self, j: &Job) -> Check<u32> {
        let same = |p: &&Job| p.active && (p.recipe == 0) == (j.recipe == 0) && p.input == j.input;
        self.jobs[..self.n]
            .iter()
            .filter(same)
            .try_fold(0_u32, |sum, p| {
                sum.checked_add(p.reserved).ok_or(Fault::Conflict)
            })
    }
    fn natural(&self, j: &mut Job) -> Check<u32> {
        let s = &self.source;
        if j.place != s.place || j.account != s.account {
            return Ok(1);
        }
        if j.from < s.from || j.until > s.until {
            return Ok(0);
        }
        let remaining = s.amount.checked_sub(self.held(j)?).ok_or(Fault::Conflict)?;
        j.capacity = remaining / 10;
        j.reserved = remaining.min(j.requested);
        Ok(NONE)
    }
    fn physical(&self, j: &mut Job) -> Check<u32> {
        let t = self.tools()?;
        let Ok(k) = find(t, j.tool) else { return Ok(2) };
        let available = if t.at(k, 4) == NONE || t.at(k, 6) <= j.from {
            t.at(k, 2) == j.worker
        } else {
            t.at(k, 4) == j.worker && t.at(k, 5) <= j.from && t.at(k, 6) >= j.until
        };
        if !available || t.at(k, 1) != j.place {
            return Ok(2);
        }
        j.capacity = self.condition[k as usize] / 1000;
        if j.capacity == 0 {
            return Ok(3);
        }
        let Some(a) = self.lots[..self.count].iter().find(|p| p.id == j.input) else {
            return Ok(1);
        };
        if a.resource != self.material[j.recipe as usize - 1]
            || a.owner != j.account
            || a.place != j.place
        {
            return Ok(1);
        }
        if a.condition == 0 || a.until <= j.until {
            return Ok(1);
        }
        let free = self.free[self.pair(a.owner, a.resource)?];
        let remaining = a.amount.checked_sub(self.held(j)?).ok_or(Fault::Conflict)?;
        j.reserved = free.min(remaining).min(j.requested);
        Ok(NONE)
    }
    fn begin(&mut self, k: usize) -> Check {
        let mut j = self.jobs[k];
        let resume = self.prior(&j)?;
        let reason = if j.recipe == 0 {
            self.natural(&mut j)?
        } else {
            self.physical(&mut j)?
        };
        if reason != NONE || j.reserved < j.minimum() {
            self.refused[self.failures] = [j.work, j.from, if reason == NONE { 1 } else { reason }];
            self.failures += 1;
            return Ok(());
        }
        if j.recipe != 0 {
            let p = self.pair(j.account, self.material[j.recipe as usize - 1])?;
            self.free[p] -= j.reserved;
            self.next = self.next.checked_add(1).ok_or(Fault::Funds)?;
            self.post(&mut j, self.jobs[k].from)?
        }
        if let Some(i) = resume {
            j.carried = self.jobs[i].progress;
            self.jobs[i].progress = 0
        }
        j.active = true;
        self.jobs[k] = j;
        Ok(())
    }
    fn finish(&mut self, c: &mut Call, through: u32) -> Check {
        loop {
            let mut active =
                (0..self.n).filter(|&i| self.jobs[i].active && self.jobs[i].until <= through);
            let Some(i) = active
                .by_ref()
                .min_by_key(|&i| (self.jobs[i].until, self.jobs[i].work))
            else {
                return Ok(());
            };
            self.close(c, i)?
        }
    }
    pub(super) fn run(&mut self, c: &mut Call) -> Check {
        if JOBS == 1 {
            if self.n == 1 {
                self.begin(0)?;
                if self.jobs[0].active {
                    self.close(c, 0)?
                }
            }
            return Ok(());
        }
        let mut k = 0;
        while k < self.n {
            self.finish(c, self.jobs[k].from)?;
            let mut end = k + 1;
            while end < self.n && self.jobs[end].group() == self.jobs[k].group() {
                end += 1
            }
            self.shuffle(k, end)?;
            for i in k..end {
                self.begin(i)?
            }
            k = end;
        }
        self.finish(c, NONE)
    }
}
