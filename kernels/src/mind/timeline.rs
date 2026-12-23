//! Retractions must target a retained account on the same topic, in the
//! same resident's history. The speaker, cited witness and author differ.
use super::{
    memory::Memory,
    review::{Review, Vote},
    *,
};
#[derive(Default, Clone, Copy)]
struct Assertion {
    topic: u32,
    action: u32,
    origin: u32,
    trust: i32,
    target: u32,
}
struct Timeline {
    rows: [Assertion; 36],
    recorded: u64,
    live: u64,
    events: u64,
}
impl Timeline {
    fn prepare(l: List, m: &Memory) -> Check<Self> {
        require(l.n <= 36, Fault::Capacity)?;
        let mut state = Self {
            rows: [Assertion::default(); 36],
            recorded: 0,
            live: 0,
            events: 0,
        };
        for i in 0..l.n {
            let r = m.row(i);
            let action = (r.flags >> 16) & 7;
            if action == 0 {
                require(l.at(i, 5) == 0, Fault::Invalid)?;
                continue;
            }
            let target = ((r.flags >> 21) & 63).wrapping_sub(1);
            let topic = l.at(i, 5);
            let trust = l.at(i, 6) as i32;
            let cue = (r.flags >> 19) & 3;
            require(
                action <= 4 && topic != 0 && trust.unsigned_abs() <= 10000,
                Fault::Invalid,
            )?;
            require(
                (action >= 3) == (target != NONE) && (action == 1) == (cue == 0),
                Fault::Invalid,
            )?;
            let origin = state.attribute(m, i, cue)?;
            state.rows[i as usize] = Assertion {
                topic,
                action,
                origin,
                trust,
                target,
            };
            state.events |= 1 << i
        }
        Ok(state)
    }
    fn attribute(&self, m: &Memory, i: u32, cue: u32) -> Check<u32> {
        let r = m.row(i);
        if cue == 0 {
            require(
                r.parent() == NONE && r.perspective() == 0 && r.flags & 256 == 0,
                Fault::Invalid,
            )?;
            return Ok(r.who);
        }
        if r.fidelity(r.at) < 5000 {
            return Ok(NONE);
        }
        if cue == 2 {
            return Ok(r.by(r.at));
        }
        let id = r.parent();
        if cue != 3 || id == NONE {
            return Ok(NONE);
        }
        let prior = self.rows[id as usize];
        let src = m.row(id);
        if prior.action > 1 && src.detailed(r.at) && src.fidelity(r.at) >= 5000 {
            Ok(prior.origin)
        } else {
            Ok(NONE)
        }
    }
    fn same(&self, m: &Memory, i: u32, j: u32) -> bool {
        m.row(i).who == m.row(j).who && self.rows[i as usize].topic == self.rows[j as usize].topic
    }
    fn withdraw(&mut self, m: &Memory, k: u32) {
        let origin = self.rows[k as usize].origin;
        for i in indices(self.live) {
            let v = self.rows[i as usize];
            let same = v.action != 1 && self.same(m, i, k) && m.row(i).version == m.row(k).version;
            if same && (v.origin == origin || v.origin == NONE) {
                self.live &= !(1 << i)
            }
        }
    }
    fn linked(&mut self, m: &Memory, i: u32) -> Check<bool> {
        let row = self.rows[i as usize];
        let k = row.target;
        if k == NONE {
            return Ok(true);
        }
        require(
            k < m.n && self.recorded & (1 << k) != 0 && self.same(m, i, k),
            Fault::Invalid,
        )?;
        let prev = self.rows[k as usize];
        require(prev.action != 1, Fault::Invalid)?;
        let at = m.row(i).at;
        let valid = self.live & (1 << k) != 0 && m.row(i).detailed(at) && m.row(k).detailed(at);
        let named = prev.origin == NONE || m.row(k).fidelity(at) >= 5000;
        if !valid || !named || prev.origin != row.origin {
            return Ok(false);
        }
        self.withdraw(m, k);
        Ok(row.action == 4)
    }
    fn supersede(&mut self, m: &Memory, i: u32) {
        let claim = self.rows[i as usize];
        if claim.action == 1 || claim.origin == NONE {
            return;
        }
        let prev = indices(self.recorded)
            .filter(|&k| {
                let old = self.rows[k as usize];
                old.action != 1 && old.origin == claim.origin && self.same(m, i, k)
            })
            .max_by_key(|&k| (m.row(k).at, k));
        let Some(k) = prev else { return };
        let old = m.row(k);
        let now = m.row(i);
        if self.live & (1 << k) != 0
            && old.version != now.version
            && old.detailed(now.at)
            && old.fidelity(now.at) >= 5000
        {
            self.withdraw(m, k)
        }
    }
    fn vote(&self, m: &Memory, i: u32, at: u32) -> Check<Vote> {
        let r = m.row(i);
        let a = self.rows[i as usize];
        let speaker = r.by(at);
        let own = a.action == 1;
        let strength = r.fidelity(at);
        let origin = if own || strength >= 5000 {
            a.origin
        } else {
            NONE
        };
        let mut vote = Vote {
            origin,
            speaker,
            at: r.at,
            own,
            version: r.version,
            strength,
        };
        vote.weigh(strength, if speaker == NONE { 0 } else { a.trust })?;
        Ok(vote)
    }
    fn incorporate(&mut self, m: &Memory, i: u32) -> Check {
        if self.linked(m, i)? {
            self.supersede(m, i);
            self.recorded |= 1 << i;
            self.live |= 1 << i
        }
        Ok(())
    }
    #[cfg(feature = "mind")]
    fn query(&mut self, c: &mut Call, m: &Memory, [who, at, topic]: [u32; 3]) -> Check {
        let (mut cuts, mut n) = ([0; 36], 0);
        let mut left = self.events;
        let mut current = 0;

        while left != 0 {
            let i = m.next(left)?;
            left &= !(1 << i);
            let row = m.row(i);
            let before = self.live;
            self.incorporate(m, i)?;
            if row.at > at || row.who != who || self.rows[i as usize].topic != topic {
                continue;
            }
            if self.live != before && row.detailed(row.at) && (n == 0 || cuts[n - 1] != row.at) {
                cuts[n] = row.at;
                n += 1
            }
            current = self.live
        }
        c.put(n as u32)?;
        for &t in &cuts[..n] {
            c.put(t)?
        }
        let mut review = Review::new();
        self.result(&mut review, m, [who, at, topic], current)?;
        review.write(c)
    }
    fn result(
        &self,
        review: &mut Review,
        m: &Memory,
        [who, at, topic]: [u32; 3],
        mut current: u64,
    ) -> Check {
        while current != 0 {
            let i = m.next(current)?;
            current &= !(1 << i);
            let r = m.row(i);
            if r.who == who && self.rows[i as usize].topic == topic && r.detailed(at) {
                review.consider(self.vote(m, i, at)?)?
            }
        }
        Ok(())
    }
}
#[cfg(feature = "mind")]
pub(super) fn run(c: &mut Call) -> Check {
    let req = [c.next()?, c.next()?, c.range(1, NONE)?];
    let l = c.table(7)?;
    let m = Memory::read(l)?;
    Timeline::prepare(l, &m)?.query(c, &m, req)
}

