//! Match a private receipt including the correct kind of subject.
//! A new observation cannot change the empathy used for an old judgment.
use super::*;
struct History {
    empathy: List,
    rows: List,
    evidence: List,
}
impl History {
    fn target(&self, i: u32) -> (u32, u32) {
        (self.rows.at(i, 3), self.rows.at(i, 4))
    }
    fn stamp(&self, i: u32) -> (u32, u32) {
        (self.rows.at(i, 0), self.rows.at(i, 1))
    }
    fn stimulus(&self, i: u32) -> Check<u32> {
        let (t, alias) = self.stamp(i);
        let l = self.evidence;
        let index = (0..l.n)
            .find(|&k| l.at(k, 1) == alias)
            .ok_or(Fault::Denied)?;
        let row = |j| l.at(index, j);
        require(t == row(0) && self.rows.at(i, 5) == row(4), Fault::Denied)?;
        let (kind, id) = self.target(i);
        let matched = match kind {
            0 => row(2) == 1 && row(3) == id,
            3 => row(2) == 0 && row(3) == id,
            _ => row(2) == 2 && row(5) == id && row(6) == if kind == 1 { 2 } else { 1 },
        };
        let quote = self.rows.at(i, 2) == 0;
        require(matched && row(7) == u32::from(quote), Fault::Denied)?;
        require(quote || row(8) <= 10000, Fault::Denied)?;
        Ok(row(8))
    }
    fn prior(&self, i: u32) -> i32 {
        if self.rows.at(i, 2) != 3 || self.target(i).0 != 3 {
            return 0;
        }
        let l = self.empathy;
        (0..l.n)
            .rev()
            .find(|&j| l.at(j, 0) <= self.stamp(i).0)
            .map_or(0, |j| l.at(j, 1) as i32)
    }
    fn check(&self, start: u32, end: u32) -> Check<u64> {
        for i in 0..self.empathy.n {
            let t = self.empathy.at(i, 0);
            require(
                (self.empathy.at(i, 1) as i32).unsigned_abs() <= 10000,
                Fault::Range,
            )?;
            require(i == 0 || self.empathy.at(i - 1, 0) < t, Fault::Time)?
        }
        for i in 0..self.evidence.n {
            let id = self.evidence.at(i, 1);
            require(
                !(0..i).any(|j| self.evidence.at(j, 1) == id),
                Fault::Duplicate,
            )?
        }
        let mut set = 0;
        for i in 0..self.rows.n {
            let (t, alias) = self.stamp(i);
            if t > end {
                continue;
            }
            require(
                t >= start && alias > 0 && self.rows.at(i, 2) <= 6 && self.target(i).0 <= 3,
                Fault::Denied,
            )?;
            let cause = self.rows.at(i, 5);
            require(
                !bits(set).any(|j| self.rows.at(j, 5) == cause),
                Fault::Duplicate,
            )?;
            set |= 1 << i
        }
        Ok(set)
    }
    fn item(&self, c: &mut Call, mut rows: u64) -> Check {
        let mut state = [0; 7];
        state[0] = NONE;
        let mut history = [[0; 5]; 42];
        let n = rows.count_ones();
        for change in &mut history[..n as usize] {
            let i = bits(rows)
                .min_by_key(|&j| self.stamp(j))
                .ok_or(Fault::Missing)?;
            let axis = self.rows.at(i, 2) as usize;
            let before = state[axis];
            let stimulus = self.stimulus(i)?;
            let prior = self.prior(i);
            state[axis] = if (2..=4).contains(&axis) {
                let aim = (stimulus as i32 + prior / 10).clamp(0, 10000);
                (before as i32 + (aim - before as i32) / 4) as u32
            } else {
                stimulus
            };
            *change = [self.stamp(i).1, before, stimulus, prior as u32, state[axis]];
            rows &= !(1 << i)
        }
        c.emit(state)?;
        c.put(n)?;
        for &change in &history[..n as usize] {
            c.emit(change)?
        }
        Ok(())
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let (start, end, cut) = (c.next()?, c.next()?, c.next()?);
    require(start <= cut && cut <= end, Fault::Invalid)?;
    let h = History {
        empathy: c.table(2)?,
        rows: c.table(6)?,
        evidence: c.table(9)?,
    };
    let mut live = h.check(start, cut)?;
    let mut n = 0;
    for i in bits(live) {
        if !bits(live).any(|j| j < i && h.target(i) == h.target(j)) {
            n += 1
        }
    }
    c.put(n)?;
    while live != 0 {
        let key = bits(live)
            .map(|i| h.target(i))
            .min()
            .ok_or(Fault::Missing)?;
        let group = bits(live)
            .filter(|&k| h.target(k) == key)
            .fold(0, |s, i| s | (1 << i));
        c.emit([key.0, key.1])?;
        h.item(c, group)?;
        live &= !group
    }
    Ok(())
}
