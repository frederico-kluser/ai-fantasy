//! Intermediate shortlist. Every candidate plan is scoped to a
//! possible actor ID, with the final slot reserved for the group.
use super::{Desk, Mask, TOPICS, topic_at};
use crate::{
    rules::{Call, Check, Fault, NONE, require},
    scene::Scene,
};
impl Mask {
    fn read(c: &mut Call) -> Check<Self> {
        let mut m = [0; 8];
        for v in &mut m {
            *v = c.range(0, 255)?
        }
        for _ in 0..5 {
            c.next()?;
        }
        let mut witness = [0; 11];
        for v in &mut witness {
            *v = c.next()?
        }
        let fact = witness[0];
        if fact != NONE {
            require(
                witness[2] < 8 && witness[9] < 256 && witness[10] <= 1,
                Fault::Range,
            )?
        }
        let ready = if fact != NONE && witness[10] == 0 && (witness[8] as i32) > 0 {
            witness[9]
        } else {
            0
        };
        Ok(Self {
            m,
            ready,
            fact,
            benefit: witness[2],
            offers: c.range(0, 511)?,
        })
    }
}

impl Desk {
    fn read_topics(&self, c: &mut Call, id: u32) -> Check {
        let who = c.next()?;
        require(who == if id == 8 { NONE } else { id }, Fault::Conflict)?;
        let objects = c.range(0, 511)?;
        let active = c.team().lane == id;
        if active {
            self.s.put(TOPICS + id, objects)
        }
        for (act, max) in [
            (0, 10),
            (1, 4),
            (2, 4),
            (3, 5),
            (4, 4),
            (5, 4),
            (6, 1),
            (9, 1),
            (10, 2),
        ] {
            let t = c.table(2)?;
            require(t.n <= max, Fault::Capacity)?;
            let p = topic_at(id, act);
            if active {
                self.s.put(p, t.n)
            }
            for i in 0..t.n {
                let kind = t.at(i, 0);
                require(kind < 9, Fault::Range)?;
                if active {
                    self.s.put(p + 1 + 2 * i, kind);
                    self.s.put(p + 2 + 2 * i, t.at(i, 1))
                }
            }
        }
        Ok(())
    }
    pub(super) fn read(c: &mut Call) -> Check<Self> {
        let s = Scene::frozen(c, 255)?;
        let id = c.range(0, 7)?;
        require(s.here(id), Fault::Missing)?;
        let mask = Mask::read(c)?;
        let others = s.live & !(1 << id);
        require(mask.m.iter().all(|&v| v & !others == 0), Fault::Conflict)?;
        let count = c.next()?;
        require(count == s.live.count_ones(), Fault::Conflict)?;
        let desk = Self {
            s,
            a: s.actor(id),
            mask,
        };
        for who in s.ids().filter(|&u| u != id).chain([8]) {
            desk.read_topics(c, who)?
        }
        c.team().sync();
        Ok(desk)
    }
}