#[cfg(feature = "journey")]
pub(crate) struct Journal {
    m: Memory,
    line: Timeline,
    who: u32,
    topic: u32,
}
#[cfg(feature = "journey")]
impl Journal {
    pub(crate) fn read(rows: List, who: u32, topic: u32) -> Check<Self> {
        let m = Memory::read(rows)?;
        let line = Timeline::prepare(rows, &m)?;
        Ok(Self {
            m,
            line,
            who,
            topic,
        })
    }
    /// Simultaneous claims must all be present before the resident
    /// revises a belief. Return only instants actually available to them.
    pub(crate) fn advance(&mut self, until: u32) -> Check<Option<u32>> {
        let mut at = None;
        let line = &mut self.line;
        while line.events != 0 {
            let i = self.m.next(line.events)?;
            let r = self.m.row(i);
            if r.at > until || at.is_some_and(|when| when != r.at) {
                break;
            }
            line.events &= !(1 << i);
            let before = line.live;
            line.incorporate(&self.m, i)?;
            if r.who == self.who && line.rows[i as usize].topic == self.topic && before != line.live
            {
                at = Some(r.at)
            }
        }
        Ok(at)
    }
    #[inline(never)]
    pub(crate) fn review(&self, c: Option<&mut Call>, at: u32, want: u32) -> Check<(u32, u32)> {
        let mut r = Review::new();
        self.line
            .result(&mut r, &self.m, [self.who, at, self.topic], self.line.live)?;
        if let Some(out) = c {
            r.write(out)?
        }
        r.prediction(want)
    }
}
