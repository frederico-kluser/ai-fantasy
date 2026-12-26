//! A readmission starts a fresh interval. Identifiers alone cannot
//! revive a threat issued during a different period of membership.
use super::*;

fn unique(t: List) -> Check {
    for i in 0..t.n {
        let id = t.at(i, 0);
        require(id > 0 && find(t, id) == Some(i), Fault::Invalid)?
    }
    Ok(())
}

fn periods(t: List, from: u32) -> Check {
    for i in 0..t.n {
        let (start, end) = (t.at(i, from), t.at(i, from + 1));
        require(t.at(i, 1) > 0 && on(start, end, start), Fault::Invalid)?;
        for j in 0..i {
            if t.at(i, 1) != t.at(j, 1) || t.at(i, 2) != t.at(j, 2) {
                continue;
            }
            let (a, b) = (t.at(j, from), t.at(j, from + 1));
            require(!on(start, end, a) && !on(a, b, start), Fault::Invalid)?
        }
    }
    Ok(())
}

impl Scope {
    pub(super) fn validate(&self) -> Check {
        for t in [self.practices, self.members, self.norms, self.occasions] {
            unique(t)?
        }
        periods(self.members, 3)?;
        periods(self.norms, 4)?;
        self.practice_keys()?;
        let m = self.members;
        for i in 0..m.n {
            let who = m.at(i, 2);
            require(
                who < self.people && self.active(who, m.at(i, 3)),
                Fault::Denied,
            )?
        }
        let t = self.norms;
        for i in 0..t.n {
            require(
                find(self.practices, t.at(i, 2)).is_some() && (1..=2).contains(&t.at(i, 6)),
                Fault::Invalid,
            )?;
            let founder = self.member(t.at(i, 1), t.at(i, 3), t.at(i, 4));
            require(founder.is_some(), Fault::Denied)?
        }
        self.contacts()
    }
    fn practice_keys(&self) -> Check {
        let t = self.practices;
        require(
            (1..=64).contains(&t.n) && self.norms.n <= 128,
            Fault::Invalid,
        )?;
        for i in 0..t.n {
            require(t.at(i, 1) <= 1 && t.at(i, 2) > 0, Fault::Invalid)?;
            require(
                (1..=8).contains(&t.at(i, 3)) && t.at(i, 4) > 0,
                Fault::Invalid,
            )?
        }
        let acts = self.occasions;
        for i in 0..acts.n {
            let j = find(t, acts.at(i, 2)).ok_or(Fault::Invalid)?;
            let other = acts.at(i, 4);
            require(
                other != self.who && (other != NONE) == (t.at(j, 1) == 1),
                Fault::Invalid,
            )?;
            require(
                !(0..i).any(|k| acts.at(k, 1) == acts.at(i, 1)),
                Fault::Invalid,
            )?
        }
        Ok(())
    }
    fn contacts(&self) -> Check {
        let l = self.links;
        for i in 0..l.n {
            let key = |j| (l.at(j, 0), l.at(j, 1), l.at(j, 2));
            require(
                !(0..i).any(|j| key(j) == key(i)) && l.at(i, 5) <= 1,
                Fault::Denied,
            )?
        }
        let t = self.meetings;
        for i in 0..t.n {
            require(
                t.at(i, 1) < t.at(i, 2) && t.at(i, 3) < self.people,
                Fault::Denied,
            )?;
            for j in 0..i {
                if t.at(i, 0) != t.at(j, 0) {
                    continue;
                }
                require(
                    t.at(i, 1) == t.at(j, 1) && t.at(i, 2) == t.at(j, 2),
                    Fault::Denied,
                )?;
                require(t.at(i, 3) != t.at(j, 3), Fault::Denied)?
            }
        }
        Ok(())
    }

    pub(super) fn active(&self, id: u32, at: u32) -> bool {
        !find(self.departures, id).is_some_and(|j| self.departures.at(j, 1) <= at)
    }
    pub(super) fn member(&self, group: u32, id: u32, at: u32) -> Option<u32> {
        if !self.active(id, at) {
            return None;
        }
        let t = self.members;
        (0..t.n)
            .find(|&i| t.at(i, 1) == group && t.at(i, 2) == id && on(t.at(i, 3), t.at(i, 4), at))
            .map(|i| t.at(i, 0))
    }
    pub(super) fn own(&self, c: &mut Call) -> Check {
        let t = self.members;
        let mut live = Index::new();
        for i in 0..t.n {
            if t.at(i, 2) == self.who && t.at(i, 3) <= self.at {
                live.insert(i, |j| (t.at(j, 3), t.at(j, 0)))?
            }
        }
        c.put(live.n as u32)?;
        for &i in live.ordered() {
            let end = t.at(i, 4);
            c.emit([
                t.at(i, 0),
                t.at(i, 1),
                self.who,
                t.at(i, 3),
                if end <= self.at { end } else { NONE },
            ])?
        }
        Ok(())
    }
    pub(super) fn link(&self, from: u32, to: u32, when: u32) -> Check<u32> {
        let t = self.links;
        (0..t.n)
            .find(|&i| t.at(i, 0) == from && t.at(i, 1) == to && t.at(i, 2) == when)
            .ok_or(Fault::Conflict)
    }
    pub(super) fn shared(&self, id: u32, at: u32) -> Check<Index> {
        let mut groups = Index::new();
        let t = self.members;
        for i in 0..t.n {
            if t.at(i, 2) != self.who {
                continue;
            }
            let group = t.at(i, 1);
            if self.member(group, self.who, at) == Some(t.at(i, 0))
                && self.member(group, id, at).is_some()
            {
                groups.insert(group, |g| g)?
            }
        }
        Ok(groups)
    }
}
