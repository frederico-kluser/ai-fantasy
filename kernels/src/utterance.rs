//! Stable act and topic representation. A sorted list of valid targets
//! has a unique eight-bit representation. GROUP is distinct from no target.
use crate::{
    rules::{Call, Check, Fault, List, NONE, require},
    scene::Scene,
    verbs::ACTS,
};

#[derive(Clone, Copy)]
pub(crate) struct Topic {
    pub kind: u32,
    pub arg: u32,
}
#[derive(Clone, Copy)]
pub(crate) struct Label {
    pub act: u32,
    pub tone: u32,
    pub targets: u32,
    pub topic: Topic,
    pub intensity: u32,
    pub volume: u32,
    pub lie: bool,
    pub object: u32,
    pub cell: u32,
    pub blamed: u32,
}
impl Label {
    #[inline(never)]
    pub fn read(c: &mut Call) -> Check<Self> {
        let label = Self {
            act: c.range(0, 19)?,
            tone: c.range(0, 5)?,
            targets: c.next()?,
            topic: Topic {
                kind: c.range(0, 8)?,
                arg: c.next()?,
            },
            intensity: c.next()?,
            volume: c.range(0, 2)?,
            lie: c.range(0, 1)? == 1,
            object: c.next()?,
            cell: c.next()?,
            blamed: c.next()?,
        };
        require(label.object == NONE || label.object < 9, Fault::Range)?;
        require(label.targets == NONE || label.targets <= 255, Fault::Range)?;
        Ok(label)
    }
    pub fn speech(self) -> bool {
        ACTS[self.act as usize][0] != 0
    }
    pub fn duration(self) -> u32 {
        ACTS[self.act as usize][1 + usize::from(self.topic.kind == 4)]
    }
    pub fn binds(self) -> bool {
        ACTS[self.act as usize][3] != 0 && self.targets != NONE
    }
    pub fn specified(self, id: u32) -> bool {
        self.targets != NONE && id < 8 && self.targets & (1 << id) != 0
    }
    fn replies(self, t: List, j: u32) -> bool {
        if !self.specified(t.at(j, 1)) {
            return false;
        }
        let same = t.at(j, 4) == self.topic.kind && t.at(j, 5) == self.topic.arg;
        match t.at(j, 3) {
            2 => matches!(self.act, 3 | 12) && same,
            6 => matches!(self.act, 6 | 9) || self.act == 12 && same,
            7..=10 => matches!(self.act, 11 | 12) && same,
            _ => false,
        }
    }
    #[inline(never)]
    pub fn answered(self, s: Scene, author: u32) -> u32 {
        let t = s.book.debts;
        let mut result = NONE;
        for j in 0..t.n {
            if t.at(j, 0) == author
                && self.replies(t, j)
                && (result == NONE || t.at(j, 2) < t.at(result, 2))
            {
                result = j
            }
        }
        result
    }
}
impl Scene {
    pub fn details(self, m: u32) -> bool {
        let t = self.book.copies;
        if m == NONE || t.at(m, 8) != 0 {
            return false;
        }
        let perspective = t.at(m, 2);
        perspective == 0 || perspective == 3 && t.at(m, 9) != 1
    }
    pub fn offenders(self, m: u32, i: u32) -> u32 {
        if !self.details(m) {
            return 0;
        }
        let own = self.book.copies.at(m, 6);
        if own == NONE {
            self.book.facts.at(i, 5)
        } else {
            own
        }
    }
}

use crate::people::{Actor, VIEW};
pub(crate) fn sincerity(a: Actor, id: u32) -> i32 {
    let at = a.link(id) + VIEW;
    if a.get(at) < 0 {
        a.preview(id)[3]
    } else {
        a.get(at + 3)
    }
}
pub(crate) fn answer(l: Label) -> u32 {
    match l.act {
        11 if l.tone == 0 && l.intensity >= 7000 => 0,
        11 => 1,
        12 if l.tone == 5 => 4,
        12 => 3,
        _ => NONE,
    }
}

impl Label {
    pub fn words(self) -> [u32; 11] {
        [
            self.act,
            self.tone,
            self.targets,
            self.topic.kind,
            self.topic.arg,
            self.intensity,
            self.volume,
            self.lie as u32,
            self.object,
            self.cell,
            self.blamed,
        ]
    }
}
