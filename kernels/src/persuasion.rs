//! A request is evaluated from the target's view. An answer already
//! drawn for an outstanding obligation is kept and does not advance RNG.
use crate::{
    people::*,
    rules::{Call, Check, Fault, NONE, require},
    scene::{Scene, Theatre},
    streams::{Chance, Key},
    verbs::REQUESTS,
};

use crate::utterance::sincerity;

#[derive(Clone, Copy)]
struct Request {
    act: u32,
    object: u32,
    tone: u32,
    sender: Actor,
    reader: Actor,
}
impl Request {
    fn counts(self, drive: u32) -> i32 {
        if drive >= 15 || self.reader.get(WEIGHT + drive) < 7000 {
            return 0;
        }
        let directed = match drive {
            5..=7 => drive - 5,
            14 => 3,
            _ => return 1,
        };
        (self.reader.directed(self.sender.id, directed) >= 3000) as i32
    }
    fn motivation(self) -> i32 {
        let drives = REQUESTS
            .get(self.object as usize)
            .copied()
            .unwrap_or([NONE; 2]);
        let material = matches!(self.object, 2 | 3) as i32;
        let sum = match self.act {
            7 => self.counts(drives[1]) - material * self.counts(2),
            8 => self.counts(drives[0]),
            9 => self.counts(5) - self.counts(14),
            _ => self.counts(1) - self.counts(9),
        };
        1500 * sum
    }
    fn tone_effect(self) -> i32 {
        match self.tone {
            0 => 500,
            3 if self.reader.axis(self.sender.id, 4) >= 5000 => 1000,
            3 => -1000,
            4 => -700,
            5 if self.act != 10 => -1500,
            _ => 0,
        }
    }
    fn score(self, humiliated: bool) -> u32 {
        let (r, id) = (self.reader, self.sender.id);
        let axes = |k| r.axis(id, k);
        let base = [5000, 6000, 5000, 4000][(self.act - 7) as usize];
        let threat = if self.act == 10 {
            (axes(5) - r.effective(0) / 2) / 3
        } else {
            0
        };
        let chance = base
            + (axes(0) - axes(6)) / 5
            + axes(1) / 10
            + (sincerity(r, id) - 5000) / 5
            + (self.sender.get(APT + 1) - 5000) / 10
            + self.tone_effect()
            + self.motivation()
            + threat
            - 700 * humiliated as i32;
        chance.clamp(500, 9500) as u32
    }
    fn public(self, s: Scene, i: u32) -> bool {
        if s.turns.privacy >= 4000 || self.act == 8 {
            return false;
        }
        if self.act != 10 && self.reader.effective(6) < 5000 {
            return false;
        }
        let author = s.book.facts.at(i, 2);
        s.ids()
            .any(|id| id != author && id != self.reader.id && s.direct(id, i))
    }
}

pub(crate) fn widths(p: u32) -> [u32; 5] {
    let high = p / 5;
    let accept = p * 4 / 5;
    let reject = (10000 - p) * 7 / 10;
    [high, accept - high, p - accept, reject, 10000 - p - reject]
}

fn prepare(s: Scene, j: u32) {
    let d = s.book.debts;
    let (reader, sender) = (d.at(j, 0), d.at(j, 1));
    let act = d.at(j, 3);
    let i = s.book.index(d.at(j, 2));
    if !s.here(reader) || !s.here(sender) || !(7..=10).contains(&act) || i == NONE {
        return;
    }
    let f = s.book.facts;
    if f.at(i, 1) == NONE {
        return;
    }
    let input = Request {
        act,
        object: f.at(i, 14),
        tone: f.at(i, 7),
        sender: s.actor(sender),
        reader: s.actor(reader),
    };
    let public = input.public(s, i);
    s.put(512 + j * 2, input.score(public));
    s.put(513 + j * 2, public as u32)
}
pub(crate) fn prepare_debts(s: Scene) {
    let r = s.people.r;
    let mut j = r.lane;
    while j < s.book.debts.n {
        prepare(s, j);
        j += r.width
    }
    r.sync()
}

#[derive(Clone, Copy)]
pub(crate) struct Bands {
    pub s: Scene,
    pub n: u32,
}
impl Bands {
    pub fn at(self, j: u32) -> [u32; 3] {
        core::array::from_fn(|i| self.s.get(9600 + 3 * j + i as u32))
    }
    fn pending(self, ref_id: u32, id: u32) -> bool {
        let d = self.s.book.debts;
        (0..d.n).any(|j| d.at(j, 2) == ref_id && d.at(j, 0) == id)
    }
    fn push(&mut self, fact: u32, who: u32, band: u32) -> Check {
        require(who < 8 && band < 5, Fault::Invalid)?;
        let start = 9600 + self.n * 3;
        self.s.put(start, fact);
        self.s.put(start + 1, who);
        self.s.put(start + 2, band);
        self.n += 1;
        Ok(())
    }
    fn keep(s: Scene) -> Check<Self> {
        let mut selected = Self { s, n: 0 };
        let t = s.book.bands;
        for j in 0..t.n {
            let (fact, id) = (t.at(j, 0), t.at(j, 1));
            if selected.pending(fact, id) {
                selected.push(fact, id, t.at(j, 2))?
            }
        }
        Ok(selected)
    }
    pub fn known(self, fact: u32, id: u32) -> u32 {
        for i in 0..self.n {
            let [f, k, b] = self.at(i);
            if f == fact && k == id {
                return b;
            }
        }
        NONE
    }
    fn order(self, id: u32) -> u32 {
        let (s, d) = (self.s, self.s.book.debts);
        let mut n = 0;
        for j in 0..d.n {
            let fact = d.at(j, 2);
            if d.at(j, 0) != id || s.get(512 + j * 2) == 0 || self.known(fact, id) != NONE {
                continue;
            }
            let mut at = n;
            while at > 0 && d.at(s.get(10400 + at - 1), 2) > fact {
                s.put(10400 + at, s.get(10400 + at - 1));
                at -= 1
            }
            s.put(10400 + at, j);
            n += 1;
        }
        n
    }
    #[inline(never)]
    pub fn draw(b: &mut Theatre, c: &mut Call, id: u32, manual: bool) -> Check<Self> {
        let s = b.state;
        let mut kept = Self::keep(s)?;
        if manual {
            return Ok(kept);
        }
        for k in 0..kept.order(id) {
            let i = s.get(10400 + k);
            let w = widths(s.get(512 + i * 2));
            let key = Key {
                stream: 6,
                purpose: 8,
                target: id,
            };
            let pick = b.draw(c, key, Chance::Weights(&w))?;
            kept.push(s.book.debts.at(i, 2), id, pick)?
        }
        Ok(kept)
    }
}

pub(crate) fn fixed(band: u32) -> [u32; 3] {
    [
        [11, 1, 8000],
        [11, 3, NONE],
        [11, 2, NONE],
        [12, 2, NONE],
        [12, 32, NONE],
    ][band as usize]
}
