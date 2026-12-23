//! Shared immutable scene input. IDs are stable across departures.
//! Each record has one owner. The first 8 scratch words are used for
//! cooperative validation. Actor slots are indexed by absolute ID.
use crate::{
    people::*,
    rules::{Call, Check, Fault, List, NONE, require},
    streams::{Chance, Key, Options, Streams},
    weather::{Now, Setting},
};

pub(crate) struct Theatre {
    pub state: Scene,
    pub streams: Streams,
    pub options: Options,
}

#[derive(Clone, Copy)]
pub(crate) struct Scene {
    pub now: Now,
    pub turns: Turns,
    pub people: People,
    pub live: u32,
    pub book: Book,
}
#[derive(Clone, Copy)]
pub(crate) struct Turns {
    pub privacy: u32,
    pub tick: u32,
    pub slice: u32,
    pub start: u32,
    pub player: u32,
    pub manual: bool,
    pub quiet: u32,
    pub asked: u32,
    pub leaving: u32,
    pub goals: u32,
    pub waiting: u32,
    pub ended: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct Book {
    pub facts: List,
    pub copies: List,
    pub evidence: List,
    pub debts: List,
    pub bands: List,
    pub walkers: List,
    pub applied: List,
    pub commitments: List,
    pub associations: List,
    pub traits: List,
}

impl Book {
    #[inline(never)]
    pub fn read(c: &mut Call) -> Check<Self> {
        let b = Self {
            facts: c.table(17)?,
            copies: c.table(12)?,
            evidence: c.table(8)?,
            debts: c.table(8)?,
            bands: c.table(3)?,
            walkers: c.table(4)?,
            applied: c.table(2)?,
            commitments: c.table(8)?,
            associations: c.table(4)?,
            traits: c.table(5)?,
        };
        require(
            b.facts.n <= 512 && b.copies.n <= 2048 && b.evidence.n <= 1024,
            Fault::Capacity,
        )?;
        require(
            b.debts.n <= 128 && b.bands.n <= 128 && b.walkers.n <= 8,
            Fault::Capacity,
        )?;
        require(b.applied.n <= 800 && b.commitments.n <= 96, Fault::Capacity)?;
        require(b.associations.n <= 128 && b.traits.n <= 80, Fault::Capacity)?;
        Ok(b)
    }
    pub fn index(self, id: u32) -> u32 {
        let mut low = 0;
        let mut high = self.facts.n;
        while low < high {
            let mid = (high + low) / 2;
            let key = self.facts.at(mid, 0);
            if key == id {
                return mid;
            }
            if key < id { low = mid + 1 } else { high = mid }
        }
        NONE
    }
    pub fn valid_fact(self, i: u32) -> bool {
        let field = |j| self.facts.at(i, j);
        if field(0) == NONE || (i > 0 && self.facts.at(i - 1, 0) >= field(0)) || field(2) >= 8 {
            return false;
        }
        if field(4) > 1 || field(5) >= 256 {
            return false;
        }
        if field(1) == NONE {
            return field(6) < 21 && field(7) < 8;
        }
        let ids = field(8);
        (field(3) < 5 || field(3) == NONE)
            && field(6) < 20
            && field(7) < 6
            && (ids == NONE || ids < 256)
            && field(9) < 9
            && field(11) <= 10000
            && field(12) < 3
            && field(13) < 2
            && optional(field(14), 9)
            && optional(field(16), 8)
    }
}
impl Turns {
    fn read(c: &mut Call) -> Check<Self> {
        let turn = Self {
            privacy: c.range(0, 10000)?,
            tick: c.next()?,
            slice: c.next()?,
            start: c.next()?,
            player: c.next()?,
            manual: c.range(0, 1)? != 0,
            quiet: c.next()?,
            asked: c.next()?,
            leaving: c.range(0, 255)?,
            goals: c.range(0, 255)?,
            waiting: c.range(0, 2)?,
            ended: c.range(0, 2)?,
        };
        require(turn.player == NONE || turn.player < 8, Fault::Range)?;
        require(turn.asked == NONE || turn.asked < 8, Fault::Range)?;
        require(
            [turn.slice, turn.start, turn.tick, turn.quiet]
                .into_iter()
                .all(|x| x != NONE),
            Fault::Time,
        )?;
        Ok(turn)
    }
}
impl Theatre {
    #[inline(never)]
    pub fn read(c: &mut Call) -> Check<Self> {
        let stage = Setting::read(c)?;
        let turns = Turns::read(c)?;
        let streams = Streams::read(c)?;
        let options = Options::read(c)?;
        let state = Scene::load(c, stage, turns, 255)?;
        Ok(Self {
            state,
            streams,
            options,
        })
    }
    #[inline(never)]
    pub fn draw(&mut self, c: &mut Call, key: Key, chance: Chance<'_>) -> Check<u32> {
        let fields = match chance {
            Chance::Test(p) => (1, p, self.options.likely),
            _ => (2, NONE, self.options.likely),
        };
        let result = self.streams.roll(key, chance, &self.options)?;
        result.emit(c, self.state.turns.tick, key, fields)?;
        Ok(result.result)
    }
}
impl Scene {
    /// A phase without draws still validates selector framing. Avoid
    /// seeding eight generators only to discard their entire state.
    #[inline(never)]
    pub fn frozen(c: &mut Call, active: u32) -> Check<Self> {
        let stage = Setting::read(c)?;
        let turns = Turns::read(c)?;
        let words = if c.range(0, 1)? == 0 { 3 } else { 33 };
        for _ in 0..words {
            c.next()?;
        }
        Options::read(c)?;
        Self::load(c, stage, turns, active)
    }
    #[inline(never)]
    fn load(c: &mut Call, stage: Setting, turns: Turns, active: u32) -> Check<Self> {
        let now = stage.at(turns.tick);
        let live = c.range(1, 255)?;
        let people = People::stage(c, Some(stage.g), live, active)?;
        let book = Book::read(c)?;
        let state = Self {
            now,
            turns,
            live,
            people,
            book,
        };
        state.index_copies()?;
        Ok(state)
    }
    #[inline(never)]
    pub fn get(&self, k: u32) -> u32 {
        let r = self.people.r;
        r.get(r.mode.workspace() as u32 + k)
    }
    #[inline(never)]
    pub fn put(&self, k: u32, value: u32) {
        let r = self.people.r;
        r.put(r.mode.workspace() as u32 + k, value)
    }
    pub fn here(self, id: u32) -> bool {
        id < 8 && self.live & (1 << id) != 0
    }
    pub fn ids(self) -> impl DoubleEndedIterator<Item = u32> {
        (0..8).filter(move |&id| self.here(id))
    }
    pub fn actor(self, id: u32) -> Actor {
        self.people.actor(id)
    }
    pub fn known(self, id: u32, i: u32) -> u32 {
        self.get(3328 + 8 * i + id).wrapping_sub(1)
    }
    pub fn direct(self, id: u32, i: u32) -> bool {
        let m = self.known(id, i);
        m != NONE && self.book.copies.at(m, 2) == 0
    }
    pub fn directed(self, id: u32, i: u32) -> bool {
        let targets = self.book.facts.at(i, 8);
        if targets == NONE {
            self.direct(id, i)
        } else {
            targets & (1 << id) != 0
        }
    }

