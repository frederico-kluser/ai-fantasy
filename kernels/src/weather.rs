//! Typed context of a scene and the two awareness channels. Positions
//! refer to the current read-only terrain for the entire tick.
use crate::people::{bipolar, scale, signed};
use crate::rules::{Call, Check};
use crate::terrain::Grid;
use crate::{light, ray};

#[derive(Clone, Copy)]
pub(crate) struct Setting {
    pub g: Grid,
    pub danger: i32,
    pub comfort: i32,
    noise: i32,
    base: i32,
    temp: i32,
    tags: u32,
    start: u32,
    flags: u32,
    #[cfg(feature = "social")]
    pub wet: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Now {
    pub stage: Setting,
    pub phase: u32,
    pub light: u32,
    pub vision: u32,
    pub noise: i32,
    pub tags: u32,
}
#[derive(Clone, Copy)]
pub(crate) struct Aware {
    pub distance: u32,
    pub sees: bool,
    pub hears: bool,
}
impl Aware {
    pub fn proximity(self) -> i32 {
        if !self.sees && !self.hears {
            return 0;
        }
        match self.distance {
            0..=1 => 10000,
            2..=3 => 7000,
            4..=6 => 4000,
            7..=12 => 2000,
            _ => 0,
        }
    }
    pub fn bands(self) -> i32 {
        (self.distance > 3) as i32 + (self.distance > 6) as i32 + (self.distance > 12) as i32
    }
}
impl Setting {
    pub fn read(c: &mut Call) -> Check<Self> {
        let g = Grid::read(c)?;
        let (danger, comfort, quiet) = (
            c.range(0, 10000)? as i32,
            c.range(0, 10000)? as i32,
            c.range(0, 10000)? as i32,
        );
        let base = signed(c)?;
        let (lit, place, exposed) = (c.range(0, 1)?, c.range(0, 1023)?, c.range(0, 1)?);
        let (weather, temp) = (c.range(0, 7)?, signed(c)?);
        let noise = scale(quiet + c.range(0, 10000)? as i32);
        let start = c.range(0, 1439)?;
        let storm = (weather == 3) as u32;
        let tags = place | (storm << 6);
        let flags = lit
            | ((place & 4) >> 1)
            | ((exposed * storm) << 2)
            | ((exposed * ((weather == 7) as u32)) << 3);
        Ok(Self {
            g,
            danger,
            comfort,
            noise,
            base,
            temp,
            tags,
            start,
            flags,
            #[cfg(feature = "social")]
            wet: matches!(weather, 2 | 3),
        })
    }
    pub fn thermal(self, p: u32) -> i32 {
        let delta = if self.g.cell(p) & 16 != 0 {
            self.temp / 4
        } else {
            self.temp
        };
        bipolar(self.base + delta)
    }
    pub fn at(self, tick: u32) -> Now {
        let [_, phase, light, vision] = light::clock(self.start, tick, self.flags);
        let tags = self.tags | (((light == 2) as u32) << 2);
        Now {
            stage: self,
            phase,
            light,
            vision,
            noise: self.noise,
            tags,
        }
    }
}
impl Now {
    pub fn emit(self, c: &mut Call) -> Check {
        c.emit([
            self.phase,
            self.light,
            self.vision,
            self.noise as u32,
            self.tags,
        ])
    }
    #[inline(never)]
    pub fn aware(self, a: u32, b: u32) -> Aware {
        let g = self.stage.g;
        let distance = ray::distance(g.width, a, b);
        let mut sight = distance <= self.vision;
        let normal = (8 - self.noise / 2000) as u32;
        let mut range = normal;
        ray::between(g.width, a, b, |p| match g.kind(p) {
            3 | 6 => {
                sight = false;
                range = 0
            }
            4 => range = range.min(normal / 2),
            _ => (),
        });
        Aware {
            distance,
            sees: sight,
            hears: distance <= range,
        }
    }
}
