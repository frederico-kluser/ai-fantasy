//! Exact ordering of the historical canonical JSON, without a heap or
//! a digest. Decimal tokens include the following comma or closing byte.
use super::*;
use core::cmp::Ordering::{self, Equal};

#[inline(never)]
fn number(mut n: u32, last: bool) -> u64 {
    let mut out = if last { 15u64 << 40 } else { 0 };
    loop {
        out = (out >> 4) | (u64::from(1 + n % 10) << 40);
        n /= 10;
        if n == 0 {
            return out;
        }
    }
}
fn signed(n: u32, last: bool) -> (bool, u64) {
    let v = n as i32;
    (v >= 0, number(v.unsigned_abs(), last))
}
fn gates(a: List, b: List) -> Ordering {
    if a.n == 0 || b.n == 0 {
        return a.n.cmp(&b.n);
    }
    let key = |l: List, i| (number(l.at(i, 0), false), number(l.at(i, 1), true));
    for i in 0..a.n.min(b.n) {
        let cmp = key(a, i).cmp(&key(b, i));
        if cmp != Equal {
            return cmp;
        }
    }
    b.n.cmp(&a.n)
}
fn goals(a: List, b: List) -> Ordering {
    let key = |l: List, i| number(l.at(i, 0), i + 1 == l.n);
    for i in 0..a.n.min(b.n) {
        let cmp = key(a, i).cmp(&key(b, i));
        if cmp != Equal {
            return cmp;
        }
    }
    b.n.cmp(&a.n)
}
fn stakes(l: List, mut a: u32, mut b: u32) -> Ordering {
    if a == 0 || b == 0 {
        return a.cmp(&b);
    }
    let key = |mask: &mut u32| {
        let [kind, id, change, weight, points] = balance::stake(l, balance::next(l, mask));
        (
            signed(change, false),
            signed(points, false),
            number(id, false),
            kind,
            number(weight, true),
        )
    };
    while a != 0 && b != 0 {
        let cmp = key(&mut a).cmp(&key(&mut b));
        if cmp != Equal {
            return cmp;
        }
    }
    b.cmp(&a)
}
fn outcomes(l: List, a: &Action, b: &Action) -> Ordering {
    let key = |r: [u32; 6]| (signed(r[3], false), number(r[2], false), r[1]);
    for i in 0..a.n.min(b.n) {
        let (x, y) = (a.events[i], b.events[i]);
        let cmp = key(x).cmp(&key(y)).then_with(|| stakes(l, x[5], y[5]));
        if cmp != Equal {
            return cmp;
        }
    }
    b.n.cmp(&a.n)
}
#[inline(never)]
fn effect(l: List, a: &Action, b: &Action) -> Ordering {
    let terms = |r: &Action| {
        let id = if r.source == 0 {
            u64::MAX
        } else {
            number(r.id, false)
        };
        (id, number(r.money, false), r.source != 4)
    };
    let key = |r: &Action| (number(r.seconds, false), ORDER[r.source as usize]);
    gates(a.gates, b.gates)
        .then_with(|| goals(a.goals, b.goals))
        .then_with(|| terms(a).cmp(&terms(b)))
        .then_with(|| outcomes(l, a, b))
        .then_with(|| key(a).cmp(&key(b)))
}
#[derive(Default)]
struct Groups {
    first: [usize; N],
    n: usize,
    rows: [[u32; 3]; N],
    wait: usize,
}
impl Groups {
    #[inline(never)]
    fn build(panel: &mut Panel) -> Self {
        let mut s = Self {
            wait: N,
            ..Self::default()
        };
        let rows = &mut panel.actions;
        for i in 0..panel.n {
            if rows[i].score == EMPTY {
                continue;
            }
            let mut j = 0;
            while j < s.n && effect(panel.stakes, &rows[s.first[j]], &rows[i]).is_lt() {
                j += 1
            }
            if j < s.n && effect(panel.stakes, &rows[s.first[j]], &rows[i]) == Equal {
                rows[i].group = s.first[j] as u32;
                continue;
            }
            s.first.copy_within(j..s.n, j + 1);
            s.first[j] = i;
            rows[i].group = i as u32;
            s.n += 1
        }
        for j in 0..s.n {
            let r = &rows[s.first[j]];
            if r.source == WAIT {
                s.wait = j
            }
            s.rows[j][0] = r.totals[4]
        }
        s
    }
    fn write(&self, c: &mut Call, actions: &mut [Action]) -> Check {
        c.put(self.n as u32)?;
        for j in 0..self.n {
            actions[self.first[j]].weight = self.rows[j][2];
            c.put(self.first[j] as u32)?;
            c.emit(self.rows[j])?
        }
        for r in actions {
            if r.group == NONE {
                continue;
            }
            let j = self.first[..self.n]
                .iter()
                .position(|&k| k == r.group as usize);
            r.group = j.ok_or(Fault::Invalid)? as u32;
            r.totals[4] = self.rows[r.group as usize][0];
        }
        Ok(())
    }
}
impl Panel {
    #[inline(never)]
    pub(super) fn distribute(
        &mut self,
        p: &Policy,
        c: &mut Call,
        promise: Option<Promise>,
    ) -> Check {
        let mut g = Groups::build(self);
        let mut violation = NONE;
        if let Some(rule) = promise {
            if rule.expose(self, p)? {
                g = Groups::build(self)
            }
            let leaders = &g.first[..g.n];
            violation = rule.conflict(c, self, leaders, &mut g.rows)?;
        }
        let rows = &mut g.rows[..g.n];
        let d = Distribution::build(rows, g.wait, p.speed, p.paralysis)?;
        let (index, word, attempt) = d.select(rows, p)?;
        if promise.is_some() {
            c.put(u32::from(index as u32 == violation))?
        }
        let best = &self.actions[g.first[d.best]];
        let chosen = &self.actions[g.first[index]];
        c.emit([
            d.temperature,
            d.overflow,
            best.source,
            best.id,
            chosen.source,
            chosen.id,
        ])?;
        c.emit([word, attempt, index as u32, d.mass])?;
        g.write(c, &mut self.actions[..self.n])
    }
}
