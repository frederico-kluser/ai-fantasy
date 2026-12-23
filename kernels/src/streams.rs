//! Independent legacy streams for cast and social scenes only.
//! An intervention changes the reported outcome, never the random stream.
use crate::rules::{Call, Check, Fault, List, NONE, require};

const STREAMS: [&[u8]; 8] = [
    b"generation",
    b"setup",
    b"turn",
    b"choice",
    b"signal",
    b"perception",
    b"resolution",
    b"leave",
];

pub fn fnv(hash: u32, byte: u8) -> u32 {
    (hash ^ byte as u32).wrapping_mul(0x01000193)
}

fn digits(mut hash: u32, mut n: u32) -> u32 {
    let mut den = 1;
    while n / den >= 10 {
        den *= 10;
    }
    while den > 0 {
        hash = fnv(hash, b'0' + (n / den) as u8);
        n %= den;
        den /= 10;
    }
    hash
}

fn seed(value: u32, name: &[u8], attempt: u32) -> u32 {
    let mut hash = fnv(digits(0x811c9dc5, value), b':');
    for &b in name {
        hash = fnv(hash, b)
    }
    if attempt == 0 {
        hash
    } else {
        digits(fnv(hash, b'#'), attempt)
    }
}

#[derive(Clone, Copy)]
struct Sfc([u32; 4]);

impl Sfc {
    fn mix(value: &mut u32) -> u32 {
        *value = value.wrapping_add(0x9e3779b9);
        let z = (*value ^ (*value >> 16)).wrapping_mul(0x21f0aaad);
        let z = (z ^ (z >> 15)).wrapping_mul(0x735a2d97);
        z ^ (z >> 15)
    }
    #[inline(never)]
    fn seeded(mut value: u32) -> Self {
        let mut result = Self(core::array::from_fn(|_| Self::mix(&mut value)));
        for _ in 0..12 {
            result.next();
        }
        result
    }
    fn next(&mut self) -> u32 {
        let [a, b, c, d] = self.0;
        let t = a.wrapping_add(b).wrapping_add(d);
        self.0 = [
            b ^ (b >> 9),
            c.wrapping_mul(9),
            c.rotate_left(21).wrapping_add(t),
            d.wrapping_add(1),
        ];
        t
    }
    #[inline]
    fn uniform(&mut self, bound: u32) -> Check<u32> {
        require((1..=0x8000_0000).contains(&bound), Fault::Range)?;
        // (2^32 - bound) mod bound is 2^32 mod bound. This also
        // handles powers of two without representing 2^32 explicitly.
        let last = u32::MAX - bound.wrapping_neg() % bound;
        for _ in 0..64 {
            let x = self.next();
            if x <= last {
                return Ok(x % bound);
            }
        }
        Err(Fault::Rejected)
    }
}

