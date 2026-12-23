use super::{
    Grid,
    choose::Goal,
    hearing::Voice,
    path::{MASK, Terrain},
    ray::distance,
};
use crate::rules::{Call, Check, Fault, List, NONE, require};

const PEOPLE: usize = 16;
#[derive(Clone, Copy, Default)]
struct Person {
    id: u32,
    cell: u32,
    progress: u32,
    kind: u32,
    goal: u32,
}
impl Person {
    fn read(table: List, i: u32, g: Grid, walking: bool) -> Check<Self> {
        let (id, cell) = (table.at(i, 0), table.at(i, 1));
        require(id != NONE && cell < g.n && g.kind(cell) < 4, Fault::Range)?;
        if !walking {
            return Ok(Self {
                id,
                cell,
                ..Self::default()
            });
        }
        let (progress, kind, goal) = (table.at(i, 2), table.at(i, 3), table.at(i, 4));
        require(progress <= 1 && kind <= 3, Fault::Range)?;
        require(
            match kind {
                1 => goal < g.n,
                2 => goal != NONE,
                _ => goal == NONE,
            },
            Fault::Range,
        )?;
        Ok(Self {
            id,
            cell,
            progress,
            kind,
            goal,
        })
    }
    fn met(self, t: Terrain, other: u32) -> bool {
        match self.kind {
            1 => self.cell == self.goal,
            2 => other == NONE || distance(t.g.width, self.cell, other) <= 1,
            3 => t.exit(self.cell),
            _ => false,
        }
    }
    fn advance(&mut self, t: Terrain, other: u32) {
        if self.kind == 0 {
            return;
        }
        if !self.met(t, other) {
            let goal = match self.kind {
                1 => Goal::Cell(self.goal),
                2 => Goal::Approach(other),
                _ => Goal::Exit,
            };
            let p = t.find(self.cell, goal);
            let next = if p == NONE {
                NONE
            } else {
                t.distance(p) & MASK
            };
            self.move_one(t, next);
        }
        if self.met(t, other) {
            self.progress = 0;
            self.kind = 0;
            self.goal = NONE;
        }
    }
    fn move_one(&mut self, t: Terrain, p: u32) {
        if p == NONE || !t.free(p) {
            self.progress = 0;
            return;
        }
        self.progress += 1;
        if self.progress >= t.ticks(p) {
            self.cell = p;
            self.progress = 0;
        }
    }
    fn report(&self, c: &mut Call) -> Check {
        c.emit([self.id, self.cell, self.progress, self.kind, self.goal])
    }
}
pub(super) struct Roster {
    people: [Person; PEOPLE],
    n: usize,
}
impl Roster {
    #[inline(never)]
    fn read(c: &mut Call, g: Grid, walking: bool) -> Check<Self> {
        let data = c.table(if walking { 5 } else { 2 })?;
        let n = data.n as usize;
        require(n <= PEOPLE, Fault::Capacity)?;
        let mut people = [Person::default(); PEOPLE];
        for i in 0..n {
            let p = Person::read(data, i as u32, g, walking)?;
            for prior in &people[..i] {
                require(p.id != prior.id && p.cell != prior.cell, Fault::Duplicate)?;
            }
            let mut at = i;
            while at > 0 && people[at - 1].id > p.id {
                people[at] = people[at - 1];
                at -= 1;
            }
            people[at] = p;
        }
        Ok(Self { people, n })
    }
    fn items(&self) -> &[Person] {
        &self.people[..self.n]
    }
    fn where_is(&self, id: u32) -> u32 {
        self.items()
            .iter()
            .find(|p| p.id == id)
            .map_or(NONE, |p| p.cell)
    }
    pub fn private(&self, g: Grid, from: u32, target: u32) -> bool {
        target != NONE
            && self.items().iter().all(|p| {
                let near = distance(g.width, from, p.cell) <= 1;
                let direct = near && Voice::WHISPER.earshot(g, from, p.cell) == 0;
                direct == (p.cell == target)
            })
    }
    fn place(&self, t: Terrain) {
        for p in self.items() {
            t.set(p.cell, true)
        }
        t.r.sync();
    }
    #[inline(never)]
    fn tick(&mut self, t: Terrain) {
        for i in 0..self.n {
            let mut p = self.people[i];
            let other = self.where_is(p.goal);
            t.set(p.cell, false);
            t.r.sync();
            p.advance(t, other);
            self.people[i] = p;
            t.r.sync();
            t.set(p.cell, true);
            t.r.sync();
        }
    }
}

