//! A promise changes the perceived loss of keeping it or waiting if a
//! dependent is in danger. Resistance applies once to the violating group.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Promise {
    keep: u32,
    violate: u32,
    resistance: u32,
    dependent: u32,
    loss: u32,
}
fn echo(c: &mut Call, l: List, width: u32) -> Check {
    c.put(l.n)?;
    for i in 0..l.n {
        for j in 0..width {
            c.put(l.at(i, j))?
        }
    }
    Ok(())
}
fn evidence(c: &mut Call, initial: u32, resistance: u32, at: u32) -> Check {
    let events = c.table(12)?;
    let signals = c.table(1)?;
    let mut last = initial;
    for i in 0..events.n {
        let guilt = events.at(i, 4);
        require(
            events.at(i, 2) <= events.at(i, 3) && events.at(i, 3) <= at,
            Fault::Denied,
        )?;
        require(guilt <= 10000 && events.at(i, 5) == last, Fault::Denied)?;
        last = (last + guilt / 1000).min(10000);
        require(events.at(i, 6) == last, Fault::Denied)?;
    }
    require(last == resistance, Fault::Denied)?;
    echo(c, events, 12)?;
    echo(c, signals, 1)
}
fn consistent(c: &mut Call, p: &Policy, id: u32, since: u32) -> Check {
    let prefix = c.prefix();
    let n = c.range(0, 40)?;
    for _ in 0..n {
        let (owner, at, cause) = (c.next()?, c.next()?, c.next()?);
        let (word, start) = (c.next()?, c.next()?);
        let previous = c.table(1)?;
        if owner != p.owner || at > p.at || cause != p.cause {
            continue;
        }
        if at != p.at && (word != id || start != since) {
            continue;
        }
        require(previous.n == prefix.n, Fault::Rejected)?;
        require(
            (0..prefix.n).all(|i| prefix.at(i, 0) == previous.at(i, 0)),
            Fault::Rejected,
        )?
    }
    Ok(())
}
impl Promise {
    pub fn read(c: &mut Call, p: &Policy) -> Check<Self> {
        let (keep, violate) = (c.next()?, c.next()?);
        require(keep > 0 && violate > 0 && keep != violate, Fault::Invalid)?;
        let (owner, id, since) = (c.next()?, c.next()?, c.next()?);
        let (friend, opening, at) = (c.next()?, c.range(0, 10000)?, c.next()?);
        require(
            owner == p.owner && id > 0 && friend != owner && at == p.at && since <= at,
            Fault::Invalid,
        )?;
        let (resistance, dependent, loss) = (c.range(0, 10000)?, c.next()?, c.range(0, 10000)?);
        require(
            (dependent == NONE) == (loss == 0) && dependent != owner,
            Fault::Denied,
        )?;
        c.emit([resistance, dependent, loss])?;
        evidence(c, opening, resistance, at)?;
        consistent(c, p, id, since)?;
        Ok(Self {
            keep,
            violate,
            resistance,
            dependent,
            loss,
        })
    }
    pub fn template(self, l: List, unused: &mut u32) -> Check {
        if self.dependent == NONE {
            return Ok(());
        }
        let j = l.n.checked_sub(1).ok_or(Fault::Invalid)?;
        require(
            *unused == 1 << j && l.at(j, 0) == 5 && l.at(j, 4) == 1,
            Fault::Invalid,
        )?;
        require(
            l.at(j, 5) == self.dependent && l.at(j, 6) == self.loss.wrapping_neg(),
            Fault::Invalid,
        )?;
        *unused = 0;
        Ok(())
    }
    fn task(panel: &Panel, id: u32) -> Check<&Action> {
        panel.actions[..panel.n]
            .iter()
            .find(|r| r.source == 0 && r.id == id)
            .ok_or(Fault::Invalid)
    }
    pub fn expose(self, panel: &mut Panel, p: &Policy) -> Check<bool> {
        if self.dependent == NONE {
            return Ok(false);
        }
        let group = Self::task(panel, self.keep)?.group;
        let l = panel.stakes;
        let i = l.n.checked_sub(1).ok_or(Fault::Invalid)?;
        for r in &mut panel.actions[..panel.n] {
            if r.group == NONE || (r.group != group && r.source != WAIT) {
                continue;
            }
            for e in &mut r.events[..r.n] {
                balance::assign(e, l, i, p.owner)?
            }
            r.totals = balance::totals(&r.events[..r.n], p, r.source == WAIT)?
        }
        Ok(true)
    }
    pub fn conflict(
        self,
        c: &mut Call,
        panel: &Panel,
        leaders: &[usize],
        weights: &mut [[u32; 3]],
    ) -> Check<u32> {
        let a = Self::task(panel, self.keep)?;
        let b = Self::task(panel, self.violate)?;
        require(a.group == NONE || a.group != b.group, Fault::Invalid)?;
        let mut group = NONE;
        if b.group != NONE {
            let j = leaders
                .iter()
                .position(|&k| k == b.group as usize)
                .ok_or(Fault::Invalid)?;
            group = j as u32;
            let value = weights[j][0] as i32;
            weights[j][0] = value
                .checked_sub(self.resistance as i32)
                .ok_or(Fault::Range)? as u32;
        }
        if a.group == NONE || b.group == NONE {
            c.emit([group, EMPTY, self.resistance, EMPTY, 0])?
        } else {
            let diff = (b.totals[4] as i32)
                .checked_sub(a.totals[4] as i32)
                .ok_or(Fault::Range)?;
            let net = diff
                .checked_sub(self.resistance as i32)
                .ok_or(Fault::Range)?;
            let verdict = if net == 0 {
                3
            } else if net < 0 {
                1
            } else {
                2
            };
            c.emit([group, diff as u32, self.resistance, net as u32, verdict])?
        }
        Ok(group)
    }
}
