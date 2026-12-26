//! DIL-03. A trajectory reads an earlier private memory, practices, then
//! revises on dated testimony. A pair shares its real workshop and costs.
mod compare;
mod opening;
mod review;

use crate::draws::Key;
use crate::mind::Journal;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use opening::{Class, Cue};
use review::Opinion;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
struct Decision {
    version: u32,
    prob: u32,
    trust: i32,
    utility: i32,
    task: bool,
}
struct Story {
    cues: List,
    reports: List,
    memory: Cue,
    points: [Decision; 3],
    told: bool,
}
struct Setting {
    owner: u32,
    birth: i32,
    year: u32,
    cuts: [u32; 3],
    finish: u32,
    topic: u32,
    adverse: u32,
    want: u32,
    trust: i32,
    cost: u32,
    stake: i32,
    loss: i32,
    open: bool,
    training: Class,
    hearer: u32,
    audience: List,
}
fn draw(c: &mut Call, key: Key, owner: u32, time: u32, where_: [u32; 2]) -> Check {
    let [position, purpose] = where_;
    let address = [
        0x40000001 | (position << 8),
        (17 << 8) | purpose,
        owner,
        time,
    ];
    let r = key.draw(address, 10000, 64).ok_or(Fault::Rejected)?;
    c.emit([r.word, r.attempt, r.value])
}

impl Setting {
    #[inline(never)]
    fn story(&self, c: &mut Call) -> Check<Story> {
        let i = c.range(0, 65535)?;
        draw(c, Key(17, 23), self.owner, self.cuts[0], [i, 85])?;
        draw(c, Key(123, 456), self.owner, self.cuts[2], [0, 84])?;
        let cues = c.table(5)?;
        let memory = self.recall(c, cues)?;
        let reports = c.table(7)?;
        let mut diary = Journal::read(reports, self.owner, self.topic)?;
        let mut opinion = Opinion::new(self.trust);
        let mut points = [Decision::default(); 3];
        for (p, &at) in points.iter_mut().zip(&self.cuts) {
            *p = opinion.consider(c, self, &mut diary, (at, memory.attachment))?
        }
        let told = self.close(c, points[2].task)?;
        Ok(Story {
            cues,
            reports,
            memory,
            points,
            told,
        })
    }
    fn close(&self, c: &mut Call, take: bool) -> Check<bool> {
        let mut free = self.training.tools;
        let mut held = 0;
        if take {
            free = free.checked_sub(1).ok_or(Fault::Funds)?;
            held += 1
        }
        let accomplished = take && self.open && self.finish < self.training.expires;
        let step = if accomplished {
            self.training.method
        } else {
            NONE
        };
        c.emit([accomplished as u32, step, held, self.finish])?;
        free = free.checked_add(held).ok_or(Fault::Funds)?;
        held = 0;
        let seen = |who| (0..self.audience.n).any(|i| self.audience.at(i, 0) == who);
        require(
            self.hearer != self.owner && seen(self.hearer) && seen(self.owner),
            Fault::Denied,
        )?;
        let balanced = free == self.training.tools;
        require(balanced, Fault::Conflict)?;
        c.emit([
            accomplished as u32,
            accomplished as u32,
            1,
            held,
            balanced as u32,
        ])?;
        Ok(accomplished)
    }
}

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(
        matches!(code, Rule::Journey | Rule::Contrast),
        Fault::Unknown,
    )?;
    let shared = Setting::read(c)?;
    let one = shared.story(c)?;
    if code == Rule::Contrast {
        let two = shared.story(c)?;
        shared.contrast(c, &one, &two)?
    }
    Ok(())
}
