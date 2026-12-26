//! Check independent copies before releasing any interpretation.
use super::*;
pub(super) struct Scene {
    pub at: u32,
    pub pending: u32,
    pub attention: List,
    cast: List,
    width: u32,
    vision: u32,
    blocks: List,
}
impl Scene {
    pub fn read(c: &mut Call, meeting: u32) -> Check<Self> {
        let [id, at, pending, waiting] = fixed(c)?;
        require(id == meeting && waiting == 0, Fault::Conflict)?;
        let (attention, cast) = (c.table(1)?, c.table(2)?);
        let (width, height) = (c.range(1, 48)?, c.range(1, 48)?);
        let (vision, blocks) = (c.next()?, c.table(1)?);
        require(blocks.n == (width * height).div_ceil(32), Fault::Invalid)?;
        require(
            (1..=8).contains(&cast.n) && attention.n <= cast.n,
            Fault::Invalid,
        )?;
        for i in 0..cast.n {
            let cell = cast.at(i, 1);
            require(cell == NONE || cell < width * height, Fault::Range)?;
            let id = cast.at(i, 0);
            require(
                id != NONE && !(0..i).any(|j| cast.at(j, 0) == id),
                Fault::Duplicate,
            )?
        }
        Ok(Self {
            at,
            pending,
            attention,
            cast,
            width,
            vision,
            blocks,
        })
    }
    pub fn actor(&self, j: u32) -> Check<u32> {
        require(j < self.cast.n, Fault::Invalid)?;
        Ok(self.cast.at(j, 0))
    }
    pub fn sees(&self, actor: u32, reader: u32) -> bool {
        let Some(i) = (0..self.cast.n).find(|&i| self.cast.at(i, 0) == reader) else {
            return false;
        };
        let (from, to) = (self.cast.at(i, 1), self.cast.at(actor, 1));
        if from == NONE || to == NONE {
            return false;
        }
        if ray::distance(self.width, from, to) > self.vision {
            return false;
        }
        let mut clear = true;
        ray::between(self.width, from, to, |cell| {
            clear &= self.blocks.at(cell / 32, 0) & (1 << (cell % 32)) == 0
        });
        clear
    }
}
pub(super) struct Decision {
    pub at: u32,
    pub legacy: u32,
    pub actor: u32,
    pub resident: u32,
    pub label: Label,
    tick: u32,
    ticks: u32,
    listeners: List,
}
impl Decision {
    pub fn read(c: &mut Call, s: &Scene, fact: u32) -> Check<Self> {
        let [at, tick, ticks, executed, archived, legacy, actor, resident] = fixed(c)?;
        require(
            s.at == at && s.pending == ticks && executed == 0 && archived == fact,
            Fault::Conflict,
        )?;
        let (label, listeners) = (Label::read(c)?, c.table(3)?);
        if actor == NONE {
            require(
                legacy == NONE && resident == NONE && label.act() == NONE && listeners.n == 0,
                Fault::Conflict,
            )?
        } else {
            require(
                legacy != NONE && s.actor(actor)? == resident,
                Fault::Conflict,
            )?;
            require(label.act() < 20 && label.tone() < 6, Fault::Invalid)?
        }
        Ok(Self {
            at,
            tick,
            ticks,
            legacy,
            actor,
            resident,
            label,
            listeners,
        })
    }
    pub fn event(&self, c: &mut Call, s: &Scene) -> Check<List> {
        let [tick, ticks, legacy, actor] = fixed(c)?;
        let (label, listeners) = (Label::read(c)?, c.table(3)?);
        require(
            tick == self.tick && legacy == self.legacy && actor == self.actor,
            Fault::Conflict,
        )?;
        require(self.actor == NONE || ticks == self.ticks, Fault::Conflict)?;
        require(
            self.label.matches(&label) && self.listeners.n == listeners.n,
            Fault::Conflict,
        )?;
        require(listeners.n < 8, Fault::Conflict)?;
        for i in 0..listeners.n {
            let j = listeners.at(i, 0);
            let p = listeners.at(i, 1);
            require(j == self.listeners.at(i, 0) && j != actor, Fault::Conflict)?;
            require(s.actor(j)? == self.listeners.at(i, 1), Fault::Conflict)?;
            require(p == self.listeners.at(i, 2) && p <= 2, Fault::Conflict)?;
            require(!(0..i).any(|k| listeners.at(k, 0) == j), Fault::Conflict)?;
        }
        Ok(listeners)
    }
}
pub(super) struct Source {
    pub done: u32,
    pub participants: List,
    pub copies: List,
}
impl Source {
    pub fn read(c: &mut Call, cmd: &Decision, s: &Scene, fact: u32) -> Check<Self> {
        let [id, at, done, observation, resident, term] = fixed(c)?;
        let (participants, copies) = (c.table(1)?, c.table(6)?);
        require(id == fact && at == cmd.at && done >= at, Fault::Conflict)?;
        if cmd.actor == NONE {
            require(
                observation == 1 && same(participants, s.attention),
                Fault::Conflict,
            )?
        } else {
            require(
                resident == cmd.resident && term == cmd.label.act(),
                Fault::Conflict,
            )?;
            require(copies.n == cmd.listeners.n + 1, Fault::Conflict)?
        }
        Ok(Self {
            done,
            participants,
            copies,
        })
    }
}
