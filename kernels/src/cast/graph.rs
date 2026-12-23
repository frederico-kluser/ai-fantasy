//! Pair keys are independent of the input order. Derived siblings and
//! grandparents are computed from the parent edges, never from names.
use super::{
    Forge,
    catalog::{PAST, SIDES},
};
use crate::rules::{Call, Check, Fault, NONE, require};

pub(super) const EVENTS: u32 = 2400;
pub(super) const FACTS: u32 = 2700;
pub(super) const ORDER: u32 = 3500;
pub(super) fn pair(a: u32, b: u32) -> u32 {
    352 + 32 * (a.min(b) * 8 + a.max(b))
}

#[derive(Default)]
struct Graph {
    children: [u32; 8],
    exclusive: [u32; 2],
    events: u32,
}
impl Graph {
    fn add(&mut self, a: u32, b: u32, kind: u32) -> Check {
        if kind == 0 {
            self.children[a as usize] |= 1 << b
        }
        if kind == 2 || kind == 4 {
            let slot = &mut self.exclusive[(kind / 2 - 1) as usize];
            let members = (1 << a) | (1 << b);
            require(*slot & members == 0, Fault::Conflict)?;
            *slot |= members;
        }
        Ok(())
    }
    fn check(&self) -> Check {
        let mut closure = self.children;
        for k in 0..8 {
            let next = closure[k];
            for row in &mut closure {
                if *row & (1 << k) != 0 {
                    *row |= next
                }
            }
        }
        require(
            closure.iter().enumerate().all(|(k, b)| b & (1 << k) == 0),
            Fault::Cycle,
        )
    }
    fn grand(&self, a: u32, b: u32) -> bool {
        let children = self.children[a as usize];
        self.children
            .iter()
            .enumerate()
            .any(|(i, mask)| children & (1 << i) != 0 && mask & (1 << b) != 0)
    }
    fn kin(&self, a: u32, b: u32) -> u32 {
        let mask = (1 << a) | (1 << b);
        let siblings = self.children.iter().any(|row| row & mask == mask);
        ((siblings as u32) << 2)
            | ((self.grand(a, b) as u32) << 3)
            | ((self.grand(b, a) as u32) << 4)
    }
}
fn consistent(labels: u32) -> bool {
    let kinds = [labels & 3, labels & 4, labels & 24];
    kinds.iter().filter(|&&v| v != 0).count() <= 1
}
impl Forge {
    pub(super) fn graph(&mut self, c: &mut Call) -> Check {
        let mut g = Graph::default();
        let n = c.range(0, 28)?;
        for i in 0..n {
            self.chosen(c, i, &mut g)?
        }
        g.check()?;
        let mut extra = n;
        for a in 0..self.people.n {
            for b in a + 1..self.people.n {
                self.include(&g, a, b, &mut extra)?
            }
        }
        self.pairs = extra;
        self.derived(c)
    }
    #[inline(never)]
    fn chosen(&self, c: &mut Call, index: u32, g: &mut Graph) -> Check {
        let (a, b) = (
            c.range(0, self.people.n - 1)?,
            c.range(0, self.people.n - 1)?,
        );
        require(a != b, Fault::Conflict)?;
        let p = pair(a, b);
        require(self.load(p) == 0, Fault::Duplicate)?;
        let kind = c.range(0, 16)?;
        g.add(a, b, kind)?;
        let locked = c.range(0, 1)?;
        self.store(p, [1, a, b, kind, 0, 0, index, locked, g.events]);
        if locked != 0 {
            for j in 0..16 {
                self.save(p + 10 + j, c.range(0, 10000)?)
            }
        }
        let events = c.table(3)?;
        require(kind != 14 || events.n == 0, Fault::Conflict)?;
        require(g.events + events.n <= 96, Fault::Capacity)?;
        self.save(p + 9, events.n);
        for i in 0..events.n {
            let (id, who, s) = (events.at(i, 0), events.at(i, 1), events.at(i, 2));
            require(id < 21 && (who == a || who == b), Fault::Conflict)?;
            require(valid_secret(id, locked, s), Fault::Conflict)?;
            self.store(EVENTS + g.events * 3, [id, who, s]);
            g.events += 1;
        }
        Ok(())
    }
    #[inline(never)]
    fn include(&self, g: &Graph, a: u32, b: u32, extra: &mut u32) -> Check {
        let p = pair(a, b);
        let (mut left, mut right) = (g.kin(a, b), g.kin(b, a));
        if self.load(p) == 0 {
            if left == 0 {
                return Ok(());
            }
            let kind = (left & 24 == 0) as u32;
            let (x, y) = if right & 8 != 0 { (b, a) } else { (a, b) };
            self.store(p, [2, x, y, kind, 0, 0, *extra]);
            *extra += 1
        }
        if self.load(p + 1) == b {
            core::mem::swap(&mut left, &mut right)
        }
        if self.load(p) == 1 {
            let idx = self.load(p + 3) as usize * 2;
            left |= 1 << SIDES[idx][0];
            right |= 1 << SIDES[idx + 1][0];
        }
        require(consistent(left | right), Fault::Conflict)?;
        self.store(p + 4, [left, right]);
        self.save(ORDER + self.load(p + 6), p);
        Ok(())
    }
    fn derived(&self, c: &mut Call) -> Check {
        let locks = c.table(18)?;
        require(locks.n <= 28, Fault::Capacity)?;
        for i in 0..locks.n {
            let (a, b) = (locks.at(i, 0), locks.at(i, 1));
            require(a < self.people.n && b < self.people.n, Fault::Range)?;
            let p = pair(a, b);
            require(self.load(p) == 2 && self.load(p + 1) == a, Fault::Conflict)?;
            for k in 0..16 {
                let v = locks.at(i, 2 + k);
                require(v <= 10000, Fault::Range)?;
                if self.load(p + 7) == 0 {
                    self.save(p + 10 + k, v)
                }
            }
            self.save(p + 7, 1)
        }
        Ok(())
    }
}
fn valid_secret(id: u32, locked: u32, secret: u32) -> bool {
    let p = PAST[id as usize][0];
    match (locked, secret) {
        (0, NONE) => true,
        (1, 0) => p < 10000,
        (1, 1) => p > 0,
        _ => false,
    }
}
