use super::{Forge, catalog::*};
use crate::{
    people::*,
    rules::{Call, Check, Fault, NONE, require},
    streams::Chance,
};
#[derive(Clone, Copy)]
pub(super) struct Setting {
    pub open: bool,
    place: usize,
    grid: usize,
    weather: usize,
    natural: u32,
    start: u32,
    player: u32,
    manual: u32,
}
impl Setting {
    pub fn read(c: &mut Call) -> Check<Self> {
        let open = c.range(0, 1)? == 1;
        let place = c.range(0, 9)? as usize;
        let grid = c.range(0, 9)? as usize;
        let weather = c.range(0, 7)? as usize;
        let natural = c.next()?;
        require(natural == NONE || natural < 10, Fault::Range)?;
        let (start, player, manual) = (c.range(0, 1439)?, c.next()?, c.range(0, 1)?);
        Ok(Self {
            open,
            place,
            grid,
            weather,
            natural,
            start,
            player,
            manual,
        })
    }
    pub fn validate(self, total: u32) -> Check {
        require(
            !self.open || self.player == NONE || self.player < total,
            Fault::Range,
        )
    }
    pub fn cell(self, x: u32, y: u32) -> Check<u32> {
        if !self.open || x == NONE && y == NONE {
            return Ok(NONE);
        }
        let data = MAPS[self.grid];
        require(x < data[0] && y < data[1], Fault::Range)?;
        let i = y * data[0] + x;
        require(
            (data[3 + (i / 6) as usize] >> (5 * (i % 6))) & 7 < 4,
            Fault::Range,
        )?;
        Ok(i)
    }
    pub fn emit(self, c: &mut Call) -> Check {
        if !self.open {
            return Ok(());
        }
        for &x in MAPS[self.grid] {
            c.put(x)?
        }
        let mut p = PLACES[self.place];
        if self.natural != NONE {
            p[5] |= 1 << self.natural
        }
        for &x in &p[..7] {
            c.put(x as u32)?
        }
        c.put(self.weather as u32)?;
        c.emit(WEATHER[self.weather].map(|x| x as u32))?;
        c.emit([self.start, p[7] as u32, self.player, self.manual])
    }
}
impl Forge {
    #[inline(never)]
    pub(super) fn open(&mut self, c: &mut Call) -> Check {
        for id in 0..self.people.n {
            let a = self.people.actor(id);
            let d = &DAYS[self.day[id as usize] as usize];
            for i in 0..7 {
                let value = self.sample(c, id, 24, (d[i * 2], d[i * 2 + 1]))?;
                a.set(BODY + i as u32, value);
            }
            a.set(NEED, scale((a.greatest() - 5000) * 2));
            for i in 0..10 {
                let (lo, hi) = (d[14 + 2 * i], d[15 + 2 * i]);
                if lo >= 0 {
                    a.set(MOOD + i as u32, self.sample(c, id, 25, (lo, hi))?)
                }
            }
        }
        for id in 0..self.people.n {
            if self.cell[id as usize] == NONE {
                self.place(c, id)?
            }
            self.people.actor(id).set(0, self.cell[id as usize] as i32)
        }
        Ok(())
    }
    fn place(&mut self, c: &mut Call, id: u32) -> Check {
        let mut free = [0; 8];
        let mut n = 0;
        for p in STARTS[self.setting.grid] {
            if !self.cell.contains(&p) {
                free[n] = p;
                n += 1
            }
        }
        require(n != 0, Fault::Capacity)?;
        let chosen = self.draw(c, id, 26, Chance::Raw(n as u32))?;
        self.cell[id as usize] = free[chosen as usize];
        Ok(())
    }
}
