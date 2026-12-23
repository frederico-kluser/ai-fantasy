use super::{Forge, catalog::ARCHETYPES};
use crate::{
    people::*,
    rules::{Call, Check, Fault, NONE, require},
    streams::Chance,
};

const DEFICITS: [u32; 9] = [2, 3, 4, 8, 9, 10, 11, 12, 13];

struct Plan {
    archetype: usize,
    dominant: u32,
    chosen: u32,
    friendly: bool,
    locked: bool,
}
impl Plan {
    fn read(c: &mut Call, f: &mut Forge, id: u32) -> Check<Self> {
        let archetype = c.range(0, 15)? as usize;
        f.day[id as usize] = c.range(0, 6)?;
        let picks = [c.next()?, c.next()?];
        let dominant = dominants(archetype, picks)?;
        let chosen = c.next()?;
        require(chosen == NONE || chosen < 10, Fault::Range)?;
        let friendly = c.range(0, 1)? != 0;
        let cell = f.setting.cell(c.next()?, c.next()?)?;
        require(cell == NONE || !f.cell.contains(&cell), Fault::Duplicate)?;
        f.cell[id as usize] = cell;
        let locked = c.range(0, 1)? != 0;
        Ok(Self {
            archetype,
            dominant,
            chosen,
            friendly,
            locked,
        })
    }
    fn range(&self, i: u32) -> (u32, i32, i32) {
        let row = &ARCHETYPES[self.archetype];
        match i {
            0..10 => {
                let cited = row[i as usize];
                if cited == -10001 {
                    (12, -2000, 2000)
                } else {
                    (12, bipolar(cited - 1500), bipolar(cited + 1500))
                }
            }
            10..13 => {
                if row[10] & (1 << (i - 10)) != 0 {
                    (13, 6500, 8500)
                } else {
                    (13, 3500, 6500)
                }
            }
            13..28 => {
                if self.dominant & (1 << (i - 13)) != 0 {
                    (14, 7000, 9000)
                } else {
                    (14, 2000, 5000)
                }
            }
            _ => {
                if self.dominant & (1 << DEFICITS[(i - 28) as usize]) != 0 {
                    (15, 4000, 6000)
                } else {
                    (15, 2000, 4000)
                }
            }
        }
    }
}
fn dominants(index: usize, picks: [u32; 2]) -> Check<u32> {
    require(picks[1] == NONE || picks[1] != picks[0], Fault::Duplicate)?;
    let mut selected = 0u32;
    let built = &ARCHETYPES[index][11..];
    for d in picks.into_iter().chain(built.iter().map(|&v| v as u32)) {
        if d == NONE {
            continue;
        }
        require(d < 15, Fault::Range)?;
        if selected.count_ones() < 3 {
            selected |= 1 << d
        }
    }
    Ok(selected)
}
fn slot(i: u32) -> u32 {
    match i {
        0..10 => TRAITS + i,
        10..13 => APT + (i - 10),
        13..28 => WEIGHT + (i - 13),
        _ => NEED + DEFICITS[(i - 28) as usize],
    }
}
fn prepare(a: Actor) {
    for i in 0..8 {
        let link = a.link(i);
        a.set(link, -1);
        for k in DIR..=VIEW {
            a.set(link + k, -1)
        }
        a.set(link + VIEW + 4, -1);
    }
}
fn tag_at(mut bits: u32, rank: u32) -> u32 {
    for _ in 0..rank {
        bits &= bits - 1
    }
    bits.trailing_zeros()
}
impl Forge {
    pub(super) fn characters(&mut self, c: &mut Call) -> Check {
        for id in 0..self.people.n {
            let a = self.people.actor(id);
            prepare(a);
            let plan = Plan::read(c, self, id)?;
            self.traits(c, a, &plan)?;
            self.tags(c, a, &plan)?
        }
        Ok(())
    }
    #[inline(never)]
    fn traits(&mut self, c: &mut Call, a: Actor, plan: &Plan) -> Check {
        let mut dominant = 0;
        for i in 0..37 {
            let x = if plan.locked {
                if i < 10 {
                    signed(c)?
                } else {
                    c.range(0, 10000)? as i32
                }
            } else {
                let (purpose, lo, hi) = plan.range(i);
                self.sample(c, a.id, purpose, (lo, hi))?
            };
            if (13..28).contains(&i) && x >= 7000 {
                dominant += 1
            }
            a.set(slot(i), x);
            self.save(a.id * 44 + i, x as u32)
        }
        require((2..=3).contains(&dominant), Fault::Conflict)
    }
    fn random_tag(&mut self, c: &mut Call, a: Actor, mask: u32) -> Check<(u32, i32)> {
        let rank = self.draw(c, a.id, 17, Chance::Raw(10 - mask.count_ones()))?;
        let id = tag_at(1023 ^ mask, rank);
        let fear = self.draw(c, a.id, 18, Chance::Test(7000))? != 0;
        let range = if fear { (-8000, -4000) } else { (3000, 6000) };
        Ok((id, self.sample(c, a.id, 19, range)?))
    }
    #[inline(never)]
    fn tags(&mut self, c: &mut Call, a: Actor, plan: &Plan) -> Check {
        let n = if plan.locked {
            c.range(0, 3)?
        } else {
            self.draw(c, a.id, 16, Chance::Raw(3))? + (plan.chosen != NONE) as u32
        };
        let base = a.id * 44 + 37;
        self.save(base, n);
        let mut mask = 0;
        for i in 0..n {
            let (id, value) = if plan.locked {
                (c.range(0, 9)?, signed(c)?)
            } else if i == 0 && plan.chosen != NONE {
                (plan.chosen, if plan.friendly { 5000 } else { -6000 })
            } else {
                self.random_tag(c, a, mask)?
            };
            require(mask & (1 << id) == 0, Fault::Duplicate)?;
            mask |= 1 << id;
            a.set(TAGS + 1 + id, value);
            self.save(base + 1 + 2 * i, id);
            self.save(base + 2 + 2 * i, value as u32)
        }
        a.set(TAGS, mask as i32);
        Ok(())
    }
    pub(super) fn drafts(&self, c: &mut Call) -> Check {
        c.put(self.people.n)?;
        for i in 0..self.people.n {
            let n = 38 + 2 * self.load(44 * i + 37);
            for j in 0..n {
                c.put(self.load(44 * i + j))?
            }
        }
        Ok(())
    }
}
