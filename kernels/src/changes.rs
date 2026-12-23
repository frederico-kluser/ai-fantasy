//! Sparse reduction by physical field. A second index preserves the
//! first insertion, including when the initial contribution is zero.
//! A scene can name at most 8 * 287 distinct actor slots.
use crate::{
    people::*,
    rules::{Call, Check, Fault, List, NONE, require},
    scene::Scene,
};
const INDEX: u32 = 11000;
const ORDER: u32 = 13300;
const VALUE: u32 = 15600;
const TOTAL: u32 = 17900;

#[derive(Clone, Copy)]
struct Field {
    actor: Actor,
    toward: u32,
    code: u32,
}
impl Field {
    fn new(actor: Actor, toward: u32, code: u32) -> Self {
        let directed = matches!(code,10..18|23..=25|32..=36);
        let toward = if directed { toward } else { NONE };
        Self {
            actor,
            toward,
            code,
        }
    }
    fn pack(self) -> u32 {
        self.code | (self.actor.id << 6) | (self.toward.min(8) << 9)
    }
    fn restore(s: Scene, v: u32) -> Self {
        Self::new(s.actor((v >> 6) & 7), v >> 9, v & 63)
    }
    fn slot(self) -> u32 {
        let link = || self.actor.link(self.toward);
        match self.code {
            0..10 => MOOD + self.code,
            10..18 => link() + AXIS + self.code - 10,
            23..=25 => link() + DIR + self.code - 23,
            32 => link() + DIR + 3,
            18..33 => NEED + self.code - 18,
            _ => link() + VIEW + self.code - 33,
        }
    }
    fn external(self, delta: i32) -> [u32; 5] {
        let (kind, start) = match self.code {
            0..10 => (0, 0),
            10..18 => (1, 10),
            18..33 => (2, 18),
            _ => (3, 33),
        };
        [
            kind,
            self.actor.id,
            self.toward,
            self.code - start,
            delta as u32,
        ]
    }
    #[inline(never)]
    fn update(self, delta: i32) {
        let a = self.actor;
        let k = self.slot();
        if self.toward != NONE {
            let link = a.link(self.toward);
            if (10..18).contains(&self.code) && a.get(link) < 0 {
                a.set(link, 0)
            }
            if self.code >= 33 && a.get(link + VIEW) < 0 {
                for (i, x) in a.preview(self.toward).into_iter().enumerate() {
                    a.set(link + VIEW + i as u32, x)
                }
            }
        }
        a.set(k, scale(a.get(k).max(0) + delta))
    }
}
pub(crate) struct Changes {
    pub s: Scene,
    n: u32,
}
impl Changes {
    pub fn new(s: Scene) -> Self {
        Self { s, n: 0 }
    }
    #[inline(never)]
    fn append(&mut self, f: Field, delta: i32) {
        let pos = INDEX + f.actor.id * WORDS + f.slot();
        let mut k = self.s.get(pos);
        if k == 0 {
            self.n += 1;
            k = self.n;
            self.s.put(pos, k);
            self.s.put(ORDER + k - 1, f.pack())
        }
        let prev = self.s.get(VALUE + k - 1) as i32;
        self.s.put(VALUE + k - 1, (prev + delta) as u32);
    }
    #[inline(never)]
    pub fn add(&mut self, a: Actor, target: u32, code: u32, delta: i32) {
        self.append(Field::new(a, target, code), delta);
        if code == 5 && delta > 0 {
            self.append(Field::new(a, NONE, 21), delta / 2)
        }
    }
    pub fn import(&mut self, table: List) -> Check {
        require(table.n <= 2048, Fault::Capacity)?;
        for i in 0..table.n {
            let f = |j| table.at(i, j);
            let class = f(0);
            require(class < 4 && self.s.here(f(1)), Fault::Range)?;
            let start = [0, 10, 18, 33, 37];
            let lo = start[class as usize];
            require(f(3) < start[(class + 1) as usize] - lo, Fault::Range)?;
            let code = lo + f(3);
            let a = self.s.actor(f(1));
            let field = Field::new(a, f(2), code);
            let target = field.toward;
            require(
                target == f(2) && (target < 8 || !matches!(code,10..18|23..=25|32..=36)),
                Fault::Invalid,
            )?;
            let change = f(4) as i32;
            require(change.unsigned_abs() <= 100_000, Fault::Range)?;
            self.add(a, target, code, change)
        }
        Ok(())
    }
    #[inline(never)]
    pub fn commit(&self, c: &mut Call) -> Check {
        let s = self.s;
        let count = c.reserve(1)?;
        let mut n = 0;
        for j in 0..self.n {
            let f = Field::restore(s, s.get(ORDER + j));
            let mut delta = s.get(VALUE + j) as i32;
            if delta == 0 {
                continue;
            }
            if (10..18).contains(&f.code) {
                delta = delta.clamp(-1500, 1500)
            }
            let k = TOTAL + f.actor.id;
            let weight = if f.code < 10 {
                1
            } else if f.code < 18 {
                2
            } else {
                0
            };
            s.put(k, s.get(k) + weight * delta.unsigned_abs());
            c.emit(f.external(delta))?;
            f.update(delta);
            n += 1;
        }
        c.fill(count, n);
        Ok(())
    }
    pub fn importance(&self, id: u32, involved: bool) -> u32 {
        (self.s.get(TOTAL + id) + 3000 * involved as u32).min(10000)
    }
}
impl Scene {
    pub fn publish(self, c: &mut Call) -> Check {
        c.put(self.live.count_ones())?;
        for i in self.ids() {
            let a = self.actor(i);
            for k in 0..WORDS {
                c.put(a.get(k) as u32)?
            }
        }
        Ok(())
    }
}
