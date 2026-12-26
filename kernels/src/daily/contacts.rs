//! VIL-02. The read model is disposable. Deduplicate contacts without
//! losing the reasons or the assignment behind a remote reminder.
use super::{Call, Check, Fault, Key, List, NONE, require};

#[derive(Clone, Copy, Default)]
struct Peer {
    id: u32,
    flags: u32,
    work: u32,
}
impl Peer {
    fn option(self, busy: bool) -> u32 {
        if busy {
            return self.flags | (1 << 16);
        }
        if self.flags & 1 == 0 && self.work == 0 {
            return self.flags | (2 << 16);
        }
        let weight =
            1 + (self.flags & 3) + u32::from(self.flags >= 4) + 4 * u32::from(self.work != 0);
        self.flags | (weight << 24)
    }
}
struct View {
    size: u32,
    at: u32,
    observer: u32,
    busy: bool,
    next: u32,
    peers: [Peer; 104],
    len: usize,
}
impl View {
    fn peer(&mut self, id: u32) -> Check<&mut Peer> {
        require(id < self.size && id != self.observer, Fault::Invalid)?;
        let mut k = 0;
        while k < self.len && self.peers[k].id < id {
            k += 1
        }
        if k == self.len || self.peers[k].id != id {
            require(self.len < self.peers.len(), Fault::Capacity)?;
            for j in (k..self.len).rev() {
                self.peers[j + 1] = self.peers[j]
            }
            self.peers[k] = Peer {
                id,
                ..Peer::default()
            };
            self.len += 1
        }
        Ok(&mut self.peers[k])
    }
    fn presence(&mut self, t: List) -> Check {
        let mut local = NONE;
        for i in 0..t.n {
            let id = t.at(i, 0);
            require(id < self.size && t.at(i, 1) != NONE, Fault::Missing)?;
            require((0..i).all(|j| t.at(j, 0) != id), Fault::Conflict)?;
            if id == self.observer {
                local = t.at(i, 1)
            }
        }
        for i in 0..t.n {
            let id = t.at(i, 0);
            if t.at(i, 1) == local && id != self.observer {
                self.peer(id)?.flags |= 1
            }
        }
        Ok(())
    }
    fn links(&mut self, kin: List, news: List) -> Check {
        for i in 0..kin.n {
            let link = |k| (kin.at(k, 0), kin.at(k, 1));
            let (a, b) = link(i);
            require(
                a.max(b) < self.size && a != b && kin.at(i, 3) == 1,
                Fault::Denied,
            )?;
            require((0..i).all(|j| link(i) != link(j)), Fault::Denied)?;
            if a == self.observer && kin.at(i, 2) <= self.at {
                self.peer(b)?.flags |= 2
            }
        }
        for i in 0..news.n {
            let id = news.at(i, 1);
            let heard = news.at(i, 0) == self.observer && news.at(i, 2) <= self.at;
            if heard && id < self.size && id != self.observer {
                self.peer(id)?.flags += 4
            }
        }
        Ok(())
    }
    fn tasks(&mut self, t: List) -> Check {
        for i in 0..t.n {
            let f = |k| t.at(i, k);
            require(f(0).max(f(1)) < self.size && f(0) != f(1), Fault::Conflict)?;
            require(f(4) > 0 && f(4) == f(5) && f(6) <= 1, Fault::Conflict)?;
            require((0..i).all(|j| t.at(j, 3) != f(3)), Fault::Conflict)?;
            if f(0) != self.observer || f(2) > self.at || f(6) == 1 {
                continue;
            }
            if f(7) > self.at {
                self.next = self.next.min(f(7))
            } else {
                self.peer(f(1))?.work |= 1 << i
            }
        }
        Ok(())
    }
    fn options(&self) -> &[Peer] {
        &self.peers[..self.len]
    }
    fn decide(&self, c: &mut Call, key: Key, cause: u32) -> Check {
        let weight = |p: &Peer| p.option(self.busy) >> 24;
        let sum = 1 + self.options().iter().map(weight).sum::<u32>();
        let addr = [0x40000001, (cause << 8) | 74, self.observer, self.at];
        let draw = key.draw(addr, sum, 64).ok_or(Fault::Rejected)?;
        let (mut id, mut kind, mut start) = (NONE, 0, 1);
        for p in self.options() {
            let end = start + weight(p);
            if (start..end).contains(&draw.value) {
                id = p.id;
                kind = 1 + u32::from(p.work != 0)
            }
            start = end;
        }
        c.emit([
            self.next,
            id,
            kind,
            draw.word,
            draw.attempt,
            self.len as u32 + 1,
            NONE,
            1 << 24,
        ])?;
        for p in self.options() {
            c.emit([p.id, p.option(self.busy)])?
        }
        Ok(())
    }
    fn work(&self, c: &mut Call, t: List) -> Check {
        c.put(self.options().iter().map(|p| p.work.count_ones()).sum())?;
        for p in self.options() {
            for i in 0..t.n {
                if p.work & (1 << i) != 0 {
                    c.emit([p.id, t.at(i, 3)])?
                }
            }
        }
        Ok(())
    }
}
pub(super) fn choose(c: &mut Call) -> Check {
    let size = c.next()?;
    let at = c.next()?;
    let observer = c.next()?;
    require(observer < size, Fault::Missing)?;
    let key = Key(c.next()?, c.next()?);
    let cause = c.range(0, 0xffffff)?;
    let busy = c.range(0, 1)? == 1;
    let mut v = View {
        size,
        at,
        observer,
        busy,
        next: NONE,
        peers: [Peer::default(); 104],
        len: 0,
    };
    v.presence(c.table(2)?)?;
    v.links(c.table(4)?, c.table(3)?)?;
    let tasks = c.table(8)?;
    v.tasks(tasks)?;
    v.decide(c, key, cause)?;
    v.work(c, tasks)
}
