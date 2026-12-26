//! A checked, row-local view of up to eight cast members. A link belongs
//! to the observer. Every perspective has separate storage and knowledge.
use crate::device::Row;
use crate::rules::{Call, Check, Fault, require};
#[cfg(any(feature = "pulse", feature = "social"))]
use crate::terrain::Grid;

pub(crate) const WORDS: u32 = 287;
pub(crate) const TRAITS: u32 = 1;
#[cfg(any(feature = "pulse", feature = "social"))]
pub(crate) const TEND: u32 = 11;
pub(crate) const APT: u32 = 21;
pub(crate) const SHIFT: u32 = 24;
pub(crate) const BASE: u32 = 34;
pub(crate) const MOOD: u32 = 44;
pub(crate) const BODY: u32 = 54;
pub(crate) const WEIGHT: u32 = 61;
pub(crate) const NEED: u32 = 76;
pub(crate) const TAGS: u32 = 91;
#[cfg(any(feature = "pulse", feature = "social"))]
pub(crate) const THREAT: u32 = 102;
const LINK: u32 = 103;
pub(crate) const AXIS: u32 = 1;
pub(crate) const DIR: u32 = 9;
pub(crate) const VIEW: u32 = 13;

#[derive(Clone, Copy)]
pub(crate) struct People {
    pub r: Row,
    pub n: u32,
    at: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct Actor {
    r: Row,
    first: u32,
    pub id: u32,
}
pub(crate) fn scale(x: i32) -> i32 {
    x.clamp(0, 10000)
}
pub(crate) fn bipolar(x: i32) -> i32 {
    x.clamp(-10000, 10000)
}
#[cfg(any(feature = "pulse", feature = "social"))]
pub(crate) fn bp(x: i32, rate: i32) -> i32 {
    x * rate / 10000
}
#[cfg(any(feature = "pulse", feature = "direction", feature = "march"))]
pub(crate) fn mix(x: i32, target: i32, rate: i32) -> i32 {
    x + bp(target - x, rate)
}
pub(crate) fn signed(c: &mut Call) -> Check<i32> {
    let value = c.next()? as i32;
    require(value == bipolar(value), Fault::Range)?;
    Ok(value)
}

impl People {
    #[cfg(feature = "social")]
    pub fn stage(c: &mut Call, grid: Option<Grid>, live: u32, active: u32) -> Check<Self> {
        let cast = c.table(WORDS)?;
        require(live > 0 && cast.n == live.count_ones(), Fault::Invalid)?;
        let r = c.team();
        let at = r.mode.workspace() as u32 + 1024;
        let people = Self { r, n: 8, at };
        for id in 0..8 {
            if live & (1 << id) == 0 {
                continue;
            }
            let src = (live & ((1 << id) - 1)).count_ones();
            let mut k = r.lane;
            while k < WORDS {
                r.put(at + WORDS * id + k, cast.at(src, k));
                k += r.width
            }
        }
        r.sync();
        people.inspect(grid, live, active & live)?;
        Ok(people)
    }
    #[cfg(feature = "social")]
    fn inspect(self, g: Option<Grid>, live: u32, active: u32) -> Check {
        let r = self.r;
        let at = r.mode.workspace() as u32;
        let id = r.lane;
        if id < 8 && live & (1 << id) != 0 {
            let a = self.actor(id);
            let cell = a.cell();
            let placed = active & (1 << id) == 0
                || g.is_some_and(|g| {
                    let duplicate =
                        (0..id).any(|j| active & (1 << j) != 0 && self.actor(j).cell() == cell);
                    cell < g.n && g.kind(cell) < 4 && !duplicate
                });
            let ok = placed && a.valid();
            r.put(at + id, (!ok) as u32)
        }
        r.sync();
        let bad = (0..8).any(|k| live & (1 << k) != 0 && r.get(at + k) != 0);
        r.sync();
        require(!bad, Fault::Invalid)
    }

    #[cfg(feature = "cast")]
    pub fn scratch(c: &Call, n: u32) -> Self {
        let r = c.team();
        // Cast uses words 0..3528 for drafts, pairs, events and history.
        Self {
            r,
            n,
            at: r.mode.workspace() as u32 + 4000,
        }
    }
    #[cfg(feature = "cast")]
    pub fn create(c: &mut Call, n: u32) -> Check<Self> {
        let base = c.reserve(1 + n * WORDS)?;
        c.fill(base, n);
        let r = c.team();
        Ok(Self {
            r,
            n,
            at: r.mode.status() as u32 + 3 + base,
        })
    }

