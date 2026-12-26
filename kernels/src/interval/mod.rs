//! Carry an entire cast across scene boundaries, including offstage
//! characters. Time changes lasting state without allocating per day.
mod carry;
mod end;
mod groups;

use crate::{
    rules::{Call, Check, Fault, Rule, require},
    scene::Scene,
};

struct Interval {
    seed: u32,
    s: Scene,
    together: [u32; 8],
    days: u32,
}
impl Interval {
    fn read(c: &mut Call, min: u32) -> Check<Self> {
        let seed = c.next()?;
        let live = c.range(min, 255)?;
        let s = Scene::frozen(c, live)?;
        require(
            s.live & (s.live + 1) == 0 && live & !s.live == 0,
            Fault::Missing,
        )?;
        let days = c.next()? / 24;
        let groups = c.table(1)?;
        require(groups.n <= 256, Fault::Capacity)?;
        let mut together = [0; 8];
        for i in 0..groups.n {
            let group = groups.at(i, 0);
            require(group & !s.live == 0, Fault::Missing)?;
            for id in s.ids() {
                if group & (1 << id) != 0 {
                    together[id as usize] |= group
                }
            }
        }
        Ok(Self {
            seed,
            s,
            together,
            days,
        })
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Interlude => Interval::read(c, 1)?.close(c),
        Rule::Adjourn => {
            groups::normalize(c)?;
            Interval::read(c, 0)?.close(c)
        }
        _ => Err(Fault::Unknown),
    }
}
