//! Whole minutes and batches. The unused remainder is released even
//! for an interrupted shift. Every paid material debit retains its roots.
use super::*;
struct Measure {
    minutes: u32,
    batches: u32,
    consumed: u32,
    released: u32,
    progress: u32,
    results: [[u32; 3]; 2],
    n: usize,
}
impl Measure {
    fn new(j: &Job) -> Check<Self> {
        let minutes = (j.until - j.from) / 60;
        let total = minutes + j.carried;
        let batches = (j.reserved / j.minimum())
            .min(total / j.minutes())
            .min(j.capacity);
        let consumed = batches * j.minimum();
        let released = (j.reserved - consumed)
            .checked_sub(j.loss)
            .ok_or(Fault::Range)?;
        let partial = released >= j.minimum() && j.capacity > batches && j.loss == 0;
        let progress = if partial { total % j.minutes() } else { 0 };
        Ok(Self {
            minutes,
            batches,
            consumed,
            released,
            progress,
            results: [[0; 3]; 2],
            n: 0,
        })
    }
    fn yields(&mut self, j: &Job, m: [u32; 4], efficiency: u32) {
        let (first, weight) = match j.recipe {
            0 => (m[0], efficiency),
            1 => (m[1], 8),
            _ => (m[3], 7),
        };
        if self.batches == 0 || weight == 0 {
            return;
        }
        self.results[0] = [j.output, first, weight * self.batches];
        self.n = 1;
        if j.recipe == 1 {
            self.results[1] = [j.output + 1, m[2], self.batches];
            self.n = 2
        }
    }
    fn write(&self, c: &mut Call, j: &Job, origins: &Lot) -> Check {
        let produced = self.results[0][2] + self.results[1][2];
        c.emit([
            j.work,
            j.recipe,
            j.account,
            j.worker,
            j.place,
            j.from,
            j.until,
            j.input,
            j.tool,
            j.resume,
            j.carried,
            j.capacity,
            j.reserved,
            self.minutes,
            self.batches,
            self.consumed,
            j.loss,
            self.released,
            self.progress,
            self.consumed - produced,
            j.num as u32,
        ])?;
        for &id in &j.operations[..j.num] {
            c.put(id)?
        }
        origins.portions(c)?;
        c.put(self.n as u32)?;
        for &row in &self.results[..self.n] {
            c.emit(row)?
        }
        Ok(())
    }
}
impl Workshop {
    fn consume(&mut self, j: &mut Job, m: &Measure) -> Check<Lot> {
        let debit = m.consumed + j.loss;
        if j.recipe == 0 {
            self.source.amount = self
                .source
                .amount
                .checked_sub(debit)
                .ok_or(Fault::Conflict)?;
            return Ok(Lot::empty());
        }
        let k = find(self.tools()?, j.tool)? as usize;
        self.condition[k] = self.condition[k]
            .checked_sub(m.batches * 1000)
            .ok_or(Fault::Conflict)?;
        let i = self.lots[..self.count]
            .iter()
            .position(|l| l.id == j.input)
            .ok_or(Fault::Funds)?;
        let p = self.pair(j.account, self.lots[i].resource)?;
        self.post(j, j.until)?;
        if debit != 0 {
            self.post(j, j.until)?
        }
        self.free[p] = self.free[p].checked_add(m.released).ok_or(Fault::Funds)?;
        self.lots[i].take(debit)
    }
    fn credit(&mut self, j: &mut Job, input: &Lot, r: &[u32; 3]) -> Check {
        require(self.count < LOTS, Fault::Capacity)?;
        let [id, resource, amount] = *r;
        self.post(j, j.until)?;
        let index = self.pair(j.account, resource)?;
        self.free[index] = self.free[index].checked_add(amount).ok_or(Fault::Funds)?;
        let mut lot = Lot {
            id,
            resource,
            amount,
            owner: j.account,
            place: j.place,
            author: j.worker,
            quality: input.quality,
            condition: input.condition,
            until: input.until,
            ..Lot::empty()
        };
        lot.roots[0] = [id, amount];
        self.lots[self.count] = lot;
        self.count += 1;
        Ok(())
    }
    #[inline(never)]
    pub(super) fn close(&mut self, c: &mut Call, i: usize) -> Check {
        let mut j = self.jobs[i];
        let mut m = Measure::new(&j)?;
        m.yields(&j, self.material, self.source.yield_per_batch);
        let origins = self.consume(&mut j, &m)?;
        for r in &m.results[..m.n] {
            self.credit(&mut j, &origins, r)?
        }
        if self.focus == j.work {
            m.write(c, &j, &origins)?
        }
        j.active = false;
        j.progress = m.progress;
        #[cfg(feature = "milling")]
        {
            j.completed = m.batches
        }
        self.finished[self.done] = j.work;
        self.done += 1;
        self.jobs[i] = j;
        Ok(())
    }
}