pub(super) fn audience(c: &mut Call, g: Grid) -> Check {
    let from = g.pos(c)?;
    require(g.kind(from) < 4, Fault::Range)?;
    let voice = Voice::read(c)?;
    let id = c.next()?;
    let group = Roster::read(c, g, false)?;
    let target = group.where_is(id);
    let t = Terrain::new(c.team(), g);
    group.place(t);
    t.set(from, false);
    t.r.sync();
    let cell = if target == NONE {
        NONE
    } else {
        t.find(from, Goal::Private(target, &group))
    };
    if t.r.lane != 0 {
        return Ok(());
    }
    c.emit([group.private(g, from, target) as u32, cell, group.n as u32])?;
    for p in group.items() {
        c.emit([p.id, voice.earshot(g, from, p.cell)])?
    }
    Ok(())
}
pub(super) fn motion(c: &mut Call, g: Grid) -> Check {
    let mut group = Roster::read(c, g, true)?;
    let t = Terrain::new(c.team(), g);
    group.place(t);
    group.tick(t);
    if t.r.lane != 0 {
        return Ok(());
    }
    c.put(group.n as u32)?;
    for p in group.items() {
        p.report(c)?
    }
    Ok(())
}

// Shared adapter for scene decisions and walking ticks. The physical roster
// has stable absolute IDs, so gaps from departures do not affect priority.
#[cfg(any(feature = "direction", feature = "march"))]
impl Roster {
    fn scene(s: crate::scene::Scene, skip: u32) -> Self {
        let mut list = Self {
            people: [Person::default(); PEOPLE],
            n: 0,
        };
        for id in s.ids() {
            if id == skip {
                continue;
            }
            let mut p = Person {
                id,
                cell: s.actor(id).cell(),
                goal: NONE,
                ..Person::default()
            };
            let t = s.book.walkers;
            for j in 0..t.n {
                if t.at(j, 0) == id {
                    p.kind = t.at(j, 1) + 1;
                    p.goal = t.at(j, 2);
                    p.progress = t.at(j, 3);
                }
            }
            list.people[list.n] = p;
            list.n += 1
        }
        list
    }
}
#[cfg(feature = "direction")]
pub(crate) fn destination(
    s: crate::scene::Scene,
    id: u32,
    l: crate::utterance::Label,
    private: bool,
) -> Check<(u32, bool)> {
    let g = s.now.stage.g;
    let from = s.actor(id).cell();
    if l.act == 15 {
        require(l.cell < g.n, Fault::Range)?;
        let t = Terrain::new(s.people.r, g);
        return Ok((t.find(from, Goal::Cell(l.cell)), false));
    }
    let others = Roster::scene(s, id);
    let aiming = matches!(l.act, 16 | 17);
    let target = others.where_is(l.targets.trailing_zeros());
    if aiming {
        require(l.targets.count_ones() == 1, Fault::Invalid)?;
        require(target != NONE, Fault::Missing)?;
    }
    let t = Terrain::new(s.people.r, g);
    others.place(t);
    if private && l.act == 16 {
        let p = t.find(from, Goal::Private(target, &others));
        if p != NONE {
            return Ok((p, true));
        }
    }
    let goal = match l.act {
        16 => Goal::Approach(target),
        17 => Goal::Withdraw(target),
        _ => Goal::Exit,
    };
    Ok((t.find(from, goal), false))
}

#[cfg(feature = "march")]
pub(crate) fn step(s: crate::scene::Scene) -> Check<u32> {
    let t = s.book.walkers;
    if t.n == 0 {
        return Ok(0);
    }
    let mut seen = 0;
    for i in 0..t.n {
        let bit = 1 << t.at(i, 0);
        require(seen & bit == 0, Fault::Duplicate)?;
        require(t.at(i, 3) <= 1, Fault::Range)?;
        seen |= bit
    }
    let mut group = Roster::scene(s, NONE);
    let terrain = Terrain::new(s.people.r, s.now.stage.g);
    group.place(terrain);
    group.tick(terrain);
    let mut walked = 0;
    for p in group.items() {
        if s.actor(p.id).cell() != p.cell {
            walked |= 1 << p.id
        }
    }
    s.people.r.sync();
    for p in group.items() {
        if s.people.r.lane == p.id {
            s.actor(p.id).set(0, p.cell as i32);
            let at = 9600 + 3 * p.id;
            s.put(at, p.kind);
            s.put(at + 1, p.goal);
            s.put(at + 2, p.progress)
        }
    }
    s.people.r.sync();
    Ok(walked)
}
