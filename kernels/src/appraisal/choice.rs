//! Assess features against the personal reference at the decision cut.
//! A later signal cannot revoke the first satisfaction or withdrawal.
use super::{
    material::{Funds, Item, Log},
    *,
};
fn value(l: List, kind: u32, id: u32) -> [u32; 6] {
    let found = (0..l.n).find(|&i| l.at(i, 0) == kind && l.at(i, 1) == id);
    match found {
        Some(i) => core::array::from_fn(|k| l.at(i, k as u32 + 2)),
        None => [0; 6],
    }
}
fn deficit(r: Item, v: List, reference: u32, fear: u32) -> [u32; 6] {
    let bond = if r.home() == NONE {
        0
    } else {
        value(v, 0, r.home())[1]
    };
    [
        10000 * u32::from(r.home() == NONE),
        10000 - r.value,
        (10000 - r.amount).max(fear),
        10000 - r.term,
        reference.saturating_sub(r.count),
        10000 - bond,
    ]
}
fn alias(r: Item) -> u32 {
    if r.id == 0 { NONE } else { r.id }
}
pub(super) struct Outlook<'a> {
    log: &'a Log,
    values: List,
    funds: Funds,
    needs: [u32; 6],
    weights: [u32; 6],
    sources: [u32; 6],
}
impl<'a> Outlook<'a> {
    pub fn new(log: &'a Log, values: List, funds: Funds) -> Self {
        let needs = deficit(log.current, values, log.peer.value, log.fear.value);
        let mut sources = [0; 6];
        let mut weights = [10000; 6];
        sources[0] = 1 << (log.current.id - 1);
        for i in 1..5 {
            let v = value(values, 1, 600 + i as u32);
            weights[i] = 2000 + 8000 * v[0] / 10000;
            sources[i] = v[4]
        }
        if log.current.home() != NONE {
            sources[5] = value(values, 0, log.current.home())[5]
        }
        Self {
            log,
            values,
            funds,
            needs,
            weights,
            sources,
        }
    }
    fn features(&self, q: Item) -> Check<Item> {
        if q.feature == 0 {
            return Ok(Item {
                flag: 613,
                term: 10000,
                ..Item::default()
            });
        }
        let r = self
            .log
            .items()
            .find(|r| r.id == q.feature)
            .ok_or(Fault::Denied)?;
        require(r.at == q.at && (620..=622).contains(&r.flag), Fault::Denied)?;
        let ok = if q.flag == 633 {
            r.home() != q.target()
        } else {
            r.home() == q.target() && r.flag + 10 == q.flag
        };
        require(ok, Fault::Denied)?;
        Ok(r)
    }
    fn held(&self, q: Item, prior: bool) -> Option<bool> {
        self.log
            .items()
            .rev()
            .find(|r| r.flag == 643 && r.term == q.target() && (!prior || r.key() < q.key()))
            .map(|r| r.value == 1)
    }
    fn effects(&self, q: Item, f: Item) -> ([i32; 7], [u32; 4]) {
        let mut points = [0; 7];
        let mut item = [0; 4];
        if q.flag == 634 {
            let [identity, bond, utility, source, _, _] = value(self.values, 2, q.target());
            let weight = 5000 + identity / 2;
            let held = self.held(q, false) == Some(true);
            let gap = if held { 0 } else { utility };
            item = [gap, weight, bond, source];
            points[5] = if held { 0 } else { bond as i32 };
            points[6] = (gap * weight / 10000) as i32
        } else {
            let after = deficit(f, self.values, self.log.peer.value, 0);
            for i in 0..6 {
                points[i] =
                    (self.needs[i] as i32 - after[i] as i32) * self.weights[i] as i32 / 10000
            }
        }
        (points, item)
    }
    fn obstacle(&self, q: Item, priority: i32) -> u32 {
        let b = &self.funds;
        if q.amount > b.cash.saturating_add(b.credit) {
            1
        } else if q.value > b.gap {
            2
        } else if priority <= 0 {
            3
        } else {
            0
        }
    }
    fn end(&self, q: Item, f: Item) -> [u32; 3] {
        let mut reference = 0;
        for r in self.log.items() {
            if r.flag == 642 {
                reference = r.value
            }
            if r.at <= q.at {
                continue;
            }
            if r.flag == 644 && r.term == q.id {
                return [r.id, r.at, r.value];
            }
            if achieved(q, f, r, reference) {
                return [r.id, r.at, NONE];
            }
        }
        [NONE; 3]
    }
    fn goal(&self, c: &mut Call, q: Item) -> Check {
        let basis = self.check_basis(q)?;
        let f = self.features(q)?;
        c.emit([
            q.id,
            q.flag - 630,
            q.target(),
            basis,
            alias(f),
            q.amount,
            q.value,
        ])?;
        let (points, item) = self.effects(q, f);
        c.emit(points.map(|x| x as u32))?;
        let end = self.end(q, f);
        if end[0] == NONE {
            let priority = points.iter().sum();
            let reason = self.obstacle(q, priority);
            c.emit([
                u32::from(reason != 0),
                reason,
                priority as u32,
                self.funds.until,
            ])?
        } else {
            c.emit([2 + u32::from(end[2] != NONE), 0, 0, NONE])?
        }
        c.emit(end)?;
        c.put(u32::from(q.flag == 634))?;
        if q.flag == 634 {
            c.emit(item)?
        }
        Ok(())
    }

    fn check_basis(&self, q: Item) -> Check<u32> {
        let prior = self
            .log
            .items()
            .rev()
            .find(|r| (610..=613).contains(&r.flag) && r.key() < q.key())
            .ok_or(Fault::Denied)?;
        require(q.flag != 633 || prior.home() == q.target(), Fault::Denied)?;
        require(
            q.flag != 634 || self.held(q, true) == Some(false),
            Fault::Denied,
        )?;
        Ok(prior.id)
    }
    pub fn report(&self, c: &mut Call, reserved: u32) -> Check {
        let l = self.log;
        c.emit([l.current.id, alias(l.peer), alias(l.fear)])?;
        for i in 0..6 {
            c.emit([self.needs[i], self.weights[i], self.sources[i]])?
        }
        let f = &self.funds;
        c.emit([f.cash, reserved, f.credit, alias(l.credit), f.gap])?;
        c.put(l.items().filter(|v| v.offer()).count() as u32)?;
        for q in l.items().filter(|v| v.offer()) {
            self.goal(c, q)?
        }
        Ok(())
    }
}
fn achieved(q: Item, f: Item, r: Item, reference: u32) -> bool {
    if q.flag == 634 {
        return r.flag == 643 && r.term == q.target() && r.value == 1;
    }
    if !(610..=613).contains(&r.flag) {
        return false;
    }
    if f.id == 0 {
        return q.flag == 633 && q.target() != r.home();
    }
    r.home() == f.home()
        && r.flag + 10 == f.flag
        && r.value >= f.value
        && r.amount >= f.amount
        && r.term >= f.term
        && r.count >= reference.min(f.count)
}
