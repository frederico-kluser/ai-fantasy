//! A lost prerequisite blocks use. Expiry and changed understanding
//! revoke the proof attached to the affected method.
use super::*;
#[derive(Clone, Copy)]
pub(super) struct Part {
    pub source: u32,
    pub understood: u32,
    pub expires: u32,
    pub via: u32,
}
impl Part {
    const EMPTY: Self = Self {
        source: 0,
        understood: 0,
        expires: 0,
        via: 0,
    };
}
#[derive(Clone, Copy)]
pub(super) struct Note {
    pub p: usize,
    pub index: usize,
    pub parts: [Part; 8],
    pub learned: u32,
    pub cause: u32,
    pub last: u32,
    pub dex: u32,
}
impl Note {
    pub const fn new() -> Self {
        Self {
            p: 0,
            index: 0,
            parts: [Part::EMPTY; 8],
            learned: NONE,
            cause: NONE,
            last: NONE,
            dex: 2000,
        }
    }
    pub fn present(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().filter(|v| v.source != 0)
    }
    pub fn count(&self) -> u32 {
        self.present().count() as u32
    }
    fn forget(&mut self) {
        self.learned = NONE;
        self.cause = NONE
    }
    fn expire(&mut self, at: u32) {
        let mut lost = false;
        for part in &mut self.parts {
            if part.source != 0 && part.expires <= at {
                *part = Part::EMPTY;
                lost = true
            }
        }
        if lost {
            self.forget()
        }
        if self.count() == 0 {
            self.dex = 2000
        }
    }
    pub fn add(&mut self, index: u32, part: Part) {
        let k = index as usize - 1;
        if self.parts[k].understood != part.understood {
            self.forget()
        }
        self.parts[k] = part;
    }
}
impl Workshop {
    fn find(&self, p: usize, index: usize) -> Option<usize> {
        self.notes[..self.count]
            .iter()
            .position(|r| r.p == p && r.index == index)
    }
    #[inline(never)]
    pub(super) fn recall(&self, p: usize, m: Method, at: u32) -> Note {
        let mut note = if let Some(i) = self.find(p, m.index) {
            self.notes[i]
        } else {
            Note {
                p,
                index: m.index,
                ..Note::new()
            }
        };
        note.expire(at);
        note
    }
    #[inline(never)]
    pub(super) fn save(&mut self, n: &Note) -> Check {
        let index = if let Some(i) = self.find(n.p, n.index) {
            i
        } else {
            require(self.count < NOTES, Fault::Capacity)?;
            self.count += 1;
            self.count - 1
        };
        self.notes[index] = *n;
        Ok(())
    }
    #[inline(never)]
    pub(super) fn qualified(&self, p: usize, m: Method, at: u32) -> bool {
        let mut missing = self.catalog.deps[m.index];
        for n in &self.notes[..self.count] {
            if n.p == p && n.learned != NONE && n.present().all(|part| part.expires > at) {
                missing &= !(1 << n.index)
            }
        }
        missing == 0
    }
    #[inline(never)]
    pub(super) fn status(&self, n: &Note, m: Method, at: u32) -> u32 {
        let live = n.count();
        if live == 0 {
            return 3;
        }
        if live < m.n() {
            return 0;
        }
        if self.active & (1 << n.p) == 0 || !self.qualified(n.p, m, at) {
            return 4;
        }
        if n.learned == NONE { 1 } else { 2 }
    }
    pub(super) fn details(&self, c: &mut Call) -> Check {
        let p = self.person(self.focus.0)?;
        let m = self.catalog.find(self.focus.1)?;
        require(self.find(p, m.index).is_some(), Fault::Missing)?;
        let n = self.recall(p, m, self.cut);
        c.emit([2, n.count()])?;
        for (i, a) in n.parts.iter().enumerate() {
            if a.source > 0 {
                c.emit([i as u32 + 1, a.understood, a.source, a.expires, a.via])?
            }
        }
        Ok(())
    }
    pub(super) fn summary(&self, c: &mut Call) -> Check {
        c.put(self.count as u32)?;
        let mut pending = (1_u32 << self.count) - 1;
        while pending != 0 {
            let mut key = (usize::MAX, NONE);
            let mut next = 0;
            for i in 0..self.count {
                if pending & (1 << i) == 0 {
                    continue;
                }
                let n = &self.notes[i];
                let x = (n.p, self.catalog.get(n.index)?.id());
                if x < key {
                    key = x;
                    next = i
                }
            }
            pending &= !(1 << next);
            let m = self.catalog.get(self.notes[next].index)?;
            let n = self.recall(key.0, m, self.cut);
            let status = self.status(&n, m, self.cut);
            let tool = if status == 2 { m.value(2) } else { NONE };
            c.emit([
                self.id(n.p),
                m.id(),
                status,
                u32::from(status == 2 && n.dex >= 3000),
                n.learned,
                n.cause,
                n.last,
                n.dex,
                tool,
            ])?
        }
        Ok(())
    }
}
