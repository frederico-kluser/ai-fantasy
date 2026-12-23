//! Build a complete cast with its two ordered random streams. Each
//! independent world has a private arena. Only the draw owner publishes
//! the transcript, including the drafts used to lock a later generation.
mod bonds;
mod catalog;
mod draft;
mod graph;
mod history;
use crate::opening;
mod random;
mod scene;

use crate::{
    people::People,
    rules::{Call, Check, Fault, NONE, Rule},
    streams::{Options, Streams},
};

struct Forge {
    people: People,
    streams: Streams,
    options: Options,
    setting: opening::Setting,
    day: [u32; 8],
    cell: [u32; 8],
    pairs: u32,
    facts: u32,
    known: u32,
    tense: bool,
    hook: bool,
}

impl Forge {
    fn read(c: &mut Call, create: bool) -> Check<Self> {
        let streams = Streams::seeded(c.next()?, c.next()?, c.next()?);
        let setting = opening::Setting::read(c)?;
        crate::rules::require(!create || setting.open, Fault::Invalid)?;
        let n = c.range(1, 8)?;
        setting.validate(n)?;
        Ok(Self {
            people: if create {
                People::scratch(c, n)
            } else {
                People::create(c, n)?
            },
            streams,
            options: Options::natural(c),
            setting,
            day: [0; 8],
            cell: [NONE; 8],
            pairs: 0,
            facts: 0,
            known: NONE,
            tense: false,
            hook: false,
        })
    }
    #[inline(never)]
    fn save(&self, i: u32, value: u32) {
        let r = self.people.r;
        r.put(r.mode.workspace() as u32 + i, value);
    }
    #[inline(never)]
    fn load(&self, i: u32) -> u32 {
        let r = self.people.r;
        r.get(r.mode.workspace() as u32 + i)
    }
    fn store<const N: usize>(&self, index: u32, values: [u32; N]) {
        for (k, value) in values.into_iter().enumerate() {
            self.save(index + k as u32, value)
        }
    }
    #[inline(never)]
    fn generate(mut self, c: &mut Call, create: bool) -> Check {
        let first = c.reserve(if create { 1 } else { 34 })?;
        self.characters(c)?;
        self.graph(c)?;
        self.relationships(c)?;
        for id in 0..self.people.n {
            bonds::finish(self.people.actor(id), self.people.n)
        }
        if self.setting.open {
            opening::Opening {
                people: self.people,
                live: (1 << self.people.n) - 1,
                streams: &mut self.streams,
                setting: self.setting,
                day: self.day,
                cell: self.cell,
            }
            .open(c)?
        }
        if create {
            c.fill(first, self.streams.seq);
            return self.scene(c);
        }
        self.streams.publish(c, first);
        c.fill(first + 33, self.streams.seq);
        self.history(c)?;
        self.drafts(c)?;
        self.bonds(c)?;
        self.setting.emit(c)
    }
}

pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    if c.team().lane != 0 {
        return Ok(());
    }
    match code {
        Rule::Cast => Forge::read(c, false)?.generate(c, false),
        Rule::Create => Forge::read(c, true)?.generate(c, true),
        _ => Err(Fault::Unknown),
    }
}
