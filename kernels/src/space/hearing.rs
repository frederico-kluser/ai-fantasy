use super::{Grid, ray};
pub(super) use crate::acoustics::Voice;
use crate::{
    acoustics::band,
    rules::{Call, Check},
};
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
