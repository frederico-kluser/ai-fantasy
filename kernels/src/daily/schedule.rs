//! Prior obligations and the calendar projection of accepted offers.
use super::{
    Check, Fault, List, NONE, require,
    routine::{DAY, Day, MAX, Offer},
};

#[derive(Default)]
pub(super) struct Schedule {
    chosen: [Offer; MAX],
    len: usize,
    pub seconds: [u32; 7],
}
#[derive(Clone, Copy)]
pub(super) struct Span {
    pub id: u32,
    pub who: u32,
    pub p: u32,
    pub from: u32,
    pub to: u32,
    pub kind: u32,
}
impl Span {
    pub fn read(q: List, i: u32) -> Self {
        let f = |k| q.at(i, k);
        Self {
            id: f(0),
            who: f(1),
            p: f(2),
            from: f(3),
            to: f(4),
            kind: f(5),
        }
    }
    fn overlaps(self, o: Offer) -> bool {
        self.from < o.to && o.from < self.to
    }
}
impl Day {
    pub fn spans(&self) -> impl Iterator<Item = Span> + '_ {
        (0..self.spans.n).map(|i| Span::read(self.spans, i))
    }
    fn capacity(&self, o: Offer) -> bool {
        let mut used = 0;
        for s in self
            .spans()
            .filter(|s| s.kind < 5 && s.p == o.p && s.overlaps(o))
        {
            if s.from <= o.from {
                used += 1
            } else {
                let in_use = self
                    .spans()
                    .filter(|t| t.kind < 5 && t.p == o.p && t.from <= s.from && s.from < t.to)
                    .count();
                if in_use >= self.places.at(o.p, 0) as usize {
                    return false;
                }
            }
        }
        used < self.places.at(o.p, 0)
    }
    pub fn companion_present(&self, o: Offer) -> bool {
        if o.friend == self.id {
            return false;
        }
        let mut cursor = o.from;
        for _ in 0..self.spans.n {
            let span = self.spans().find(|s| {
                s.kind == 3 && s.who == o.friend && s.p == o.p && s.from <= cursor && cursor < s.to
            });
            let Some(r) = span else { return false };
            cursor = r.to;
            if cursor >= o.to {
                return true;
            }
        }
        false
    }
    fn invitation(&self, o: Offer) -> u32 {
        if o.friend == NONE {
            return 0;
        }
        if o.accepted == 0 {
            return 5;
        }
        if !self.companion_present(o) {
            return 6;
        }
        let attend = (1 << self.id) | (1 << o.friend);
        if self.places.at(o.p, 1) & attend != attend {
            return 13;
        }
        for s in self.spans() {
            if s.id == o.meeting {
                return 12;
            }
            if s.kind == 6 && s.who & attend != 0 && s.overlaps(o) {
                return 7;
            }
        }
        0
    }
}
impl Schedule {
    pub fn open(d: &Day) -> Check<Self> {
        let mut s = Self::default();
        for r in d.spans() {
            require(r.from <= r.to && r.kind <= 6, Fault::Invalid)?;
            if r.kind == 6 || r.who != d.id {
                continue;
            }
            let n = r.to.min(d.end).saturating_sub(r.from.max(d.start));
            s.take(usize::from(r.kind == 5), n)?
        }
        Ok(s)
    }
    fn take(&mut self, i: usize, n: u32) -> Check {
        self.seconds[i] = self.seconds[i].checked_add(n).ok_or(Fault::Range)?;
        require(self.seconds[i] <= DAY, Fault::Conflict)
    }
    pub fn close(&mut self) -> Check {
        let used = self.seconds[..6].iter().sum();
        self.seconds[6] = DAY.checked_sub(used).ok_or(Fault::Conflict)?;
        Ok(())
    }
    pub fn accept(&mut self, o: Offer) -> Check {
        require(self.len < MAX, Fault::Capacity)?;
        self.chosen[self.len] = o;
        self.len += 1;
        self.take(2 + o.activity as usize, o.to - o.from)
    }
    pub fn refuse(&self, d: &Day, o: Offer) -> u32 {
        if o.from < d.opened {
            return 1;
        }
        if d.spans().any(|s| s.id == o.id) {
            return 12;
        }
        if d.places.at(o.p, 1) & (1 << d.id) == 0 {
            return 2;
        }
        if d.spans()
            .any(|s| s.kind != 6 && s.who == d.id && s.overlaps(o))
        {
            return 3;
        }
        if self.len > 0 && self.chosen[self.len - 1].to > o.from {
            return 3;
        }
        if !d.capacity(o) {
            return 4;
        }
        d.invitation(o)
    }
    pub fn preference(&self, d: &Day, o: Offer) -> u32 {
        if o.activity != 3 {
            return o.preference;
        }
        let recent = |at| o.from >= at && o.from - at < d.cooldown;
        let old = d
            .spans()
            .any(|s| s.kind == 3 && s.who == d.id && s.p == o.p && recent(s.to));
        let new = self.chosen[..self.len]
            .iter()
            .any(|r| r.activity == 3 && r.p == o.p && recent(r.to));
        if old || new {
            o.preference / 2
        } else {
            o.preference
        }
    }
}
