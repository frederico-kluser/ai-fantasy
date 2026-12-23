//! A continuation restores stable character IDs before placing selected
//! actors. Absent actors never draw positions or day states.
use crate::{
    campaign::{owned, reset},
    rules::Rule,
};
use crate::{
    opening::{Opening, Setting},
    people::{People, WORDS},
    rules::{Call, Check, Fault, List, NONE, require},
    scene::{Book, valid_claim, valid_copy, valid_object},
    streams::Streams,
};

#[derive(Clone, Copy)]
struct Saved {
    all: u32,
    seed: u32,
    next: u32,
    start: u32,
    people: People,
    b: Book,
}
fn owned_by(t: List, all: u32) -> bool {
    (0..t.n).all(|i| {
        let who = t.at(i, 0);
        who < 8 && all & (1 << who) != 0 && (i == 0 || t.at(i - 1, 0) <= who)
    })
}
impl Saved {
    fn read(c: &mut Call) -> Check<Self> {
        let (seed, next, start) = (c.next()?, c.range(1, NONE - 1)?, c.range(0, NONE - 1)?);
        let all = c.range(1, 255)?;
        require(all & (all + 1) == 0, Fault::Missing)?;
        let people = People::stage(c, None, all, 0)?;
        let b = Book::read(c)?;
        Ok(Self {
            seed,
            next,
            start,
            all,
            people,
            b,
        })
    }
    fn links(self) -> bool {
        let b = self.b;
        let t = b.commitments;
        for i in 0..t.n {
            let x = |j| t.at(i, j);
            if x(3) >= self.all.count_ones() || x(4) >= self.all.count_ones() || x(3) == x(4) {
                return false;
            }
            if x(0) != x(3) && x(0) != x(4) || x(6) >= 4 {
                return false;
            }
            if b.index(x(1)) == NONE || b.index(x(2)) == NONE {
                return false;
            }
            if x(7) != NONE && b.index(x(7)) == NONE {
                return false;
            }
        }
        let t = b.traits;
        (0..t.n).all(|i| {
            t.at(i, 1) < 10 && (3..=4).all(|j| t.at(i, j) == NONE || t.at(i, j) < self.next)
        })
    }
    fn memories(self) -> bool {
        let b = self.b;
        let m = b.copies;
        let mut count = [0; 8];
        for i in 0..m.n {
            let id = m.at(i, 0);
            if !valid_copy(m, i) || b.index(m.at(i, 1)) == NONE || m.at(i, 5) < 6000 {
                return false;
            }
            if i > 0 && m.at(i - 1, 0) == id && m.at(i - 1, 1) >= m.at(i, 1) {
                return false;
            }
            count[id as usize] += 1;
        }
        count.into_iter().all(|n| n <= 50)
    }
    fn valid(self) -> bool {
        let b = self.b;
        if b.bands.n + b.debts.n + b.walkers.n != 0 {
            return false;
        }
        let refs = [
            b.copies,
            b.evidence,
            b.applied,
            b.commitments,
            b.associations,
            b.traits,
        ];
        refs.into_iter().all(|t| owned_by(t, self.all))
            && (0..b.facts.n).all(|i| b.valid_fact(i) && b.facts.at(i, 0) < self.start)
            && (0..b.evidence.n)
                .all(|i| valid_claim(b.evidence, i) && b.index(b.evidence.at(i, 1)) != NONE)
            && (0..b.associations.n).all(|i| valid_object(b.associations, i))
            && self.memories()
            && self.links()
    }
    fn publish(self, c: &mut Call, live: u32, inside: bool) -> Check {
        c.emit([live, live.count_ones()])?;
        for id in 0..8 {
            if live & (1 << id) == 0 {
                continue;
            }
            let a = self.people.actor(id);
            for j in 0..WORDS {
                c.put(a.get(j) as u32)?
            }
        }
        let b = self.b;
        let present = |t: List, i: u32| live & (1 << t.at(i, 0)) != 0;
        owned(c, b.facts, 17, |_| inside)?;
        owned(c, b.copies, 12, |j| present(b.copies, j))?;
        owned(c, b.evidence, 8, |j| present(b.evidence, j))?;
        c.emit([0, 0, 0])?;
        owned(c, b.applied, 2, |j| present(b.applied, j))?;
        owned(c, b.commitments, 8, |j| present(b.commitments, j))?;
        owned(c, b.associations, 4, |j| present(b.associations, j))?;
        owned(c, b.traits, 5, |j| present(b.traits, j))
    }
}

struct Start {
    seed: u32,
    live: u32,
    setting: Setting,
    day: [u32; 8],
    cell: [u32; 8],
}
impl Start {
    fn read(c: &mut Call) -> Check<Self> {
        let (seed, live) = (c.next()?, c.range(1, 255)?);
        let setting = Setting::read(c)?;
        require(setting.open, Fault::Invalid)?;
        setting.validate(8)?;
        require(
            setting.player == NONE || live & (1 << setting.player) != 0,
            Fault::Missing,
        )?;
        let mut day = [0; 8];
        let mut cell = [NONE; 8];
        for id in 0..8 {
            day[id] = c.range(0, 6)?;
            let (x, y) = (c.next()?, c.next()?);
            if live & (1 << id) != 0 {
                let pos = setting.cell(x, y)?;
                require(pos == NONE || !cell.contains(&pos), Fault::Duplicate)?;
                cell[id] = pos
            }
        }
        Ok(Self {
            seed,
            live,
            setting,
            day,
            cell,
        })
    }
    fn open(self, c: &mut Call, s: Saved, framed: bool) -> Check {
        let mut streams = Streams::seeded(s.seed, self.seed, 0);
        let count = c.reserve(1)?;
        let mut first = Opening {
            live: self.live,
            people: s.people,
            setting: self.setting,
            streams: &mut streams,
            day: self.day,
            cell: self.cell,
        };
        first.open(c)?;
        c.fill(count, streams.seq);
        let start = c.reserve(framed as u32)?;
        self.setting.context(c)?;
        c.emit([
            0,
            s.next,
            s.start,
            self.setting.player,
            self.setting.manual,
            0,
            NONE,
            0,
            0,
            0,
            0,
            1,
        ])?;
        let pos = c.reserve(33)?;
        streams.publish(c, pos);
        c.emit([0, 0])?;
        s.publish(c, self.live, true)?;
        self.away(c, &s, framed, start)
    }
    fn away(self, c: &mut Call, s: &Saved, framed: bool, start: u32) -> Check {
        let absent = s.all & !self.live;
        if !framed {
            return s.publish(c, absent, false);
        }
        let hidden = c.reserve(1)?;
        c.fill(start, hidden - start - 1);
        if absent != 0 {
            s.publish(c, absent, false)?
        }
        let end = c.reserve(0)?;
        c.fill(hidden, end - hidden - 1);
        Ok(())
    }
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(matches!(code, Rule::Resume | Rule::Recast), Fault::Unknown)?;
    let start = Start::read(c)?;
    let s = Saved::read(c)?;
    let r = c.team();
    if r.lane < s.all.count_ones() {
        reset(s.people.actor(r.lane))
    }
    r.sync();
    if r.lane != 0 {
        return Ok(());
    }
    require(start.live & !s.all == 0, Fault::Missing)?;
    require(s.valid(), Fault::Conflict)?;
    start.open(c, s, code == Rule::Recast)
}
