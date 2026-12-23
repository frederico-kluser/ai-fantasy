use super::{
    Forge,
    catalog::SIDES,
    graph::{EVENTS, ORDER, pair},
};
use crate::{
    people::*,
    rules::{Call, Check, NONE},
};

fn limits(cited: i32) -> (i32, i32) {
    if cited < 0 {
        (0, 500)
    } else {
        (scale(cited - 1000), scale(cited + 1000))
    }
}
impl Forge {
    pub(super) fn relationships(&mut self, c: &mut Call) -> Check {
        for lo in 0..self.people.n {
            for hi in lo + 1..self.people.n {
                let p = pair(lo, hi);
                if self.load(p) == 0 {
                    continue;
                }
                self.side(c, p, 0)?;
                self.side(c, p, 1)?;
                self.events(c, p)?;
                self.inspect(lo, hi)
            }
        }
        self.hook(c)
    }
    #[inline(never)]
    fn side(&mut self, c: &mut Call, p: u32, i: u32) -> Check {
        let id = self.load(p + 1 + i);
        let other = self.load(p + 2 - i);
        let a = self.people.actor(id);
        let k = a.link(other);
        let def = &SIDES[(self.load(p + 3) * 2 + i) as usize];
        a.set(k, self.load(p + 4 + i) as i32);
        for j in 0..8 {
            let pos = p + 10 + i * 8 + j;
            if self.load(p + 7) == 0 {
                let v = self.sample(c, id, 20, limits(def[j as usize + 2]))?;
                self.save(pos, v as u32)
            }
            a.set(k + AXIS + j, self.load(pos) as i32)
        }
        for d in 0..4 {
            if def[1] & (1 << d) != 0 {
                a.set(k + DIR + d, 3000)
            }
        }
        Ok(())
    }
    fn events(&mut self, c: &mut Call, p: u32) -> Check {
        let (a, b) = (self.load(p + 1), self.load(p + 2));
        for j in 0..self.load(p + 9) {
            let q = EVENTS + 3 * (self.load(p + 8) + j);
            let (event, who, flag) = (self.load(q), self.load(q + 1), self.load(q + 2));
            let secret = if flag == NONE {
                self.secret(c, who, event)?
            } else {
                flag == 1
            };
            self.save(q + 2, secret as u32);
            let target = if who == a { b } else { a };
            self.remember(event, who, target, secret)
        }
        Ok(())
    }
    pub(super) fn bonds(&self, c: &mut Call) -> Check {
        c.put(self.pairs)?;
        for j in 0..self.pairs {
            let p = self.load(ORDER + j);
            c.emit([self.load(p + 1), self.load(p + 2), self.load(p) - 1])?;
            for i in 0..16 {
                c.put(self.load(p + 10 + i))?
            }
            let n = self.load(p + 9);
            c.put(n)?;
            for k in 0..n {
                c.put(self.load(EVENTS + 3 * (self.load(p + 8) + k) + 2))?
            }
        }
        Ok(())
    }
}
pub(super) fn finish(a: Actor, n: u32) {
    let traits = core::array::from_fn(|j| a.get(TRAITS + j as u32));
    let shifts = core::array::from_fn(|j| bipolar(a.get(SHIFT + j as u32)));
    for (k, base) in baselines(&traits, &shifts).into_iter().enumerate() {
        a.set(SHIFT + k as u32, shifts[k]);
        a.set(BASE + k as u32, base);
        a.set(MOOD + k as u32, base)
    }
    for k in 0..15 {
        a.bump(NEED + k, 0)
    }
    for j in 0..n {
        let b = a.link(j);
        for k in AXIS..DIR {
            a.bump(b + k, 0)
        }
        for k in DIR..VIEW {
            if a.get(b + k) >= 0 {
                a.bump(b + k, 0)
            }
        }
    }
}
