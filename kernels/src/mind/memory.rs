//! Decay from the receipt peak, recomputing the teller at the instant
//! of transmission. Intervening reads cannot alter a later impression.
use super::*;
#[derive(Default, Clone, Copy)]
pub(super) struct Copy {
    pub at: u32,
    pub who: u32,
    pub flags: u32,
    importance: u32,
    pub version: u32,
    teller: u32,
    peak: u32,
}
impl Copy {
    pub fn parent(self) -> u32 {
        (self.flags & 63).wrapping_sub(1)
    }
    pub fn perspective(self) -> u32 {
        (self.flags >> 6) & 3
    }
    fn labels(self) -> u32 {
        (self.flags >> 10) & 63
    }
    fn visible(self) -> u32 {
        self.labels()
            & match self.perspective() {
                0 => 63,
                2 => 6,
                _ => 2,
            }
    }
    pub fn detailed(self, at: u32) -> bool {
        self.visible() != 0 && self.fidelity(at) >= 3000
    }
    pub fn by(self, at: u32) -> u32 {
        if self.fidelity(at) >= 5000 {
            self.teller
        } else {
            NONE
        }
    }
    pub fn fidelity(self, at: u32) -> u32 {
        if at < self.at {
            return 0;
        }
        let half = u64::from(1 + 3649 * self.importance / 10000) * 86400;
        let elapsed = u64::from(at - self.at);
        (u64::from(self.peak) * half / (half + elapsed)) as u32
    }
    fn from(l: List, i: u32, older: &[Self]) -> Check<Self> {
        let mut r = Self {
            at: l.at(i, 0),
            who: l.at(i, 1),
            flags: l.at(i, 2),
            importance: l.at(i, 3),
            version: l.at(i, 4),
            teller: NONE,
            peak: 0,
        };
        require(
            r.who != NONE && r.flags >> 27 == 0 && r.importance <= 10000 && r.version != NONE,
            Fault::Range,
        )?;
        let named = r.flags & 512 != 0;
        let id = r.parent();
        if id == NONE {
            require(!named, Fault::Invalid)?;
            r.peak = [10000, 3000, 5000, 0][r.perspective() as usize]
        } else {
            require(id < i, Fault::Cycle)?;
            let source = older[id as usize];
            require(source.at <= r.at, Fault::Time)?;
            require(r.labels() & !source.labels() == 0, Fault::Denied)?;
            r.peak = source.fidelity(r.at) * 8000 / 10000;
            if named {
                r.teller = source.who
            }
        }
        Ok(r)
    }
    #[cfg(feature = "mind")]
    fn write(self, c: &mut Call, details: List, position: [u32; 3]) -> Check {
        let [i, at, alias] = position;
        let perspective = if self.parent() == NONE {
            self.perspective()
        } else {
            3
        };
        let fidelity = self.fidelity(at);
        let version = if fidelity >= 3000 { self.version } else { NONE };
        let mask = if fidelity >= 3000 { self.visible() } else { 0 };
        c.emit([
            alias,
            self.at,
            perspective,
            self.importance,
            fidelity,
            self.by(at),
            version,
            mask.count_ones(),
        ])?;
        for j in 0..details.n {
            let field = details.at(j, 1);
            if details.at(j, 0) == i && mask & (1 << field) != 0 {
                c.emit([field, details.at(j, 2)])?
            }
        }
        Ok(())
    }
}
pub(super) struct Memory {
    pub rows: [Copy; MAX],
    pub n: u32,
}
impl Memory {
    pub fn read(l: List) -> Check<Self> {
        require(l.n as usize <= MAX, Fault::Capacity)?;
        let mut rows = [Copy::default(); MAX];
        for i in 0..l.n {
            rows[i as usize] = Copy::from(l, i, &rows)?
        }
        Ok(Self { rows, n: l.n })
    }
    pub fn row(&self, i: u32) -> Copy {
        self.rows[i as usize]
    }
    pub fn next(&self, set: u64) -> Check<u32> {
        indices(set)
            .min_by_key(|&i| (self.row(i).at, i))
            .ok_or(Fault::Missing)
    }
    #[cfg(feature = "mind")]
    fn visible(&self, who: u32, at: u32) -> u64 {
        let mut mask = 0;
        for i in 0..self.n {
            let r = self.row(i);
            if r.who == who && r.fidelity(at) > 0 {
                mask |= 1 << i
            }
        }
        mask
    }
    #[cfg(feature = "mind")]
    fn validate(&self, l: List) -> Check {
        let mut labels = [0; MAX];
        for i in 0..l.n {
            let (id, field) = (l.at(i, 0), l.at(i, 1));
            require(id < self.n && field < 6, Fault::Missing)?;
            require(labels[id as usize] & (1 << field) == 0, Fault::Duplicate)?;
            labels[id as usize] |= 1 << field
        }
        for i in 0..self.n {
            let r = self.row(i);
            require(
                r.labels() == labels[i as usize] && r.flags >> 16 == 0,
                Fault::Invalid,
            )?
        }
        Ok(())
    }
    #[cfg(feature = "mind")]
    fn original(&self, c: &mut Call, l: List, request: [u32; 3]) -> Check {
        let [who, at, alias] = request;
        let mut n = 0;
        for i in 0..self.n {
            let r = self.row(i);
            if r.who != who || r.at > at {
                continue;
            }
            n += 1;
            if n != alias || r.peak == 0 {
                continue;
            }
            let set = self.visible(who, r.at);
            let prev = indices(set)
                .filter(|&j| (self.row(j).at, j) < (r.at, i))
                .count();
            c.put(1)?;
            return r.write(c, l, [i, r.at, prev as u32 + 1]);
        }
        c.put(0)
    }
}
#[cfg(feature = "mind")]
pub(super) fn run(c: &mut Call) -> Check {
    let (who, at, mode, index) = (c.next()?, c.next()?, c.range(0, 2)?, c.next()?);
    let log = Memory::read(c.table(5)?)?;
    let l = c.table(3)?;
    log.validate(l)?;
    if mode == 1 {
        return log.original(c, l, [who, at, index]);
    }
    if mode == 2 {
        if index >= log.n || log.row(index).fidelity(at) == 0 {
            return c.put(0);
        }
        c.put(1)?;
        return log.row(index).write(c, l, [index, at, NONE]);
    }
    let mut set = log.visible(who, at);
    c.put(set.count_ones())?;
    let mut alias = 1;
    while set != 0 {
        let i = log.next(set)?;
        log.row(i).write(c, l, [i, at, alias])?;
        set &= !(1 << i);
        alias += 1
    }
    Ok(())
}
