//! A chain retains every title, grant, occupancy and cause of termination.
//! Notices have their own clock and never change the effective instant.
use super::{Call, Check, Fault, List, NONE, foundation::Base, ids, require};

#[derive(Default, Clone, Copy)]
struct Right {
    kind: u32,
    place: u32,
    holder: u32,
    scope: u32,
    causes: u32,
    from: u32,
    until: u32,
    fact: u32,
    ended: u32,
    cause: u32,
}
impl Right {
    fn new(kind: u32, place: u32, holder: u32, from: u32) -> Self {
        Self {
            kind,
            place,
            holder,
            from,
            scope: u32::from(kind == 3),
            causes: if kind == 3 { 30 } else { 1 },
            until: NONE,
            fact: NONE,
            ended: NONE,
            cause: NONE,
        }
    }
    fn active(self, t: u32) -> bool {
        self.from <= t && self.until > t && self.ended > t
    }
    fn end(&mut self, a: Change, cause: u32) -> Check {
        require(self.ended == NONE, Fault::Conflict)?;
        require(
            self.active(a.at) && self.causes & (1 << cause) != 0,
            Fault::Denied,
        )?;
        self.ended = a.at;
        self.fact = a.fact;
        self.cause = cause;
        Ok(())
    }
    fn write(self, c: &mut Call) -> Check {
        c.emit([
            self.kind,
            self.place,
            self.holder,
            self.from,
            self.until,
            self.fact,
            self.ended,
            self.cause,
        ])
    }
}

