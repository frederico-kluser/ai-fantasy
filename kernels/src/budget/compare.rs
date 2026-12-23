//! Each lane reduces its own strided slice before the CTA election. Winners are
//! invariant to block width, including both kinds of legacy tie break.
use super::*;
const SCORES: u32 = 512;
const ELIGIBLE: u32 = SCORES + 4 * 256 * (N as u32 + 1);
const PARTIAL: u32 = ELIGIBLE + 256;
const WINNERS: u32 = PARTIAL + 3 * 256 * PEOPLE as u32;
const PERSONAL: u32 = WINNERS + 5 * (N as u32 + 1);
const _: () = assert!(PERSONAL + 3 * PEOPLE as u32 <= 32768 - 16);

#[derive(Clone, Copy, Default)]
pub(super) struct Score {
    pub mask: u32,
    pub food: u32,
    pub points: u32,
    pub cost: u32,
}

fn earlier(mut a: u32, mut b: u32) -> bool {
    while a != 0 && b != 0 {
        if a.trailing_zeros() != b.trailing_zeros() {
            return a.trailing_zeros() < b.trailing_zeros();
        }
        a &= a - 1;
        b &= b - 1;
    }
    b != 0
}
impl Score {
    fn put(self, r: Row, at: u32) {
        r.put(at, self.mask);
        r.put(at + 1, self.food);
        r.put(at + 2, self.points);
        r.put(at + 3, self.cost)
    }
    fn get(r: Row, at: u32) -> Self {
        Self {
            mask: r.get(at),
            food: r.get(at + 1),
            points: r.get(at + 2),
            cost: r.get(at + 3),
        }
    }
    pub fn best(r: Row, index: u32) -> Self {
        Self::get(r, WINNERS + 5 * index)
    }
    pub fn feasible(r: Row, index: u32) -> bool {
        r.get(WINNERS + 5 * index + 4) != 0
    }
    fn stronger(self, old: Self) -> bool {
        if self.food != old.food {
            return self.food > old.food;
        }
        if self.points != old.points {
            return self.points > old.points;
        }
        if self.cost != old.cost {
            return self.cost < old.cost;
        }
        earlier(self.mask, old.mask)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pref {
    pub mask: u32,
    pub points: u32,
    cost: u32,
}
impl Pref {
    const EMPTY: Self = Self {
        mask: NONE,
        points: 0,
        cost: NONE,
    };
    fn put(self, r: Row, at: u32) {
        r.put(at, self.mask);
        r.put(at + 1, self.points);
        r.put(at + 2, self.cost)
    }
    fn get(r: Row, at: u32) -> Self {
        Self {
            mask: r.get(at),
            points: r.get(at + 1),
            cost: r.get(at + 2),
        }
    }
    pub fn best(r: Row, person: u32) -> Self {
        Self::get(r, PERSONAL + 3 * person)
    }
    fn include(&mut self, v: Self) {
        if v.points > self.points
            || v.points == self.points && (v.cost, v.mask) < (self.cost, self.mask)
        {
            *self = v
        }
    }
    fn reduce(r: Row, person: u32, width: u32) {
        let mut best = Self::EMPTY;
        for lane in 0..width {
            best.include(Self::get(r, PARTIAL + 3 * (person * 256 + lane)))
        }
        best.put(r, PERSONAL + 3 * person)
    }
}
struct Cart {
    score: Score,
    paid: [u32; PEOPLE],
    stock: [u32; KEYS],
    visitors: u32,
    history: [u32; PARTS],
    points: [u32; PEOPLE],
    seen: u32,
}
impl Cart {
    fn new(mask: u32) -> Self {
        Self {
            score: Score {
                mask,
                ..Score::default()
            },
            paid: [0; PEOPLE],
            stock: [0; KEYS],
            visitors: 0,
            history: [0; PARTS],
            points: [0; PEOPLE],
            seen: 0,
        }
    }
    fn add(&mut self, p: usize, gain: u32) {
        self.score.points += gain;
        self.points[p] += gain;
        self.seen |= 1 << p
    }
    fn visit(&mut self, s: &Budget, index: usize) -> bool {
        let row = &s.offers[index];
        if row.guests & self.visitors != 0 {
            return false;
        }
        let mut count = 0;
        for (i, o) in s.offers[..=index].iter().enumerate() {
            if self.score.mask & (1 << i) != 0 && o.kind == 2 && o.place == row.place {
                count += 1
            }
        }
        if count > row.seats {
            return false;
        }
        self.visitors |= row.guests;
        self.add(row.person, row.points);
        true
    }
    fn include(&mut self, s: &Budget, index: usize) -> bool {
        let t = &s.offers[index];
        if t.cap == PEOPLE || t.price > s.available - self.score.cost {
            return false;
        }
        if t.price > s.auth.at(t.cap as u32, 1) - self.paid[t.cap] {
            return false;
        }
        self.paid[t.cap] += t.price;
        self.score.cost += t.price;
        if t.kind == 2 {
            return self.visit(s, index);
        }
        if t.qty > s.stock.at(t.stock as u32, 3) - self.stock[t.stock] {
            return false;
        }
        self.stock[t.stock] += t.qty;
        for p in &s.parts[t.first..t.end] {
            let gain = p.gain(self.history[p.group]);
            self.history[p.group] += p.units;
            self.add(p.person, gain);
            if t.kind == 0 {
                self.score.food += gain
            }
        }
        true
    }
    fn register(&self, prefs: &mut [Pref; PEOPLE]) {
        let mut seen = self.seen;
        while seen != 0 {
            let p = seen.trailing_zeros() as usize;
            prefs[p].include(Pref {
                mask: self.score.mask,
                points: self.points[p],
                cost: self.score.cost,
            });
            seen &= seen - 1
        }
    }
}

impl Budget {
    #[inline(never)]
    pub(super) fn score_all(&self, r: Row) {
        let mut prefs = [Pref::EMPTY; PEOPLE];
        let mut best = [Score::default(); N + 1];
        let mut feasible = 0;
        let mut mask = r.lane;
        if mask >= 1 << self.n {
            return;
        }
        while mask < 1 << self.n {
            let mut cart = Cart::new(mask);
            let mut bits = mask;
            while bits != 0 {
                if !cart.include(self, bits.trailing_zeros() as usize) {
                    break;
                }
                bits &= bits - 1
            }
            if bits == 0 {
                feasible |= mask;
                cart.register(&mut prefs);
                select(cart.score, &mut best[..=self.n])
            }
            mask += r.width
        }
        r.put(ELIGIBLE + r.lane, feasible);
        for (j, s) in best[..=self.n].iter().enumerate() {
            s.put(r, SCORES + 4 * (j as u32 * 256 + r.lane))
        }
        for (person, p) in prefs.iter().enumerate() {
            p.put(r, PARTIAL + 3 * (person as u32 * 256 + r.lane))
        }
    }
    #[inline(never)]
    pub(super) fn reduce(&self, r: Row) {
        let width = r.width.min(1 << self.n);
        if (16..32).contains(&r.lane) {
            Pref::reduce(r, r.lane - 16, width)
        }
        if r.lane > self.n as u32 {
            return;
        }
        let excluded = (1_u32 << r.lane) >> 1;
        let mut best = Score::default();
        let mut feasible = 0;
        for lane in 0..width {
            let current = Score::get(r, SCORES + 4 * (r.lane * 256 + lane));
            feasible |= r.get(ELIGIBLE + lane);
            if current.stronger(best) {
                best = current
            }
        }
        best.put(r, WINNERS + 5 * r.lane);
        r.put(WINNERS + 5 * r.lane + 4, feasible & excluded)
    }
}
fn select(current: Score, best: &mut [Score]) {
    for (i, old) in best.iter_mut().enumerate() {
        let excluded = (1_u32 << i) >> 1;
        if current.mask & excluded == 0 && current.stronger(*old) {
            *old = current
        }
    }
}