pub struct Streams {
    pub seq: u32,
    state: [Sfc; 8],
}
impl Streams {
    #[inline(never)]
    pub fn seeded(cast: u32, scene: u32, attempt: u32) -> Self {
        let mut state = [Sfc([0; 4]); 8];
        for (i, s) in state.iter_mut().enumerate() {
            let (n, k) = if i == 0 { (cast, attempt) } else { (scene, 0) };
            *s = Sfc::seeded(seed(n, STREAMS[i], k))
        }
        Self { seq: 0, state }
    }
    #[cfg(any(feature = "pulse", feature = "entropy", feature = "social"))]
    pub fn read(c: &mut Call) -> Check<Self> {
        if c.range(0, 1)? == 0 {
            return Ok(Self::seeded(c.next()?, c.next()?, c.next()?));
        }
        Self::resume(c)
    }
    #[cfg(any(feature = "pulse", feature = "entropy", feature = "social"))]
    pub fn resume(c: &mut Call) -> Check<Self> {
        let mut result = Self {
            seq: c.next()?,
            state: [Sfc([0; 4]); 8],
        };
        for word in &mut result.state {
            for part in &mut word.0 {
                *part = c.next()?;
            }
        }
        Ok(result)
    }
    pub fn publish(&self, c: &mut Call, at: u32) {
        c.fill(at, self.seq);
        let mut offset = at + 1;
        for word in &self.state {
            for part in word.0 {
                c.fill(offset, part);
                offset += 1
            }
        }
    }
    #[inline(never)]
    pub fn roll(&mut self, key: Key, dist: Chance<'_>, opts: &Options) -> Check<Draw> {
        let bound = dist.bound()?;
        let seq = self.seq;
        let state = self
            .state
            .get_mut(key.stream as usize)
            .ok_or(Fault::Range)?;
        let value = state.uniform(bound)?;
        self.seq = seq.checked_add(1).ok_or(Fault::Capacity)?;
        let wanted = opts.forced(seq, key);
        let forced = dist.possible(wanted);
        let result = if forced {
            wanted
        } else {
            dist.pick(value, opts.likely)
        };
        Ok(Draw {
            seq,
            bound,
            value,
            result,
            forced,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Key {
    pub stream: u32,
    pub purpose: u32,
    pub target: u32,
}
pub struct Options {
    pub likely: bool,
    pub entries: List,
    #[cfg(feature = "social")]
    pub front: Option<[u32; 4]>,
    #[cfg(any(feature = "pulse", feature = "march"))]
    index: Option<ForcedIndex>,
}
impl Options {
    #[cfg(any(feature = "cast", feature = "reunion"))]
    pub fn natural(c: &Call) -> Self {
        Self {
            likely: false,
            entries: c.empty(),
            #[cfg(any(feature = "pulse", feature = "march"))]
            index: None,
            #[cfg(feature = "social")]
            front: None,
        }
    }
    #[cfg(any(feature = "pulse", feature = "entropy", feature = "social"))]
    pub fn read(c: &mut Call) -> Check<Self> {
        let likely = c.range(0, 1)? != 0;
        let entries = c.table(4)?;
        for i in 0..entries.n {
            require(entries.at(i, 0) <= 1, Fault::Invalid)?;
        }
        Ok(Self {
            likely,
            entries,
            #[cfg(any(feature = "pulse", feature = "march"))]
            index: None,
            #[cfg(feature = "social")]
            front: None,
        })
    }
    fn forced(&self, seq: u32, key: Key) -> u32 {
        #[cfg(feature = "social")]
        if let Some(entry) = self.front
            && matches_draw(entry, seq, key)
        {
            return entry[3];
        }
        #[cfg(any(feature = "pulse", feature = "march"))]
        if let Some(index) = &self.index {
            return index.select(seq, key);
        }
        let t = self.entries;
        for i in 0..t.n {
            let entry = t.selector(i);
            if matches_draw(entry, seq, key) {
                return entry[3];
            }
        }
        NONE
    }
}
fn matches_draw([kind, id, who, _]: [u32; 4], seq: u32, key: Key) -> bool {
    if kind == 0 {
        id == seq
    } else {
        id == key.purpose && (who == NONE || who == key.target)
    }
}
pub struct Draw {
    pub seq: u32,
    pub bound: u32,
    pub value: u32,
    pub result: u32,
    pub forced: bool,
}
impl Draw {
    pub fn emit(&self, c: &mut Call, tick: u32, key: Key, mode: (u32, u32, bool)) -> Check {
        let fields = [
            self.seq,
            tick,
            key.stream,
            mode.0,
            key.purpose,
            key.target,
            self.bound,
            self.value,
            mode.1,
            self.result,
            self.forced as u32,
            mode.2 as u32,
        ];
        let base = c.reserve(12)?;
        for (i, x) in fields.into_iter().enumerate() {
            c.fill(base + i as u32, x)
        }
        Ok(())
    }
}
pub enum Chance<'a> {
    #[cfg(any(feature = "entropy", feature = "cast", feature = "reunion"))]
    Raw(u32),
    Test(u32),
    Weights(&'a [u32]),
}
impl Chance<'_> {
    fn bound(&self) -> Check<u32> {
        match *self {
            #[cfg(any(feature = "entropy", feature = "cast", feature = "reunion"))]
            Self::Raw(n) => Ok(n),
            Self::Test(p) => {
                require(p <= 10_000, Fault::Range)?;
                Ok(10_000)
            }
            Self::Weights(w) => w
                .iter()
                .try_fold(0u32, |s, &x| s.checked_add(x).ok_or(Fault::Range)),
        }
    }
    fn possible(&self, n: u32) -> bool {
        match *self {
            #[cfg(any(feature = "entropy", feature = "cast", feature = "reunion"))]
            Self::Raw(bound) => n < bound,
            Self::Test(p) => (n == 1 && p > 0) || (n == 0 && p < 10_000),
            Self::Weights(w) => w.get(n as usize).is_some_and(|&x| x > 0),
        }
    }
    fn pick(&self, value: u32, likely: bool) -> u32 {
        match *self {
            #[cfg(any(feature = "entropy", feature = "cast", feature = "reunion"))]
            Self::Raw(bound) => {
                if likely {
                    (bound - 1) / 2
                } else {
                    value
                }
            }
            Self::Test(p) => {
                if likely {
                    (p >= 5000) as u32
                } else {
                    (value < p) as u32
                }
            }
            Self::Weights(w) => pick_weight(w, value, likely),
        }
    }
}
fn pick_weight(weights: &[u32], mut value: u32, likely: bool) -> u32 {
    let (mut best, mut high) = (0, 0);
    for (i, &w) in weights.iter().enumerate() {
        if !likely && value < w {
            return i as u32;
        }
        value = value.saturating_sub(w);
        if w > high {
            best = i as u32;
            high = w
        }
    }
    best
}

#[cfg(any(feature = "pulse", feature = "march"))]
struct ForcedIndex {
    row: crate::device::Row,
    start: u32,
    seq: u32,
}

#[cfg(any(feature = "pulse", feature = "march"))]
impl ForcedIndex {
    // Signals have 24 (purpose,observer) combinations and no more
    // than 4436 attempted draws can fit in the bounded transcript.
    const SEQS: u32 = 4500;
    fn select(&self, seq: u32, k: Key) -> u32 {
        let named = self.row.get(self.start + k.purpose * 8 + k.target);
        let i = seq - self.seq;
        let numbered = if i < Self::SEQS {
            self.row.get(self.start + 24 + i)
        } else {
            0
        };
        let first = named.max(numbered);
        if first == 0 { NONE } else { first & 65535 }
    }
    fn store(&self, rank: u32, entry: [u32; 4]) {
        let [kind, id, target, outcome] = entry;
        // Only 0..3 can be valid for these signals. Retain impossible
        // selections so they still shadow subsequent interventions.
        let value = (rank << 16) | outcome.min(65535);
        if kind == 0 {
            let offset = id.wrapping_sub(self.seq);
            if offset < Self::SEQS {
                self.row.put(self.start + 24 + offset, value)
            }
        } else if id < 3 {
            let base = self.start + id * 8;
            if target == NONE {
                for i in 0..8 {
                    self.row.put(base + i, value)
                }
            } else if target < 8 {
                self.row.put(base + target, value)
            }
        }
    }
}
#[cfg(any(feature = "pulse", feature = "march"))]
impl Options {
    pub fn index_signals(&mut self, row: crate::device::Row, seq: u32) {
        if self.entries.n == 0 || row.lane != 0 {
            return;
        }
        let start = row.signal_page() + 2048;
        let index = ForcedIndex { row, start, seq };
        // The supervisor initializes each row to zero. This private
        // region is used once, by the draw owner, then cleared.
        for i in (0..self.entries.n).rev() {
            index.store(self.entries.n - i, self.entries.selector(i))
        }
        self.index = Some(index);
    }
}