#[derive(Clone, Copy)]
struct Change {
    fact: u32,
    kind: u32,
    at: u32,
    place: u32,
    actor: u32,
    other: u32,
    scope: u32,
    until: u32,
    set: u32,
}
impl Change {
    fn read(l: List, i: u32) -> Self {
        let v = |k| l.at(i, k);
        Self {
            fact: v(0),
            kind: v(1),
            at: v(2),
            place: v(3),
            actor: v(4),
            other: v(5),
            scope: v(6),
            until: v(7),
            set: v(8),
        }
    }
}
struct Registry {
    base: Base,
    rights: [Right; 32],
    n: usize,
    cost: [u32; 32],
}
impl Registry {
    fn open(base: Base, costs: List) -> Check<Self> {
        let mut s = Self {
            base,
            rights: [Right::default(); 32],
            n: 0,
            cost: [0; 32],
        };
        let mut k = 0;
        for p in 0..s.base.places.n {
            // A missing quote leaves the dwelling at its zero default. All
            // declared quotes must still match distinct homes in place order.
            if s.home(p) && k < costs.n && costs.at(k, 0) == p {
                s.cost[p as usize] = costs.at(k, 1);
                k += 1
            }
            let owner = s.base.owners[p as usize];
            if owner != NONE {
                s.add(Right::new(0, p, owner, 0))?
            }
        }
        require(k == costs.n, Fault::Invalid)?;
        for id in 0..s.base.n {
            let p = s.base.home(id);
            if p != NONE {
                s.add(Right::new(3, p, id, 0))?
            }
        }
        Ok(s)
    }
    fn home(&self, p: u32) -> bool {
        self.base.places.at(p, 0) == 0
    }
    fn list(&self) -> &[Right] {
        &self.rights[..self.n]
    }
    fn add(&mut self, r: Right) -> Check {
        require(self.n < 32, Fault::Capacity)?;
        self.rights[self.n] = r;
        self.n += 1;
        Ok(())
    }
    fn title(&self, a: Change) -> Check<usize> {
        self.list()
            .iter()
            .position(|r| {
                r.kind == 0 && r.place == a.place && r.holder == a.actor && r.active(a.at)
            })
            .ok_or(Fault::Denied)
    }
    fn occupancy(&self, id: u32, t: u32) -> Check<usize> {
        self.list()
            .iter()
            .position(|r| r.kind == 3 && r.holder == id && r.active(t))
            .ok_or(Fault::Missing)
    }
    fn grant(&mut self, a: Change) -> Check {
        let scope = match a.kind {
            0 => matches!(a.scope, 1 | 2),
            _ => a.scope == 3,
        };
        require(
            scope && a.actor != a.other && a.set > 0 && a.set & !23 == 0,
            Fault::Invalid,
        )?;
        require(
            a.until > a.at && (a.until == NONE || a.set & 16 != 0),
            Fault::Invalid,
        )?;
        self.title(a)?;
        self.add(Right {
            scope: a.scope,
            causes: a.set,
            until: a.until,
            ..Right::new(a.kind + 1, a.place, a.other, a.at)
        })
    }
    fn sale(&mut self, a: Change) -> Check {
        require(a.actor != a.other, Fault::Invalid)?;
        let original = self.title(a)?;
        for i in ids(a.set) {
            require((i as usize) < self.n, Fault::Missing)?;
            let r = &mut self.rights[i as usize];
            require(r.place == a.place && r.kind != 0, Fault::Invalid)?;
            require(r.kind != 3, Fault::Denied)?;
            r.end(a, 0)?
        }
        self.rights[original].end(a, 0)?;
        self.add(Right::new(0, a.place, a.other, a.at))
    }
    fn authorized(&self, a: Change, members: u32) -> bool {
        self.list().iter().any(|r| {
            if r.place != a.place || !r.active(a.at) {
                return false;
            }
            match r.kind {
                0 => members & (1 << r.holder) != 0,
                1 => r.holder == a.actor && r.scope == 1,
                _ => false,
            }
        })
    }
    fn relocate(&mut self, a: Change) -> Check {
        require(
            self.home(a.place) && a.set & (1 << a.actor) == 0,
            Fault::Invalid,
        )?;
        require(
            a.set & !self.base.children[a.actor as usize] == 0,
            Fault::Denied,
        )?;
        let members = a.set | (1 << a.actor);
        let principal = self.occupancy(a.actor, a.at)?;
        let origin = self.rights[principal].place;
        require(origin != a.place, Fault::Invalid)?;
        require(self.authorized(a, members), Fault::Denied)?;
        for id in ids(members) {
            let r = self.occupancy(id, a.at)?;
            require(self.rights[r].place == origin, Fault::Denied)?;
            self.rights[r].end(a, 2)?;
            self.add(Right::new(3, a.place, id, a.at))?
        }
        self.check_capacity(a.place)
    }
    fn check_capacity(&self, place: u32) -> Check {
        let capacity = self.base.places.at(place, 1);
        for r in self.list() {
            if r.place != place || r.kind != 3 {
                continue;
            }
            let n = self
                .list()
                .iter()
                .filter(|x| x.kind == 3 && x.place == place && x.active(r.from))
                .count();
            require(n <= capacity as usize, Fault::Capacity)?
        }
        Ok(())
    }
    fn exit(&mut self, a: Change) -> Check {
        let target = if a.kind == 4 { a.actor } else { a.other };
        let i = self.occupancy(target, a.at)?;
        if a.kind == 5 {
            require(self.rights[i].place == a.place, Fault::Missing)?;
            self.title(a)?;
        }
        self.rights[i].end(a, a.kind - 2)
    }
    fn apply(&mut self, l: List, i: u32) -> Check {
        let a = Change::read(l, i);
        require(a.actor < self.base.n, Fault::Missing)?;
        require(a.at != NONE && a.fact != NONE, Fault::Invalid)?;
        require((0..i).all(|k| l.at(k, 0) != a.fact), Fault::Duplicate)?;
        if a.kind == 6 {
            let known = (0..i).any(|k| l.at(k, 0) == a.other && l.at(k, 1) < 6);
            return require(known, Fault::Missing);
        }
        if a.kind == 7 {
            return require((a.other as usize) < self.n, Fault::Missing);
        }
        require(
            a.place < self.base.places.n && a.other < self.base.n,
            Fault::Missing,
        )?;
        match a.kind {
            0 | 1 => self.grant(a),
            2 => self.sale(a),
            3 => self.relocate(a),
            4 | 5 => self.exit(a),
            _ => Err(Fault::Invalid),
        }
    }
    fn write(&self, c: &mut Call, at: u32) -> Check {
        let (mut owner, mut live, mut homes) = ([NONE; 32], [0u32; 32], [NONE; 32]);
        let mut active = 0;
        c.put(self.n as u32)?;
        for (i, &r) in self.list().iter().enumerate() {
            r.write(c)?;
            if !r.active(at) {
                continue;
            }
            active |= 1 << i;
            if r.kind == 0 {
                owner[r.place as usize] = r.holder
            }
            if r.kind == 3 {
                live[r.place as usize] |= 1 << r.holder;
                homes[r.holder as usize] = r.place
            }
        }
        c.emit([active, self.base.places.n])?;
        let mut vacant = 0;
        for p in 0..self.base.places.n {
            let i = p as usize;
            let free = self
                .base
                .places
                .at(p, 1)
                .checked_sub(live[i].count_ones())
                .ok_or(Fault::Capacity)?;
            if self.home(p) && free > 0 {
                vacant |= 1 << p
            }
            c.emit([owner[i], live[i], free, self.cost[i]])?
        }
        c.put(self.base.n)?;
        for &p in &homes[..self.base.n as usize] {
            let exclude = if p == NONE { 0 } else { 1 << p };
            c.emit([p, vacant & !exclude])?
        }
        Ok(())
    }
}
fn notices(c: &mut Call, l: List, t: u32) -> Check {
    let seen = |i: u32| l.at(i, 1) >= 6 && l.at(i, 2) <= t;
    let mut pending = 0;
    for i in 0..l.n {
        if seen(i) {
            pending |= 1u32 << i
        }
    }
    c.put(pending.count_ones())?;
    while pending != 0 {
        let i = ids(pending)
            .min_by_key(|&i| l.at(i, 0))
            .ok_or(Fault::Invalid)?;
        c.emit([l.at(i, 0), l.at(i, 4), l.at(i, 2)])?;
        pending &= !(1 << i)
    }
    Ok(())
}
pub(super) fn run(c: &mut Call) -> Check {
    let mut book = Registry::open(Base::read(c)?, c.table(2)?)?;
    let actions = c.table(9)?;
    require(actions.n <= 32, Fault::Capacity)?;
    for i in 0..actions.n {
        book.apply(actions, i)?
    }
    let at = c.range(0, NONE - 1)?;
    book.write(c, at)?;
    notices(c, actions, at)
}
