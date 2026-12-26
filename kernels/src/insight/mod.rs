//! The author only uses its own perception, obligations and memories.
//! One lane analyses each listener before ranking topics in stable ID order.
mod attention;
mod intentions;
mod interest;
mod subjects;

use crate::{
    people::Actor,
    rules::{Call, Check, Fault, NONE, Rule, require},
    scene::Scene,
};
const FLAGS: u32 = 9600;
const REPAIR: u32 = 9620;
const WITNESS: u32 = 9630;
const MENU: u32 = 9700;
const WIDTH: u32 = 104;

#[derive(Clone, Copy)]
struct Eye {
    s: Scene,
    a: Actor,
    other: u32,
}
impl Eye {
    fn read(c: &mut Call) -> Check<Self> {
        let s = Scene::frozen(c, 255)?;
        let id = c.range(0, 7)?;
        require(s.here(id), Fault::Missing)?;
        require(s.turns.tick < NONE - 60, Fault::Time)?;
        Ok(Self {
            s,
            a: s.actor(id),
            other: s.live & !(1 << id),
        })
    }
    fn witnesses(self) -> impl Iterator<Item = u32> {
        self.s.ids().filter(move |&i| i != self.a.id)
    }
    fn store<const N: usize>(self, at: u32, v: [u32; N]) {
        for (i, x) in v.into_iter().enumerate() {
            self.s.put(at + i as u32, x)
        }
    }
    fn output(&self, c: &mut Call) -> Check {
        for (at, n) in [(FLAGS, 8), (REPAIR, 5), (WITNESS, 11)] {
            for i in 0..n {
                c.put(self.s.get(at + i))?
            }
        }
        c.emit([self.offers(), self.s.live.count_ones()])?;
        for id in self.witnesses().chain([8]) {
            let first = MENU + WIDTH * id;
            for i in 1..=self.s.get(first) {
                c.put(self.s.get(first + i))?
            }
        }
        Ok(())
    }
    fn conclude(self, c: &mut Call) -> Check {
        let r = c.team();
        let s = self.s;
        if r.lane < 8 && self.other & (1 << r.lane) != 0 {
            s.put(FLAGS + 10 + r.lane, self.perceive(r.lane))
        }
        r.sync();
        if r.lane < 8 {
            let mask = self.witnesses().fold(0, |m, id| {
                m | (((s.get(FLAGS + 10 + id) >> r.lane) & 1) << id)
            });
            let result = if r.lane == 5 && mask.count_ones() != 1 {
                0
            } else {
                mask
            };
            s.put(FLAGS + r.lane, result)
        }
        r.sync();
        match r.lane {
            0 => self.store(REPAIR, self.intention()),
            1 => self.store(WITNESS, self.mediate()),
            _ => (),
        }
        r.sync();
        if r.lane < 8 && self.other & (1 << r.lane) != 0 || r.lane == 8 {
            self.topics(r.lane)
        }
        r.sync();
        if r.lane != 0 {
            return Ok(());
        }
        self.output(c)
    }
}
pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    require(rule == Rule::Insight, Fault::Unknown)?;
    Eye::read(c)?.conclude(c)
}
