#[cfg(any(feature = "space", feature = "direction", feature = "march"))]
use crate::rules::{Call, Check};
use crate::{ray, terrain::Grid};
#[derive(Clone, Copy)]
pub(crate) struct Voice {
    volume: u32,
    pub open: u32,
}
impl Voice {
    #[cfg(any(feature = "space", feature = "direction", feature = "march"))]
    pub const WHISPER: Self = Self { volume: 0, open: 1 };
    #[cfg(any(feature = "space", feature = "direction", feature = "march"))]
    pub fn read(c: &mut Call) -> Check<Self> {
        let volume = c.range(0, 2)?;
        let noise = c.range(0, 10_000)?;
        Ok(Self::new(volume, noise))
    }
    pub fn new(volume: u32, noise: u32) -> Self {
        let open = [1, 8 - noise / 2000, 30][volume as usize];
        Self { volume, open }
    }
    pub fn range(self, kind: u32) -> u32 {
        match (self.volume, kind) {
            (2, 6) | (1, 4) => self.open / 2,
            (0 | 1, 3 | 6) => 0,
            _ => self.open,
        }
    }
    pub fn earshot(self, g: Grid, from: u32, to: u32) -> u32 {
        let mut heard = self.open;
        ray::between(g.width, from, to, |p| {
            heard = heard.min(self.range(g.kind(p)))
        });
        band(ray::distance(g.width, from, to), heard)
    }
}
pub(crate) fn band(dist: u32, heard: u32) -> u32 {
    (dist > heard) as u32 + (dist > 2 * heard) as u32
}
