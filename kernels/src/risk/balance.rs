//! The strongest of attachment, duty or utility explains a single stake.
use super::*;
pub(super) fn stake(l: List, i: u32) -> [u32; 5] {
    let weight = l.at(i, 7).max(l.at(i, 8)).max(l.at(i, 9));
    let change = l.at(i, 6);
    let points = i64::from(weight) * i64::from(change as i32) / 10000;
    [l.at(i, 4), l.at(i, 5), change, weight, points as u32]
}
pub(super) fn next(l: List, mask: &mut u32) -> u32 {
    let mut best = mask.trailing_zeros();
    let key = |i| (l.at(i, 4), l.at(i, 5));
    let mut rest = *mask;
    while rest != 0 {
        let i = rest.trailing_zeros();
        if key(i) < key(best) {
            best = i
        }
        rest &= rest - 1;
    }
    *mask &= !(1 << best);
    best
}
pub(super) fn assign(event: &mut [u32; 6], l: List, i: u32, owner: u32) -> Check {
    let [kind, id, change, weight, points] = stake(l, i);
    require(kind <= 1 && !(kind == 1 && owner == id), Fault::Invalid)?;
    require(
        weight <= 10000 && (change as i32).unsigned_abs() <= 10000,
        Fault::Invalid,
    )?;
    let mut prior = event[5];
    while prior != 0 {
        let j = prior.trailing_zeros();
        if l.at(j, 4) == kind && l.at(j, 5) == id {
            return require(
                l.at(j, 6) == change && stake(l, j)[3] == weight,
                Fault::Invalid,
            );
        }
        prior &= prior - 1;
    }
    event[5] |= 1 << i;
    event[4] = (event[4] as i32)
        .checked_add(points as i32)
        .ok_or(Fault::Range)? as u32;
    Ok(())
}
pub(super) fn totals(events: &[[u32; 6]], p: &Policy, wait: bool) -> Check<[u32; 5]> {
    let (mut sum, mut losses, mut weighted) = (0i64, 0i64, 0i64);
    for row in events {
        let (prob, value) = (i64::from(row[2]), i64::from(row[4] as i32));
        sum += prob * value;
        losses += prob * (-value).max(0);
        let scaled = if value < 0 {
            value * i64::from(p.factor) / 10000
        } else {
            value
        };
        weighted += prob * scaled
    }
    let expected = sum / 10000;
    let downside = losses / 10000;
    let penalty = match p.variant {
        1 => downside * i64::from(p.factor * (10000 - p.courage) / 10000) / 10000,
        2 => expected - weighted / 10000,
        _ => 0,
    };
    let pressure = if wait {
        i64::from(p.pressure / 1000)
    } else {
        0
    };
    let values = [
        expected,
        downside,
        penalty,
        pressure,
        expected - penalty - pressure,
    ];
    require(
        values.iter().all(|v| v.unsigned_abs() <= i32::MAX as u64),
        Fault::Range,
    )?;
    Ok(values.map(|v| v as u32))
}
impl Action {
    #[inline(never)]
    pub(super) fn assess(&mut self, l: List, p: &Policy, unused: &mut u32) -> Check {
        for i in 0..l.n {
            if self.source != l.at(i, 0) || self.id != l.at(i, 1) {
                continue;
            }
            *unused &= !(1 << i);
            let why = l.at(i, 3);
            if self.score == EMPTY || (!self.baseline && self.events[0][1] == 0 && why != 0) {
                continue;
            }
            let branch = self.events[..self.n]
                .iter_mut()
                .find(|e| e[0] == l.at(i, 2) && e[1] == why);
            assign(branch.ok_or(Fault::Invalid)?, l, i, p.owner)?
        }
        if self.score != EMPTY {
            self.totals = totals(&self.events[..self.n], p, self.source == WAIT)?
        }
        Ok(())
    }
    pub(super) fn branches(&self, c: &mut Call, l: List) -> Check {
        c.put(self.n as u32)?;
        for &[step, why, p, base, value, mut mask] in &self.events[..self.n] {
            c.emit([step, why, p, base, value, mask.count_ones()])?;
            while mask != 0 {
                c.emit(stake(l, next(l, &mut mask)))?
            }
        }
        Ok(())
    }
}
