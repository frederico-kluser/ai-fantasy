//! Employment retains the terms accepted by both sides, including a
//! later exit. Offers and health share the same fact namespace.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Contract(pub [u32; 13]);
impl Contract {
    pub fn empty() -> Self {
        Self([0; 13])
    }
}
impl Day {
    fn identities(&self, blocked: List) -> Check {
        let mut seen = [0; 68];
        let mut n = 0;
        for t in [
            self.offers,
            self.replies,
            self.exits,
            self.shifts,
            self.health,
            self.care,
        ] {
            for i in 0..t.n {
                require(n < seen.len(), Fault::Capacity)?;
                let id = t.at(i, 0);
                require(
                    !seen[..n].contains(&id) && find(blocked, id).is_err(),
                    Fault::Duplicate,
                )?;
                seen[n] = id;
                n += 1
            }
        }
        for i in 0..self.care.n {
            for k in 1..=2 {
                let id = self.care.at(i, k);
                require(n < seen.len(), Fault::Capacity)?;
                require(
                    !seen[..n].contains(&id) && find(blocked, id).is_err(),
                    Fault::Duplicate,
                )?;
                seen[n] = id;
                n += 1
            }
        }
        Ok(())
    }
    fn unit(&self, i: u32) -> Check {
        let t = self.units;
        let account = t.at(i, 1);
        let a = find(self.owners, account)?;
        let p = find(self.places, t.at(i, 2))?;
        require(
            self.places.at(p, 1) == 1 && self.owners.at(a, 1) == 1,
            Fault::Missing,
        )?;
        require(
            self.owners.at(a, 2) < 32 && find(t, t.at(i, 0))? == i,
            Fault::Missing,
        )?;
        require(!(0..i).any(|j| t.at(j, 1) == account), Fault::Missing)
    }
    fn worker(&self, i: u32) -> Check {
        let t = self.workers;
        let a = find(self.owners, t.at(i, 1))?;
        require(
            self.owners.at(a, 1) == 0 && find(t, t.at(i, 0))? == i,
            Fault::Missing,
        )?;
        require(
            t.at(i, 0) < 32 && (4..8).all(|k| t.at(i, k) <= 10000),
            Fault::Missing,
        )
    }
    pub(super) fn validate(&self, blocked: List) -> Check {
        require(self.units.n > 0 && self.workers.n > 0, Fault::Invalid)?;
        require(self.exits.n <= 32 && self.care.n <= 20, Fault::Capacity)?;
        for i in 0..self.units.n {
            self.unit(i)?
        }
        for i in 0..self.workers.n {
            self.worker(i)?
        }
        for i in 0..self.care.n {
            require(
                self.care.at(i, 3) < 32 && self.care.at(i, 4) < 32,
                Fault::Denied,
            )?;
            require(self.care.at(i, 8) < self.care.at(i, 9), Fault::Denied)?
        }
        self.identities(blocked)?;
        for i in 0..self.offers.n {
            self.terms(i)?
        }
        Ok(())
    }
    fn terms(&self, i: u32) -> Check {
        let o = self.offers;
        require(o.at(i, 4) == u32::from(o.at(i, 5) == 0), Fault::Invalid)?;
        let u = find(self.units, o.at(i, 2)).map_err(|_| Fault::Denied)?;
        let w = find(self.workers, o.at(i, 3)).map_err(|_| Fault::Denied)?;
        let p = find(self.places, self.units.at(u, 2))?;
        require(
            o.at(i, 1) < self.end && self.places.at(p, 4) & (1 << o.at(i, 3)) != 0,
            Fault::Denied,
        )?;
        if o.at(i, 4) == 1 {
            let a = find(self.owners, self.units.at(u, 1))?;
            let b = find(self.owners, self.workers.at(w, 1))?;
            require(
                self.owners.at(b, 3) & (1 << self.owners.at(a, 2)) != 0,
                Fault::Denied,
            )?
        }
        Ok(())
    }
    fn hire(&mut self, i: u32, k: u32) -> Check {
        let o = self.offers;
        let r = self.replies;
        let w = find(self.workers, o.at(i, 3))?;
        let u = find(self.units, o.at(i, 2))?;
        let contract = Contract([
            r.at(k, 0),
            r.at(k, 1),
            o.at(i, 0),
            o.at(i, 3),
            o.at(i, 2),
            o.at(i, 4),
            o.at(i, 5),
            self.units.at(u, 1),
            self.workers.at(w, 1),
            self.workers.at(w, 2),
            NONE,
            NONE,
            0,
        ]);
        self.contracts[self.accepted] = contract;
        self.accepted += 1;
        Ok(())
    }
    pub(super) fn contracts(&mut self) -> Check {
        let r = self.replies;
        for k in ordered(r, 1) {
            let i = find(self.offers, r.at(k, 2)).map_err(|_| Fault::Conflict)?;
            require(
                (self.offers.at(i, 1)..self.end).contains(&r.at(k, 1)),
                Fault::Conflict,
            )?;
            require(!(0..k).any(|j| r.at(j, 2) == r.at(k, 2)), Fault::Conflict)?;
            require(r.at(k, 3) <= 1, Fault::Invalid)?;
            if r.at(k, 3) == 1 {
                self.hire(i, k)?
            }
        }
        let e = self.exits;
        for i in ordered(e, 1) {
            let t = self.contracts[..self.accepted]
                .iter_mut()
                .find(|a| a.0[0] == e.at(i, 2))
                .ok_or(Fault::Conflict)?;
            require(
                t.0[10] == NONE && (t.0[1]..=self.end).contains(&e.at(i, 1)),
                Fault::Conflict,
            )?;
            require(e.at(i, 3) <= 1 && e.at(i, 0) != NONE, Fault::Invalid)?;
            t.0[10..].copy_from_slice(&[e.at(i, 0), e.at(i, 1), e.at(i, 3)]);
        }
        Ok(())
    }
}
