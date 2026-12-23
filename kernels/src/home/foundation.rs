//! Check references, exclusive residences, opening capacities and the
//! acyclic parent graph. Each of the two capacities has its own census.
use super::{Call, Check, Fault, List, NONE, mask, require};

pub(super) struct Base {
    pub n: u32,
    pub places: List,
    homes: List,
    pub residences: [u32; 32],
    pub owners: [u32; 32],
    pub children: [u32; 32],
}
impl Base {
    pub fn read(c: &mut Call) -> Check<Self> {
        let n = c.range(1, 32)?;
        let homes = c.table(1)?;
        let places = c.table(3)?;
        require(places.n <= 32, Fault::Capacity)?;
        for p in 0..places.n {
            require(places.at(p, 0) <= 2 && places.at(p, 1) > 0, Fault::Invalid)?;
            require(places.at(p, 2) & !mask(n) == 0, Fault::Missing)?
        }
        for i in 0..homes.n {
            let p = homes.at(i, 0);
            require(p < places.n, Fault::Missing)?;
            require(places.at(p, 0) == 0, Fault::Invalid)?
        }
        let mut base = Self {
            n,
            homes,
            places,
            residences: [NONE; 32],
            owners: [NONE; 32],
            children: [0; 32],
        };
        base.reside(c.table(2)?, false)?;
        base.titles(c.table(2)?)?;
        base.parents(c.table(2)?)?;
        Ok(base)
    }
    pub fn home(&self, id: u32) -> u32 {
        let h = self.residences[id as usize];
        if h == NONE { NONE } else { self.homes.at(h, 0) }
    }
    fn reside(&mut self, l: List, moving: bool) -> Check {
        for j in 0..l.n {
            let (person, h) = (l.at(j, 0), l.at(j, 1));
            require(person < self.n && h < self.homes.n, Fault::Missing)?;
            if moving {
                require(self.home(person) != NONE, Fault::Missing)?;
            } else {
                require(j == 0 || l.at(j - 1, 0) < person, Fault::Conflict)?;
            }
            self.residences[person as usize] = h;
            let p = self.homes.at(h, 0);
            let count = (0..self.n).filter(|&id| self.home(id) == p).count();
            require(count <= self.places.at(p, 1) as usize, Fault::Capacity)?
        }
        Ok(())
    }
    fn titles(&mut self, l: List) -> Check {
        for j in 0..l.n {
            let (place, owner) = (l.at(j, 0), l.at(j, 1));
            require(place < self.places.n && owner < self.n, Fault::Missing)?;
            require(j == 0 || l.at(j - 1, 0) < place, Fault::Duplicate)?;
            self.owners[place as usize] = owner;
        }
        Ok(())
    }
    fn parents(&mut self, l: List) -> Check {
        let edge = |j| (l.at(j, 0), l.at(j, 1));
        for j in 0..l.n {
            let (a, b) = edge(j);
            require(a.max(b) < self.n, Fault::Missing)?;
            require(j == 0 || edge(j - 1) < edge(j), Fault::Duplicate)?;
            self.children[a as usize] |= 1 << b;
        }
        let mut reach = self.children;
        for i in 0..self.n as usize {
            let next = reach[i];
            for row in &mut reach[..self.n as usize] {
                if *row & (1 << i) != 0 {
                    *row |= next
                }
            }
            require(reach[i] & (1 << i) == 0, Fault::Cycle)?
        }
        Ok(())
    }
    fn offers(&self, l: List) -> Check {
        require(l.n <= 32, Fault::Capacity)?;
        let key = |j| (l.at(j, 0), l.at(j, 1));
        for j in 0..l.n {
            let (place, kind) = key(j);
            require(
                place < self.places.n && l.at(j, 2) & !mask(self.n) == 0,
                Fault::Missing,
            )?;
            require(kind < 5, Fault::Invalid)?;
            require(j == 0 || key(j - 1) < key(j), Fault::Duplicate)?
        }
        Ok(())
    }
    fn initial(&self, l: List) -> Check {
        let mut seen = 0;
        let mut counts = [0; 32];
        let n = self.places.n;
        for j in 0..l.n {
            let (a, p) = (l.at(j, 0), l.at(j, 1));
            require(a < self.n && p < n, Fault::Missing)?;
            require((l.at(j, 2) as i32) <= 0 && l.at(j, 3) > 0, Fault::Time)?;
            require(seen & (1 << a) == 0, Fault::Conflict)?;
            seen |= 1 << a;
            counts[p as usize] += 1;
            require(counts[p as usize] <= self.places.at(p, 1), Fault::Capacity)?
        }
        Ok(())
    }
    fn rights(&self, id: u32, offers: List) -> [u32; 3] {
        let (mut owned, mut access, mut knowledge) = (0, 0, 0);
        for p in 0..self.places.n {
            if self.owners[p as usize] == id {
                owned |= 1 << p
            }
            if self.places.at(p, 2) & (1 << id) != 0 {
                access |= 1 << p
            }
        }
        for j in 0..offers.n {
            if offers.at(j, 2) & (1 << id) != 0 {
                knowledge |= 1 << j
            }
        }
        [owned, access, knowledge]
    }
}
pub(super) fn query(c: &mut Call) -> Check {
    let mut b = Base::read(c)?;
    let offers = c.table(3)?;
    let initial = c.table(4)?;
    b.offers(offers)?;
    b.initial(initial)?;
    b.reside(c.table(2)?, true)?;
    let at = c.next()?;
    let mut present = [0; 32];
    let mut where_at = [NONE; 32];
    for j in 0..initial.n {
        if at < initial.at(j, 3) {
            let (a, p) = (initial.at(j, 0), initial.at(j, 1));
            present[p as usize] |= 1 << a;
            where_at[a as usize] = p;
        }
    }
    c.put(b.n)?;
    for id in 0..b.n {
        let [owned, access, known] = b.rights(id, offers);
        c.emit([
            b.residences[id as usize],
            b.home(id),
            owned,
            where_at[id as usize],
            access,
            known,
        ])?
    }
    c.put(b.places.n)?;
    for &set in &present[..b.places.n as usize] {
        c.put(set)?
    }
    Ok(())
}
