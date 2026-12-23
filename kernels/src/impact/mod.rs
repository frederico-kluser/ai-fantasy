//! Preserve private readings and separately appraise the unmodified
//! tone for the author. Effects accumulate before the first write to an
//! actor. A failed reduction never commits a partial row.
mod catalog;
mod context;
mod readers;
mod rows;
mod scale;
mod sender;
use crate::{
    changes::Changes,
    people::Actor,
    rules::{Call, Check, Fault, NONE, Rule, require},
    scene::{Scene, Theatre},
    utterance::Label,
};
use context::Answer;

struct Event {
    s: Scene,
    author: Actor,
    label: Label,
    answer: Answer,
    unit: i32,
    heard: u32,
    seen: u32,
    direct: u32,
    targets: u32,
    tones: [u32; 8],
}
impl Event {
    fn read(c: &mut Call, s: Scene) -> Check<Self> {
        let id = c.range(0, 7)?;
        require(s.here(id), Fault::Missing)?;
        let label = Label::read(c)?;
        let band = c.next()?;
        require(
            label.intensity <= 10000 && (band == NONE || band < 5),
            Fault::Range,
        )?;
        let answer = Answer::read(s, id, label, band)?;
        let unit = label.intensity as i32 * 800 / 10000;
        let mut e = Self {
            s,
            author: s.actor(id),
            label,
            answer,
            unit: if answer.band == 2 { unit / 2 } else { unit },
            heard: 0,
            direct: 0,
            seen: 0,
            targets: 0,
            tones: [NONE; 8],
        };
        e.listeners(c.table(3)?)?;
        Ok(e)
    }
    fn ids(&self, mask: u32) -> impl Iterator<Item = u32> {
        (0..8).filter(move |&id| mask & (1 << id) != 0)
    }
    fn real(&self, id: u32) -> i32 {
        self.s.get(512 + id) as i32
    }
    fn judgments(&self, c: &mut Call, mask: u32, key: u32) -> Check {
        c.put(mask.count_ones())?;
        for id in self.ids(mask) {
            c.emit([id, self.s.get(key + id)])?
        }
        Ok(())
    }
    fn involved(&self, id: u32) -> bool {
        let l = self.label;
        id == self.author.id
            || (l.topic.kind == 0 && l.topic.arg == id)
            || l.specified(id)
            || l.targets == NONE && self.direct & (1 << id) != 0
    }
    fn record(&self, c: &mut Call, d: &Changes) -> Check {
        let bad = self.ids(self.targets).any(|id| self.real(id) <= -1);
        c.emit([self.answer.band, (bad as u32) << self.author.id])?;
        let pos = c.reserve(1 + 2 * (1 + self.heard.count_ones()))?;
        self.judgments(c, self.direct, 520)?;
        self.judgments(c, self.targets, 512)?;
        d.commit(c)?;
        c.fill(pos, 1 + self.heard.count_ones());
        let mut next = pos + 1;
        for id in core::iter::once(self.author.id).chain(self.ids(self.heard)) {
            c.fill(next, id);
            c.fill(next + 1, d.importance(id, self.involved(id)));
            next += 2;
        }
        self.s.publish(c)
    }
    fn evaluate(self, c: &mut Call) -> Check {
        let r = c.team();
        if r.lane < 8 && self.targets & (1 << r.lane) != 0 {
            let a = self.s.actor(r.lane);
            self.s.put(512 + a.id, self.actual(a) as u32)
        }
        r.sync();
        if r.lane != 0 {
            return Ok(());
        }
        let mut d = Changes::new(self.s);
        self.interpretations(&mut d);
        self.reaction(&mut d);
        self.interrupt(&mut d);
        self.ignored(&mut d);
        self.relief(&mut d);
        self.record(c, &d)
    }
}
fn changes(c: &mut Call, s: Scene) -> Check {
    if c.team().lane != 0 {
        return Ok(());
    }
    let mut d = Changes::new(s);
    d.import(c.table(5)?)?;
    d.commit(c)?;
    s.publish(c)
}
pub(crate) fn apply(rule: Rule, c: &mut Call) -> Check {
    let stage = Theatre::read(c)?;
    match rule {
        Rule::Reaction => Event::read(c, stage.state)?.evaluate(c),
        Rule::Changes => changes(c, stage.state),
        _ => Err(Fault::Unknown),
    }
}
