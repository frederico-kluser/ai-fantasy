//! Rehearsal can extend a living memory, never resurrect an expired
//! one. A personal discovery records a source without self-prestige.
use super::*;
pub(super) struct View {
    pub approval: i32,
    pub influence: i32,
    pub example: Option<u32>,
    trial: Option<u32>,
    care: bool,
    groups: Index,
    prestige: i32,
}

impl Scope {
    fn fits(&self, i: u32, p: u32, at: u32) -> bool {
        let v = |k| self.history.at(i, k);
        v(0) == self.practices.at(p, 2) && v(1) == self.practices.at(p, 3) && v(5) <= at
    }
    fn memory(&self, p: u32, at: u32) -> Check<Option<u32>> {
        let pos = (0..self.history.n).rev().find(|&i| self.fits(i, p, at));
        let Some(i) = pos else { return Ok(None) };
        let v = |k| self.history.at(i, k);
        if v(2) != self.practices.at(p, 4) {
            return Ok(None);
        }
        let keep = v(10).checked_sub(v(4)).ok_or(Fault::Conflict)?;
        let mut end = u64::from(v(10));
        let t = self.trials;
        for j in 0..t.n {
            if t.at(j, 0) != v(0) {
                continue;
            }
            let when = t.at(j, 1);
            if when > at || u64::from(when) >= end {
                break;
            }
            if when >= v(5) && (5..13).any(|k| t.at(j, k) == v(8)) {
                end = u64::from(when) + u64::from(keep)
            }
        }
        Ok((u64::from(at) < end).then_some(i))
    }
    fn experience(&self, p: u32, at: u32) -> Option<u32> {
        let index = self.practices.at(p, 3);
        let gesture = self.practices.at(p, 4);
        let t = self.trials;
        for i in (0..t.n).rev() {
            if t.at(i, 0) != self.practices.at(p, 2) || t.at(i, 1) > at || t.at(i, 4) != 0 {
                continue;
            }
            let source = t.at(i, 4 + index);
            if (0..self.history.n).any(|k| {
                self.fits(k, p, at)
                    && self.history.at(k, 2) == gesture
                    && self.history.at(k, 8) == source
            }) {
                return Some(i);
            }
        }
        None
    }
    fn caregiver(&self, by: u32, at: u32) -> bool {
        let t = self.care;
        (0..t.n).any(|i| {
            let end = find(self.ends, t.at(i, 2));
            t.at(i, 0) == by && t.at(i, 1) <= at && !end.is_some_and(|j| self.ends.at(j, 1) <= at)
        })
    }
    pub(super) fn assess(&self, p: u32, at: u32) -> Check<View> {
        let example = self.memory(p, at)?;
        let trial = self.experience(p, at);
        let mut view = View {
            approval: 0,
            influence: 0,
            example,
            trial,
            care: false,
            groups: Index::new(),
            prestige: 0,
        };
        if let Some(k) = trial {
            let quality = self.trials.at(k, 2);
            require(quality <= 10000, Fault::Conflict)?;
            view.approval = (quality as i32 - 5000) / 1000
        }
        let Some(i) = example else { return Ok(view) };
        let h = |j| self.history.at(i, j);
        let by = h(7);
        if by == NONE || by == self.who || h(2) != h(3) {
            return Ok(view);
        }
        require(h(4) >= self.since && h(4) <= self.at, Fault::Conflict)?;
        view.care = self.caregiver(by, h(4));
        view.groups = self.shared(by, h(4))?;
        if !view.care && view.groups.n == 0 {
            return Ok(view);
        }
        let k = self.link(self.who, by, h(5))?;
        let signed = |field| i64::from(self.links.at(k, field) as i32);
        view.prestige = ((signed(3) + signed(4)) / 2000).clamp(0, 5) as i32;
        if trial.is_none() {
            view.influence = view.prestige + i32::from(view.care)
        }
        Ok(view)
    }
    pub(super) fn trace(&self, c: &mut Call, view: &View) -> Check {
        if let Some(i) = view.example {
            let h = |j| self.history.at(i, j);
            c.emit([
                1,
                h(8),
                h(9),
                h(4),
                h(7),
                h(6),
                h(5),
                u32::from(view.care),
                view.prestige as u32,
            ])?;
            view.groups.emit(c)?
        } else {
            c.put(0)?
        }
        if let Some(k) = view.trial {
            let t = self.trials;
            c.emit([1, t.at(k, 1), t.at(k, 2), t.at(k, 3)])
        } else {
            c.put(0)
        }
    }
}
