//! Speech, silence and their private causes remain separate facts.
use super::*;
pub(super) struct Label {
    words: [u32; 11],
    pub group: u32,
    pub targets: List,
}
impl Label {
    pub fn read(c: &mut Call) -> Check<Self> {
        let words = fixed(c)?;
        let group = c.range(0, 1)?;
        let targets = c.table(1)?;
        require(
            targets.n <= 8 && (group == 0 || targets.n == 0),
            Fault::Invalid,
        )?;
        Ok(Self {
            words,
            group,
            targets,
        })
    }
    pub fn matches(&self, other: &Self) -> bool {
        self.words == other.words && self.group == other.group && same(self.targets, other.targets)
    }
    pub fn act(&self) -> u32 {
        self.words[0]
    }
    pub fn tone(&self) -> u32 {
        self.words[1]
    }
    fn meaning(&self) -> u32 {
        match self.act() {
            7 => 0,
            8 if self.words[2] == 6 => 2,
            8 => 1,
            3 => 3,
            11 => 4,
            12 => 5,
            14 | NONE => 6,
            _ => 7,
        }
    }
    fn supports(&self, t: u32) -> bool {
        match self.act() {
            3 => true,
            7 | 8 => match self.words[2] {
                3 => t < 2,
                2 => t == 2,
                6 => true,
                _ => t == NONE,
            },
            _ => t == NONE,
        }
    }
}
pub(super) struct Content(pub [u32; 9]);
impl Content {
    pub fn speak(scene: &Scene, label: &Label, terms: [u32; 4], signed: bool) -> Check<Self> {
        let kind = label.meaning();
        let [t, resource, qty, days] = terms;
        if t == NONE {
            require(terms == [NONE; 4], Fault::Invalid)?
        } else {
            require(t <= 2 && resource != NONE && qty > 0, Fault::Invalid)?;
            require(if t == 0 { days > 0 } else { days == NONE }, Fault::Invalid)?
        }
        require(label.supports(t), Fault::Invalid)?;
        require(!signed || matches!(kind, 0 | 1 | 2 | 4), Fault::Invalid)?;
        let [act, _, object, topic, person, ..] = label.words;
        let subject = if topic == 0 {
            scene.actor(person)?
        } else {
            NONE
        };
        Ok(Self([
            kind, act, object, topic, subject, t, resource, qty, days,
        ]))
    }
}
pub(super) struct Intent(pub [u32; 7]);
impl Intent {
    pub fn validate(&self, cmd: &Decision, c: &mut Call) -> Check {
        let (goals, queries, charges) = (c.table(4)?, c.table(3)?, c.table(3)?);
        let [motive, other, project, query, charge, hidden, value] = self.0;
        if motive == NONE {
            return require(self.0 == [NONE; 7], Fault::Denied);
        }
        let act = cmd.label.act();
        require(
            motive < 9 && other < 20 && act < 20 && other != act,
            Fault::Denied,
        )?;
        require(
            (hidden < 3 && value != NONE) || (hidden == NONE && value == NONE),
            Fault::Denied,
        )?;
        let own =
            |t: List, j, id| t.at(j, 0) == cmd.resident && t.at(j, 1) == cmd.at && t.at(j, 2) == id;
        if project != NONE {
            require(
                (0..goals.n).any(|i| own(goals, i, project) && goals.at(i, 3) == 1),
                Fault::Denied,
            )?
        }
        if query != NONE {
            require(
                (0..queries.n).any(|i| own(queries, i, query)),
                Fault::Denied,
            )?
        }
        if charge != NONE {
            let found = |i| {
                charges.at(i, 0) == cmd.resident
                    && charges.at(i, 1) <= cmd.at
                    && charges.at(i, 2) == charge
            };
            require(act == 14 && (0..charges.n).any(found), Fault::Denied)?
        }
        Ok(())
    }
}
