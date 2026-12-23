use super::{Grid, ray};
use crate::rules::{Call, Check};
#[derive(Clone, Copy)]
pub(super) struct Voice {
    volume: u32,
    open: u32,
}
impl Voice {
    pub const WHISPER: Self = Self { volume: 0, open: 1 };
    pub fn read(c: &mut Call) -> Check<Self> {
        let volume = c.range(0, 2)?;
        let noise = c.range(0, 10_000)?;
        let open = [1, 8 - noise / 2000, 30][volume as usize];
        Ok(Self { volume, open })
    }
    fn range(self, kind: u32) -> u32 {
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
fn band(dist: u32, heard: u32) -> u32 {
    (dist > heard) as u32 + (dist > 2 * heard) as u32
}
pub(super) fn sight(c: &mut Call, g: Grid) -> Check {
    let (a, b) = (g.pos(c)?, g.pos(c)?);
    let voice = Voice::read(c)?;
    let vision = c.next()?;
    let dist = ray::distance(g.width, a, b);
    let (mut clear, mut heard) = (true, voice.open);
    let mut line = [0; 141];
    let mut n = 0;
    ray::between(g.width, a, b, |p| {
        let k = g.kind(p);
        clear &= !matches!(k, 3 | 6);
        heard = heard.min(voice.range(k));
        line[n] = p;
        n += 1
    });
    c.emit([
        dist,
        clear as u32,
        (clear && dist <= vision) as u32,
        voice.open,
        heard,
        band(dist, heard),
        n as u32,
    ])?;
    for &p in &line[..n] {
        c.put(p)?;
    }
    Ok(())
}