    #[inline(never)]
    fn index_copies(self) -> Check {
        let (r, b) = (self.people.r, self.book);
        let mut invalid = !self.valid_extras();
        let mut i = r.lane;
        while i < b.facts.n {
            invalid |= !b.valid_fact(i);
            i += r.width
        }
        let mut j = r.lane;
        while j < b.copies.n {
            let owner = b.copies.at(j, 0);
            let pos = b.index(b.copies.at(j, 1));
            invalid |= !self.here(owner) || pos == NONE || !valid_copy(b.copies, j);
            self.put(7424 + j, pos);
            j += r.width
        }
        r.sync();
        if r.lane < 8 {
            invalid |= !self.collect(r.lane)
        }
        self.put(r.lane, invalid as u32);
        r.sync();
        let bad = (0..r.width).any(|j| self.get(j) != 0);
        r.sync();
        require(!bad, Fault::Conflict)
    }
    fn collect(self, id: u32) -> bool {
        let copies = self.book.copies;
        for j in 0..copies.n {
            if copies.at(j, 0) != id {
                continue;
            }
            let i = self.get(7424 + j);
            if i == NONE || self.known(id, i) != NONE || copies.at(j, 2) >= 4 {
                return false;
            }
            self.put(3328 + 8 * i + id, j + 1)
        }
        true
    }
}

pub(crate) fn interruption(s: Scene, id: u32) -> bool {
    let (t, d) = (s.book.facts, s.book.debts);
    let last = (0..t.n).rev().find(|&i| t.at(i, 1) != NONE);
    let Some(i) = last else { return false };
    if t.at(i, 2) == id {
        return false;
    }
    let mut pending = false;
    for j in 0..d.n {
        if d.at(j, 2) == t.at(i, 0) {
            if d.at(j, 0) == id {
                return false;
            }
            pending = true
        }
    }
    pending
}

// Bounds are checked before any semantic decision. No malformed target
// may become an address or index in a catalog.
fn optional(x: u32, n: u32) -> bool {
    x == NONE || x < n
}
pub(crate) fn valid_copy(table: List, i: u32) -> bool {
    let f = |k| table.at(i, k);
    let values = [3, 4, 5, 11].into_iter().all(|k| f(k) <= 10000);
    values
        && f(2) < 4
        && optional(f(6), 256)
        && optional(f(7), 8)
        && f(8) < 2
        && f(9) < 3
        && f(10) < 256
}
pub(crate) fn valid_claim(t: List, i: u32) -> bool {
    let f = |k| t.at(i, k);
    f(0) < 8 && optional(f(2), 8) && f(4) < 8 && f(6) < 256 && f(7) <= 10000
}
fn valid_debt(d: List, i: u32) -> bool {
    let f = |k| d.at(i, k);
    let v = f(7) as i32;
    f(0) < 8
        && f(1) < 8
        && f(3) < 20
        && f(4) < 9
        && (v == i32::MIN || (-10000..=10000).contains(&v))
}
pub(crate) fn valid_object(t: List, i: u32) -> bool {
    let f = |k| t.at(i, k);
    let limit = match f(1) {
        0 => 10,
        1 => NONE,
        2 => 8,
        _ => 0,
    };
    f(0) < 8 && f(2) < limit && (f(3) as i32).unsigned_abs() <= 10000
}

impl Scene {
    fn validate_walk(self, i: u32) -> bool {
        let t = self.book.walkers;
        let f = |k| t.at(i, k);
        let good = match f(1) {
            0 => f(2) < self.now.stage.g.n,
            1 => f(2) < 8,
            2 => f(2) == NONE,
            _ => false,
        };
        self.here(f(0)) && good
    }
    fn valid_rows(self, t: List, ok: impl Fn(List, u32) -> bool) -> bool {
        let r = self.people.r;
        let mut i = r.lane;
        while i < t.n {
            if !ok(t, i) {
                return false;
            }
            i += r.width;
        }
        true
    }
    #[inline(never)]
    fn valid_extras(self) -> bool {
        let b = self.book;
        self.valid_rows(b.evidence, valid_claim)
            && self.valid_rows(b.debts, valid_debt)
            && self.valid_rows(b.bands, |t, i| t.at(i, 1) < 8 && t.at(i, 2) < 5)
            && self.valid_rows(b.walkers, |_, i| self.validate_walk(i))
            && self.valid_rows(b.commitments, |t, i| {
                [0, 3, 4].into_iter().all(|k| t.at(i, k) < 8) && t.at(i, 6) < 4
            })
            && self.valid_rows(b.applied, |t, i| t.at(i, 0) < 8)
            && self.valid_rows(b.associations, valid_object)
            && self.valid_rows(b.traits, |t, i| t.at(i, 0) < 8 && t.at(i, 1) < 10)
    }
}

impl Scene {
    pub fn publish(self, c: &mut Call) -> Check {
        c.put(self.live.count_ones())?;
        for i in self.ids() {
            let a = self.actor(i);
            for k in 0..WORDS {
                c.put(a.get(k) as u32)?
            }
        }
        Ok(())
    }
}

// A tick consumes no facts, memories, evidence or latent intentions.
// Preserve them at the caller. A live tick always resumes the eight
// streams at the decision boundary instead of seeding a fresh scene.
#[cfg(feature = "march")]
impl Theatre {
    #[inline(never)]
    pub fn moment(c: &mut Call) -> Check<Self> {
        let stage = Setting::read(c)?;
        let turns = Turns::read(c)?;
        require(c.next()? == 1, Fault::Invalid)?;
        let streams = Streams::resume(c)?;
        let options = Options::read(c)?;
        let live = c.range(1, 255)?;
        let people = People::stage(c, Some(stage.g), live, 255)?;
        let book = Book::clock(c)?;
        let state = Scene {
            now: stage.at(turns.tick),
            turns,
            people,
            live,
            book,
        };
        let bad = !state.valid_rows(book.debts, valid_debt)
            || !state.valid_rows(book.bands, |t, i| t.at(i, 1) < 8 && t.at(i, 2) < 5)
            || !state.valid_rows(book.walkers, |_, i| state.validate_walk(i));
        let r = people.r;
        state.put(r.lane, bad as u32);
        r.sync();
        let ok = (0..r.width).all(|i| state.get(i) == 0);
        r.sync();
        require(ok, Fault::Conflict)?;
        Ok(Self {
            state,
            streams,
            options,
        })
    }
}
#[cfg(feature = "march")]
impl Book {
    fn clock(c: &mut Call) -> Check<Self> {
        let debts = c.table(8)?;
        let bands = c.table(3)?;
        let walkers = c.table(4)?;
        require(
            debts.n <= 128 && bands.n <= 128 && walkers.n <= 8,
            Fault::Capacity,
        )?;
        let z = c.empty();
        Ok(Self {
            facts: z,
            copies: z,
            evidence: z,
            debts,
            bands,
            walkers,
            applied: z,
            commitments: z,
            associations: z,
            traits: z,
        })
    }
}
