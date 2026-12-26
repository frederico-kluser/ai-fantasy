//! Up to two versions with at most four sources each. Repetition by
//! the same origin replaces a version only when its preference improves.
//! The unknown origin sorts before zero. It remains a single source.
use crate::rules::{Call, Check, Fault, List, NONE, require};

#[derive(Default, Clone, Copy)]
pub(super) struct Claim {
    pub origin: u32,
    pub version: u32,
    pub from: u32,
    pub when: u32,
    pub account: u32,
    pub strength: u32,
}
impl Claim {
    pub fn load(t: List, i: u32, at: u32) -> Check<Self> {
        let value = |j| t.at(i, at + j);
        let c = Self {
            origin: value(0),
            version: value(1),
            from: value(2),
            when: value(3),
            account: value(4),
            strength: value(5),
        };
        require(c.origin == NONE || c.origin < 8, Fault::Range)?;
        require(
            c.from < 8 && c.account < 256 && c.strength <= 10000,
            Fault::Range,
        )?;
        Ok(c)
    }
    pub fn values(self) -> [u32; 6] {
        [
            self.origin,
            self.version,
            self.from,
            self.when,
            self.account,
            self.strength,
        ]
    }
    fn priority(self) -> (u32, u32, u32, u32) {
        (self.version, self.strength, !self.from, !self.when)
    }
    fn order(self) -> u32 {
        self.origin.wrapping_add(1)
    }
    fn support(self, newest: u32) -> u32 {
        self.strength
            .saturating_sub(100 * ((newest - self.when) / 8).min(16))
    }
    fn key(self, newest: u32) -> (u32, u32) {
        (self.support(newest), !self.order())
    }
}
#[derive(Default, Clone, Copy)]
struct Group {
    count: u32,
    sum: u32,
    account: u32,
}
impl Group {
    fn rank(self) -> (bool, u32, u32) {
        // In the canonical text for sorted single-digit IDs, a comma
        // precedes the closing bracket. Earlier presence wins that tie.
        (self.count != 0, self.sum, self.account.reverse_bits())
    }
}

#[derive(Default)]
pub(super) struct Belief {
    rows: [Claim; 9],
    pub n: usize,
    pub accepted: bool,
    pub account: u32,
    pub strength: u32,
}
impl Belief {
    pub fn items(&self) -> &[Claim] {
        &self.rows[..self.n]
    }
    pub fn push(&mut self, v: Claim) -> Check {
        require(self.n < 8, Fault::Capacity)?;
        require(
            !self.items().iter().any(|e| e.origin == v.origin),
            Fault::Duplicate,
        )?;
        self.rows[self.n] = v;
        self.n += 1;
        Ok(())
    }
    fn include(&mut self, v: Claim) {
        if let Some(i) = self.items().iter().position(|e| e.origin == v.origin) {
            if v.priority() > self.rows[i].priority() {
                self.rows[i] = v
            }
        } else {
            self.rows[self.n] = v;
            self.n += 1
        }
    }
    fn sort(&mut self, mut before: impl FnMut(Claim, Claim) -> bool) {
        for i in 1..self.n {
            let mut k = i;
            while k > 0 && before(self.rows[k], self.rows[k - 1]) {
                self.rows.swap(k, k - 1);
                k -= 1
            }
        }
    }
    fn accounts(&self, newest: u32) -> [Group; 2] {
        let mut top = [Group::default(); 2];
        for (i, v) in self.items().iter().enumerate() {
            if self.rows[..i].iter().any(|c| c.account == v.account) {
                continue;
            }
            let mut g = Group {
                account: v.account,
                ..Group::default()
            };
            for c in self
                .items()
                .iter()
                .filter(|e| e.account == v.account)
                .take(4)
            {
                g.sum += c.support(newest);
                g.count += 1
            }
            if g.rank() > top[0].rank() {
                top[1] = top[0];
                top[0] = g
            } else if g.rank() > top[1].rank() {
                top[1] = g
            }
        }
        top
    }
    fn retain(&mut self, mut top: [Group; 2]) {
        let mut n = 0;
        for i in 0..self.n {
            let v = self.rows[i];
            for g in &mut top {
                if g.count != 0 && g.account == v.account {
                    self.rows[n] = v;
                    g.count -= 1;
                    n += 1;
                    break;
                }
            }
        }
        self.n = n;
        self.sort(|a, b| a.order() < b.order())
    }
    #[inline(never)]
    pub fn merge(&mut self, next: Claim) {
        let newest = self.items().iter().fold(next.when, |n, e| n.max(e.when));
        self.include(next);
        self.sort(|a, b| a.key(newest) > b.key(newest));
        let [first, second] = self.accounts(newest);
        self.retain([first, second]);
        self.accepted = first.sum >= 3000 && first.sum - second.sum >= 1000;
        self.account = first.account;
        self.strength = first.sum.min(10000)
    }
}
pub(super) fn run(c: &mut Call) -> Check {
    if c.team().lane != 0 {
        return Ok(());
    }
    let t = c.table(6)?;
    require(t.n <= 128, Fault::Capacity)?;
    let mut b = Belief::default();
    for i in 0..t.n {
        b.merge(Claim::load(t, i, 0)?);
        c.emit([b.accepted as u32, b.account, b.strength, b.n as u32])?;
        for v in b.items() {
            c.emit(v.values())?
        }
    }
    Ok(())
}
