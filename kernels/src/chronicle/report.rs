//! Retelling refreshes the speaker's fidelity. A first-hand memory is
//! protected. Indirect evidence inherits its origin and its version.
use super::{
    Note,
    belief::{Belief, Claim},
};
use crate::{
    rules::{Check, Fault, NONE, require},
    scene::Scene,
};

pub(super) fn slot(id: u32) -> u32 {
    9600 + 128 * id
}
pub(super) const OWN: u32 = 1;
pub(super) const EDIT: u32 = 13;
pub(super) const EVIDENCE: u32 = 25;
pub(super) const DISCOVERED: u32 = 92;
pub(super) const RELAY: u32 = 93;

fn support(s: Scene, id: u32, speaker: u32, fidelity: u32, secret: bool) -> u32 {
    let trust = s.actor(id).axis(speaker, 0) as u32;
    let credibility = 6500 + trust / 4;
    let strength = fidelity * credibility / 10000;
    if secret {
        strength * 9500 / 10000
    } else {
        strength
    }
}
impl Note {
    fn lineage(&self, account: u32, prior: u32, view: u32) -> (u32, u32) {
        let t = self.s.book.evidence;
        for i in 0..t.n {
            if t.at(i, 0) == self.id && t.at(i, 1) == self.label.topic.arg && t.at(i, 6) == account
            {
                return (t.at(i, 2), t.at(i, 3));
            }
        }
        let old = prior == 3 && account == view;
        (if old { NONE } else { self.id }, self.key)
    }
    pub(super) fn message(&self) -> Check<Option<Claim>> {
        if self.label.act != 3 || !(3..=5).contains(&self.label.topic.kind) {
            return Ok(None);
        }
        let s = self.s;
        let i = self.episode;
        require(i != NONE, Fault::Missing)?;
        let j = s.known(self.id, i);
        require(s.details(j), Fault::Denied)?;
        let view = s.offenders(j, i);
        let l = self.label;
        require(l.blamed == NONE || l.blamed < 8, Fault::Range)?;
        let account = if !l.lie {
            view
        } else if l.blamed == NONE {
            0
        } else {
            1 << l.blamed
        };
        let (origin, version) = self.lineage(account, s.book.copies.at(j, 2), view);
        Ok(Some(Claim {
            origin,
            version,
            from: self.id,
            when: self.key,
            account,
            strength: 0,
        }))
    }
    fn belief(&self, id: u32, held: u32) -> Check<Belief> {
        let s = self.s;
        let mut b = Belief::default();
        if held == NONE || s.book.copies.at(held, 9) == 0 {
            return Ok(b);
        }
        let t = s.book.evidence;
        for i in 0..t.n {
            if t.at(i, 0) == id && t.at(i, 1) == self.label.topic.arg {
                b.push(Claim::load(t, i, 2)?)?
            }
        }
        Ok(b)
    }
    fn told(&self, id: u32, held: u32, incoming: Claim, important: u32) -> Check {
        let mut b = self.belief(id, held)?;
        let s = self.s;
        let t = s.book.copies;
        let source = s.known(self.id, self.episode);
        let v = t.at(source, 3);
        let strength = support(s, id, self.id, v, self.label.topic.kind == 4);
        b.merge(Claim {
            strength,
            ..incoming
        });
        let first = slot(id);
        let fidelity = v * 8000 / 10000;
        let weight = self.weight_of_report(id, held, important);
        let correct = b.account == s.book.facts.at(self.episode, 5);
        let known = s.details(held) && t.at(held, 6) == NONE;
        let false_names = if correct { NONE } else { b.account };
        self.store(
            first + EDIT,
            [
                id,
                self.label.topic.arg,
                3,
                fidelity,
                fidelity,
                weight,
                false_names,
                self.id,
                0,
                1 + b.accepted as u32,
                b.account,
                b.strength,
            ],
        );
        s.put(first + DISCOVERED, (correct && b.accepted && !known) as u32);
        s.put(first + EVIDENCE, b.n as u32);
        for (i, v) in b.items().iter().enumerate() {
            self.store(first + EVIDENCE + 1 + 6 * i as u32, v.values())
        }
        s.put(first + RELAY, 1);
        Ok(())
    }

    fn weight_of_report(&self, id: u32, held: u32, important: u32) -> u32 {
        let mut weight = if important >= 6000 {
            important
        } else {
            self.neutral(id)
        };
        if held != NONE {
            weight = weight.max(self.s.book.copies.at(held, 5))
        }
        weight
    }
    #[inline(never)]
    fn accept(&self, id: u32, p: u32, claim: Claim, w: u32) -> Check {
        let s = self.s;
        let base = slot(id);
        let held = s.known(id, self.episode);
        let table = s.book.copies;
        if id == self.id {
            for k in 0..12 {
                s.put(base + EDIT + k, table.at(held, k))
            }
            s.put(base + EDIT + 3, table.at(held, 4))
        } else {
            if p != 0 || self.label.lie && self.believers & (1 << id) == 0 {
                return Ok(());
            }
            if held != NONE && table.at(held, 2) == 0 && table.at(held, 8) == 0 {
                return Ok(());
            }
            self.told(id, held, claim, w)?
        }
        s.put(base, 1);
        Ok(())
    }
    fn neutral(&self, id: u32) -> u32 {
        let field = |j| self.s.book.facts.at(self.episode, j);
        let direct = if field(1) == NONE {
            field(7) == id
        } else {
            (field(9) == 0 && field(10) == id) || (field(8) != NONE && field(8) & (1 << id) != 0)
        };
        3000 * (direct || field(2) == id) as u32
    }
    fn importance(&self, id: u32, p: u32) -> u32 {
        for i in 0..self.weights.n {
            if self.weights.at(i, 0) == id {
                return self.weights.at(i, 1);
            }
        }
        let topic = self.label.topic;
        let addressed = self.label.specified(id) || self.label.targets == NONE && p == 0;
        3000 * (id == self.id || addressed || topic.kind == 0 && topic.arg == id) as u32
    }
    pub(super) fn remember(&self, id: u32, claim: Option<Claim>) -> Check {
        let p = self.view[id as usize];
        if p == NONE {
            return Ok(());
        }
        let fidelity = [10000, 5000, 3000][p as usize];
        let w = self.importance(id, p);
        require(w <= 10000, Fault::Range)?;
        self.store(
            slot(id) + OWN,
            [
                id, self.key, p, fidelity, fidelity, w, NONE, NONE, 0, 0, 0, 0,
            ],
        );
        if let Some(v) = claim {
            self.accept(id, p, v, w)?
        }
        Ok(())
    }
}
