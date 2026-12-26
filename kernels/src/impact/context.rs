use super::{Event, catalog::*};
use crate::{
    motivation::interests,
    people::Actor,
    rules::{Check, Fault, List, NONE, require},
    scene::Scene,
    utterance::{Label, answer},
    verbs::REQUESTS,
};

#[derive(Clone, Copy)]
pub(super) struct Answer {
    pub index: u32,
    pub act: u32,
    pub creditor: u32,
    pub band: u32,
    object: u32,
}
impl Answer {
    pub fn read(s: Scene, author: u32, l: Label, band: u32) -> Check<Self> {
        let index = l.answered(s, author);
        let mut result = Self {
            index,
            act: NONE,
            creditor: NONE,
            band: NONE,
            object: NONE,
        };
        if index == NONE {
            return Ok(result);
        }
        let d = s.book.debts;
        result.act = d.at(index, 3);
        result.creditor = d.at(index, 1);
        require(result.creditor < 8, Fault::Range)?;
        if (7..=10).contains(&result.act) {
            result.band = if band == NONE { answer(l) } else { band };
        }
        let i = s.book.index(d.at(index, 2));
        if i != NONE && s.book.facts.at(i, 1) != NONE {
            result.object = s.book.facts.at(i, 14)
        }
        Ok(result)
    }
    pub fn material(self) -> bool {
        matches!(self.object, 2 | 3)
    }
    pub fn resolve(self, k: u32) -> u32 {
        if k < RECEIVER {
            return k;
        }
        let [receiver, giver] = REQUESTS
            .get(self.object as usize)
            .copied()
            .unwrap_or([NONE; 2]);
        let drive = match (k, self.act) {
            (RECEIVER, _) | (REQUESTED, 7) => receiver,
            (GIVER, _) | (REQUESTED, 8) => giver,
            (REQUESTED, 9) => 5,
            (REQUESTED, 10) => 10,
            _ => NONE,
        };
        if drive == NONE { NONE } else { 18 + drive }
    }
}

impl Event {
    pub(super) fn listeners(&mut self, t: List) -> Check {
        require(t.n <= 7, Fault::Capacity)?;
        for i in 0..t.n {
            let (id, kind, tone) = (t.at(i, 0), t.at(i, 1), t.at(i, 2));
            require(self.s.here(id) && self.author.id != id, Fault::Missing)?;
            require(self.heard & (1 << id) == 0, Fault::Duplicate)?;
            require(kind < 3 && (tone < 6 || tone == NONE), Fault::Range)?;
            self.heard |= 1 << id;
            if kind == 2 {
                self.seen |= 1 << id
            }
            if kind == 0 {
                self.direct |= 1 << id;
                self.tones[id as usize] = if tone == NONE { self.label.tone } else { tone };
            }
        }
        self.targets = self.direct & self.label.targets;
        Ok(())
    }
    pub(super) fn interested(&self, a: Actor) -> bool {
        let t = self.label.topic;
        interests(self.s, a, t.kind, t.arg, self.s.live)
    }
    pub(super) fn exposed(&self, i: u32) -> u32 {
        let (s, l) = (self.s, self.label);
        if l.act != 3 || i == NONE {
            return 0;
        }
        let m = s.known(self.author.id, i);
        let claim = if m == NONE {
            NONE
        } else {
            s.book.copies.at(m, 6)
        };
        let named = if l.lie {
            if l.blamed < 8 { 1 << l.blamed } else { 0 }
        } else if claim != NONE {
            claim
        } else {
            s.book.facts.at(i, 5)
        };
        named | self.owner(i)
    }
    fn owner(&self, i: u32) -> u32 {
        if self.label.topic.kind == 4 {
            1 << self.s.book.facts.at(i, 2)
        } else {
            0
        }
    }
    pub(super) fn reference(&self) -> u32 {
        let t = self.label.topic;
        if (3..=5).contains(&t.kind) {
            self.s.book.index(t.arg)
        } else {
            NONE
        }
    }
    pub(super) fn context(&self, reader: u32, subject: u32) -> [bool; 3] {
        let i = self.reference();
        if i == NONE {
            return [false; 3];
        }
        let m = self.s.known(reader, i);
        if self.label.act == 3 {
            return [
                !self.s.details(m),
                self.exposed(i) & (1 << subject) != 0,
                false,
            ];
        }
        if !self.s.details(m) {
            return [false; 3];
        }
        let offenders = self.s.offenders(m, i);
        let bad = (offenders | self.owner(i)) & (1 << subject) != 0;
        [
            false,
            bad,
            self.label.act == 6 && offenders & (1 << subject) != 0,
        ]
    }
}
