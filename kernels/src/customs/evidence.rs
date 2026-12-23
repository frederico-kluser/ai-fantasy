//! A warning requires an exact, addressed first-hand copy and its
//! matching official occurrence. Unsupported claims remain inert.
use super::*;

fn personal(t: List, j: u32, who: u32) -> bool {
    let v = |k| t.at(j, k);
    v(1) == 0 && v(2) == who && v(3) == 1 && v(4) == v(6) && v(5) == who && v(7) == 5
}

fn claims(s: &Scope, i: u32, f: u32) -> bool {
    let mut fields = 0;
    for j in 0_u32..5 {
        let v = |k| s.news.at(i, 8 + 4 * j + k);
        let key = v(0);
        if key >= 5 || v(1) != s.facts.at(f, key + 4) {
            return false;
        }
        if v(2) != 1 || v(3) != s.who {
            return false;
        }
        fields |= 1 << key
    }
    fields == 31
}

impl Scope {
    fn official(&self, i: u32) -> Option<u32> {
        let t = self.news;
        if !personal(t, i, self.who) || t.at(i, 6) > self.at {
            return None;
        }
        let f = find(self.facts, t.at(i, 0))?;
        let v = |k| self.facts.at(f, k);
        if v(1) > 1 || v(2) != 1 || v(3) != t.at(i, 6) {
            return None;
        }
        if v(4) != 8801 || v(6) == self.who || v(7) > 10 || v(8) == 0 {
            return None;
        }
        if !claims(self, i, f) {
            return None;
        }
        self.details(f).map(|_| f)
    }
    fn details(&self, f: u32) -> Option<(u32, u32, u32)> {
        let t = self.norms;
        let k = find(t, self.facts.at(f, 5))?;
        let at = self.facts.at(f, 3);
        if !on(t.at(k, 4), t.at(k, 5), at) {
            return None;
        }
        let group = t.at(k, 1);
        let own = self.member(group, self.who, at)?;
        let other = self.member(group, self.facts.at(f, 6), at)?;
        Some((k, own, other))
    }
    fn same(&self, list: &Index, i: u32) -> Check<bool> {
        let t = self.facts;
        for &j in list.ordered() {
            let collision =
                t.at(i, 8) == t.at(j, 8) || (t.at(i, 3) == t.at(j, 3) && t.at(i, 5) == t.at(j, 5));
            if collision {
                require((3..9).all(|k| t.at(i, k) == t.at(j, k)), Fault::Conflict)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn notices(&self) -> Check<Index> {
        let mut notes = Index::new();
        let t = self.facts;
        for i in 0..t.n {
            require(
                t.at(i, 0) != NONE && find(t, t.at(i, 0)) == Some(i),
                Fault::Conflict,
            )?
        }
        for j in 0..self.news.n {
            let Some(i) = self.official(j) else { continue };
            if !self.same(&notes, i)? {
                notes.insert(i, |k| (t.at(k, 3), t.at(k, 5)))?
            }
        }
        Ok(notes)
    }
    pub(super) fn notice(&self, c: &mut Call, i: u32) -> Check {
        let (k, a, b) = self.details(i).ok_or(Fault::Conflict)?;
        let v = |j| self.facts.at(i, j);
        let n = |j| self.norms.at(k, j);
        c.emit([
            v(5),
            v(6),
            v(7),
            v(8),
            v(3),
            n(1),
            n(2),
            n(3),
            n(4),
            n(6),
            a,
            b,
        ])
    }
    fn applicable(&self, i: u32, act: u32, eyes: &Index) -> Check<bool> {
        let (k, a, b) = self.details(i).ok_or(Fault::Conflict)?;
        let v = |j| self.norms.at(k, j);
        let at = self.occasions.at(act, 1);
        if self.occasions.at(act, 2) != v(2) || !on(v(4), v(5), at) {
            return Ok(false);
        }
        let issuer = self.facts.at(i, 6);
        if self.member(v(1), self.who, at) != Some(a) || self.member(v(1), issuer, at) != Some(b) {
            return Ok(false);
        }
        Ok(eyes
            .ordered()
            .iter()
            .any(|&id| self.member(v(1), id, at).is_some()))
    }
    pub(super) fn expected(&self, i: u32) -> Check<u32> {
        let k = find(self.norms, self.facts.at(i, 5)).ok_or(Fault::Conflict)?;
        Ok(self.norms.at(k, 6))
    }
    pub(super) fn pressures(&self, list: &Index, act: u32, eyes: &Index) -> Check<(Index, i32)> {
        let mut relevant = Index::new();
        let mut total = 0;
        let t = self.facts;
        let at = self.occasions.at(act, 1);
        for (k, &i) in list.ordered().iter().enumerate() {
            if t.at(i, 3) > at {
                break;
            }
            let newer = |&j: &u32| t.at(i, 5) == t.at(j, 5) && t.at(j, 3) <= at;
            if list.ordered()[k + 1..].iter().any(newer) {
                continue;
            }
            if self.applicable(i, act, eyes)? {
                relevant.insert(i, |j| t.at(j, 5))?;
                let cost = t.at(i, 7) as i32;
                total += if self.expected(i)? == 1 { cost } else { -cost }
            }
        }
        Ok((relevant, total))
    }
}