    pub fn actor(self, id: u32) -> Actor {
        assert!(id < self.n);
        Actor {
            r: self.r,
            first: self.at + id * WORDS,
            id,
        }
    }
    #[cfg(feature = "pulse")]
    pub fn read(c: &mut Call, g: Grid) -> Check<Self> {
        let input = c.table(WORDS)?;
        require((1..=8).contains(&input.n), Fault::Range)?;
        let r = c.team();
        let base = c.reserve(1 + input.n * WORDS)?;
        if r.lane == 0 {
            c.fill(base, input.n);
        }
        let mut i = r.lane;
        while i < input.n * WORDS {
            c.fill(base + 1 + i, input.at(i / WORDS, i % WORDS));
            i += r.width;
        }
        r.sync();
        let all = Self {
            r,
            n: input.n,
            at: r.mode.status() as u32 + 3 + base,
        };
        all.validate(g)?;
        Ok(all)
    }
    #[cfg(feature = "pulse")]
    fn validate(self, g: Grid) -> Check {
        let r = self.r;
        let errors = r.mode.workspace() as u32;
        if r.lane < self.n {
            let a = self.actor(r.lane);
            let cell = a.cell();
            let duplicate = (0..a.id).any(|j| self.actor(j).cell() == cell);
            let ok = cell < g.n && g.kind(cell) < 4 && !duplicate && a.valid();
            r.put(errors + a.id, (!ok) as u32);
        }
        r.sync();
        let bad = (0..self.n).any(|id| r.get(errors + id) != 0);
        r.sync();
        require(!bad, Fault::Invalid)
    }
}
impl Actor {
    #[cfg(any(feature = "pulse", feature = "social"))]
    pub fn cell(self) -> u32 {
        self.r.get(self.first)
    }
    pub fn get(self, k: u32) -> i32 {
        assert!(k < WORDS);
        self.r.get(self.first + k) as i32
    }
    pub fn set(self, k: u32, value: i32) {
        assert!(k < WORDS);
        self.r.put(self.first + k, value as u32)
    }
    pub fn bump(self, k: u32, delta: i32) {
        self.set(k, scale(self.get(k) + delta))
    }
    pub fn link(self, target: u32) -> u32 {
        assert!(target < 8);
        LINK + target * 23
    }
    pub fn axis(self, target: u32, i: u32) -> i32 {
        self.get(self.link(target) + AXIS + i)
    }
    #[cfg(any(feature = "pulse", feature = "social"))]
    pub fn effective(self, i: u32) -> i32 {
        bipolar(self.get(TRAITS + i) + bp(self.get(TEND + i), 3000))
    }
    pub fn greatest(self) -> i32 {
        (0..7).map(|i| self.get(BODY + i).abs()).max().unwrap_or(0)
    }
    #[cfg(any(feature = "pulse", feature = "march"))]
    pub fn aroused(self) -> bool {
        self.get(MOOD + 2).max(self.get(MOOD + 3)) >= 7000
    }
    #[cfg(any(feature = "pulse", feature = "social", feature = "play"))]
    pub fn directed(self, id: u32, i: u32) -> i32 {
        self.get(self.link(id) + DIR + i).max(0)
    }
    #[cfg(any(feature = "pulse", feature = "social"))]
    pub fn preview(self, id: u32) -> [i32; 4] {
        let trust = self.effective(1);
        let axis = |i| self.axis(id, i);
        [
            axis(5),
            scale(axis(6) / 2 + (-trust).max(0) / 4),
            (axis(1) + axis(4)) / 4,
            scale(5000 + (axis(0) - axis(6)) / 2 + trust / 4),
        ]
    }
    #[inline(never)]
    #[cfg(any(feature = "pulse", feature = "social"))]
    fn valid(self) -> bool {
        for k in TRAITS..LINK {
            let v = self.get(k);
            let ok = match k {
                TRAITS..APT | SHIFT..BASE | 59 | 92..THREAT => v == bipolar(v),
                TAGS => (0..1024).contains(&v),
                _ => v == scale(v),
            };
            if !ok {
                return false;
            }
        }
        (0..8).all(|id| self.valid_link(self.link(id)))
    }
    #[cfg(any(feature = "pulse", feature = "social"))]
    fn valid_link(self, b: u32) -> bool {
        for j in 0..23 {
            let x = self.get(b + j);
            let ok = match j {
                0 => (-1..0x1000000).contains(&x),
                DIR..=VIEW => (-1..=10000).contains(&x),
                17 => (-1..10).contains(&x),
                19..=22 => x == 0 || (4..244).contains(&x),
                _ => x == scale(x),
            };
            if !ok {
                return false;
            }
        }
        true
    }
}

pub(crate) fn baselines(traits: &[i32; 10], shifts: &[i32; 10]) -> [i32; 10] {
    let mut value = [0; 10];
    value[0] = 1000 + traits[8] / 4 + traits[3] / 10;
    value[1] = 500 - traits[8] / 10;
    value[2] = 500 - traits[0] / 10;
    value[3] = 500 + traits[2] / 10;
    core::array::from_fn(|i| (value[i] + shifts[i]).clamp(0, 3000))
}

// Each directed drive occupies an eight-bit row of counterpart IDs.
// A goal is achieved exactly on a downward crossing of the threshold.
#[cfg(feature = "play")]
impl Actor {
    // Called on a full actor within a locally bounds-checked cast.
    pub(crate) fn snapshot(r: Row, first: u32, id: u32) -> Self {
        Self { r, first, id }
    }
}
#[cfg(any(feature = "march", feature = "play"))]
impl Actor {
    #[inline(never)]
    pub fn outstanding(self, present: u32) -> u32 {
        let mut mask = 0;
        for i in 0..4 {
            let k = if i == 3 { 14 } else { 5 + i };
            if self.get(WEIGHT + k) < 7000 {
                continue;
            }
            for id in 0..8 {
                if id != self.id && (present & (1 << id)) != 0 && self.directed(id, i) >= 1000 {
                    mask |= 1 << (8 * i + id)
                }
            }
        }
        mask
    }
}
