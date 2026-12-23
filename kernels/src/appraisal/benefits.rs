//! Aggregate relief before applying the utility curve. The same cause
//! and dimension can contribute only once, even in a bundled offer.
use super::*;
struct Policy {
    retained: u32,
    square: bool,
    cost: u32,
    promise: u32,
    penalty: u32,
    l: List,
}
impl Policy {
    fn read(c: &mut Call) -> Check<Self> {
        let (from, to) = (c.next()?, c.next()?);
        require(from < to, Fault::Invalid)?;
        require(c.range(0, 1)? == 1, Fault::Denied)?;
        let pressure = (c.range(0, 10000)?.saturating_sub(5000)) * 2;
        let retained = 10000 - (10000 - c.range(0, 10000)?) * pressure / 10000;
        let square = c.range(0, 1)? == 1;
        let (cost, promise, broken) = (c.next()?, c.next()?, c.range(0, 1)?);
        let penalty = broken * c.next()?;
        let l = c.table(6)?;
        for i in 0..l.n {
            require(
                l.at(i, 1) < 13 && (3..6).all(|k| l.at(i, k) <= 10000),
                Fault::Invalid,
            )?
        }
        Ok(Self {
            retained,
            square,
            cost,
            promise,
            penalty,
            l,
        })
    }
    fn score(&self, i: u32, effects: u64) -> (u32, i32, u32, i32) {
        let l = self.l;
        let (dim, before, weight) = (l.at(i, 1), l.at(i, 3), l.at(i, 5));
        let relief = bits(effects)
            .map(|j| before as i32 - l.at(j, 4) as i32)
            .sum::<i32>();
        let after = (before as i32 - relief).clamp(0, 10000) as u32;
        let curve = |x: u32| if self.square { x * x / 10000 } else { x };
        let raw = curve(before) as i32 - curve(after) as i32;
        let retained = if matches!(dim, 3 | 8 | 9 | 12) {
            10000
        } else {
            self.retained
        };
        let points = (weight * retained / 10000) as i32 * raw / 10000;
        (after, raw, retained, points)
    }
    fn line(&self, c: &mut Call, i: u32, mut effects: u64) -> Check {
        let l = self.l;
        let (person, dim, before, weight) = (l.at(i, 0), l.at(i, 1), l.at(i, 3), l.at(i, 5));
        let (after, raw, retained, points) = self.score(i, effects);
        c.emit([
            person,
            dim,
            before,
            after,
            weight,
            raw as u32,
            retained,
            points as u32,
            effects.count_ones(),
        ])?;
        while effects != 0 {
            let j = bits(effects)
                .min_by_key(|&k| l.at(k, 2))
                .ok_or(Fault::Missing)?;
            c.put(l.at(j, 2))?;
            effects &= !(1 << j)
        }
        Ok(())
    }
    fn distinct(&self) -> Check<(u64, u32)> {
        let l = self.l;
        let mut mask = 0;
        let mut n = 0;
        for i in 0..l.n {
            let prior =
                bits(mask).filter(|&j| l.at(i, 0) == l.at(j, 0) && l.at(i, 1) == l.at(j, 1));
            let mut unique = true;
            let mut fresh = true;
            for j in prior {
                fresh = false;
                require(
                    l.at(i, 3) == l.at(j, 3) && l.at(i, 5) == l.at(j, 5),
                    Fault::Conflict,
                )?;
                if l.at(j, 2) == l.at(i, 2) {
                    require(l.at(i, 4) == l.at(j, 4), Fault::Conflict)?;
                    unique = false
                }
            }
            if unique {
                mask |= 1 << i
            }
            n += u32::from(fresh)
        }
        Ok((mask, n))
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    let p = Policy::read(c)?;
    let l = p.l;
    let (mut set, n) = p.distinct()?;
    let key = |j| (l.at(j, 0), l.at(j, 1));
    let mut total = -i64::from(p.cost) - i64::from(p.penalty);
    let mut groups = [(0, 0u64); 41];
    let duplicates = l.n - set.count_ones();
    for slot in &mut groups[..n as usize] {
        let i = bits(set).min_by_key(|&j| key(j)).ok_or(Fault::Missing)?;
        let pool = bits(set)
            .filter(|&j| key(j) == key(i))
            .fold(0, |s, j| s | (1 << j));
        total += i64::from(p.score(i, pool).3);
        *slot = (i, pool);
        set &= !pool
    }
    c.emit([
        duplicates,
        p.cost,
        p.promise,
        p.penalty,
        total as u32,
        (total >> 32) as u32,
        n,
    ])?;
    for &(i, pool) in &groups[..n as usize] {
        p.line(c, i, pool)?
    }
    Ok(())
}
