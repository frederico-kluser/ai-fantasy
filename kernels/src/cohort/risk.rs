//! Split only at true rate changes. A shock at the terminal second
//! takes precedence over the otherwise weighted background cause.
use super::{Call, Check, Fault, NONE, Plan, QUANTILES, YEAR, hazard, pair, require};

const BASE: [u32; 16] = [
    120000, 20000, 18000, 15000, 15000, 18000, 25000, 40000, 40000, 100000, 240000, 400000, 660000,
    1100000, 1800000, 3000000,
];
#[derive(Default, Clone, Copy)]
struct Segment {
    from: u32,
    until: u32,
    step: u32,
    rates: [u32; 4],
}
impl Segment {
    fn rate(self) -> u32 {
        self.rates.iter().sum()
    }
    fn write(self, c: &mut Call) -> Check {
        c.emit([self.from, self.until, self.step])?;
        c.emit(self.rates)
    }
}
impl Plan {
    fn segment(&self, from: u32, end: u32) -> Segment {
        let mut step = self.step;
        let mut until = end;
        for i in 0..self.transitions.n {
            let at = self.transitions.at(i, 0);
            if at <= from {
                step = self.transitions.at(i, 1)
            } else {
                until = until.min(at)
            }
        }
        let mut rates = [BASE[step as usize], 0, 0, 0];
        for i in 0..self.episodes.n {
            let v = |k| self.episodes.at(i, k);
            if v(3) > from {
                until = until.min(v(3))
            } else if v(4) > from {
                until = until.min(v(4));
                let k = v(2) as usize;
                rates[k] = [0, 200000, 350000, 500000][k]
            }
        }
        Segment {
            from,
            until,
            step,
            rates,
        }
    }
    fn shock(&self, c: &mut Call, at: u32) -> Check {
        let mut order = [0; 80];
        let mut n = 0;
        for i in 0..self.shocks.n {
            if self.shocks.at(i, 1) != at {
                continue;
            }
            require(n < order.len(), Fault::Capacity)?;
            let mut j = n;
            while j > 0 && self.shocks.at(order[j - 1], 0) > self.shocks.at(i, 0) {
                order[j] = order[j - 1];
                j -= 1
            }
            order[j] = i;
            n += 1;
        }
        let d = self
            .key
            .draw([0x40000004, 318, self.id, at], n as u32, 64)
            .ok_or(Fault::Rejected)?;
        let i = order[d.value as usize];
        c.emit([
            at,
            self.shocks.at(i, 2),
            self.shocks.at(i, 0),
            d.word,
            d.attempt,
            n as u32,
        ])?;
        for &index in &order[..n] {
            c.put(self.shocks.at(index, 0))?
        }
        Ok(())
    }
    fn natural(&self, c: &mut Call, segment: Segment) -> Check {
        let at = segment.until;
        let d = self
            .key
            .draw([0x40000000, 319, self.id, at], segment.rate(), 64)
            .ok_or(Fault::Rejected)?;
        let mut limit = 0;
        for (i, &mass) in segment.rates.iter().enumerate() {
            limit += mass;
            if d.value < limit {
                return c.emit([at, i as u32, NONE, d.word, d.attempt, 0]);
            }
        }
        Err(Fault::Invalid)
    }
    pub fn expose(&self, c: &mut Call) -> Check<Option<u32>> {
        let d = self
            .key
            .draw([0x40000000, 317, self.id, self.start], QUANTILES, 64)
            .ok_or(Fault::Rejected)?;
        let threshold = YEAR * u64::from(hazard::units(d.value));
        let shock = (0..self.shocks.n)
            .map(|i| self.shocks.at(i, 1))
            .min()
            .unwrap_or(NONE);
        let end = self.cut.min(shock);
        let (mut at, mut left, mut n) = (self.start, threshold, 0);
        let mut rows = [Segment::default(); 30];
        while at < end && left > 0 {
            require(n < rows.len(), Fault::Capacity)?;
            let mut seg = self.segment(at, end);
            let rate = u64::from(seg.rate());
            let duration = u64::from(seg.until - at).min(left.div_ceil(rate));
            seg.until = at + duration as u32;
            left = left.saturating_sub(rate * duration);
            at = seg.until;
            rows[n] = seg;
            n += 1
        }
        c.emit([d.word, d.attempt])?;
        c.emit(pair(threshold))?;
        c.emit(pair(left))?;
        c.emit([at - self.start, n as u32])?;
        for &r in &rows[..n] {
            r.write(c)?
        }
        if at == shock {
            self.shock(c, at)?
        } else if left == 0 {
            self.natural(c, rows[n - 1])?
        } else {
            c.put(NONE)?;
            return Ok(None);
        }
        Ok(Some(at))
    }
}
