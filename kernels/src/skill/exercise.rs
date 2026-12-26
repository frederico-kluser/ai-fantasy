//! Consumption is posted only after checking availability and the
//! attempt's prerequisites. A paid mistake still consumes its material.
use super::*;
impl Workshop {
    fn ready(&self, e: Event, m: Method, n: &Note) -> u32 {
        if !self.qualified(e.p, m, e.at()) {
            return 6;
        }
        if e.kind() == 4 && self.status(n, m, e.at()) != 2 {
            return 5;
        }
        if n.count() == 0 || e.kind() != 2 && n.count() != m.n() {
            return 7;
        }
        0
    }
    #[inline(never)]
    pub(super) fn consume(&mut self, e: Event, m: Method) -> Check<u32> {
        let t = self.stock;
        let owns = |i| t.at(i, 0) == e.get(5) && t.at(i, 1) == e.get(2);
        if !(0..t.n).any(owns) {
            return Ok(9);
        }
        let find = |id, amount| {
            (0..t.n).find(|&i| owns(i) && t.at(i, 2) == id && self.free[i as usize] >= amount)
        };
        if m.value(2) != NONE && find(m.value(2), 1).is_none() {
            return Ok(8);
        }
        let Some(i) = find(m.value(3), m.value(4)) else {
            return Ok(10);
        };
        require(
            !(0..self.ledger.n).any(|k| self.ledger.at(k, 0) == e.id()),
            Fault::Conflict,
        )?;
        self.free[i as usize] -= m.value(4);
        self.time = e.at();
        Ok(0)
    }
    fn attempt(&self, c: &mut Call, e: Event, n: &mut Note) -> Check<bool> {
        let m = e.method()?;
        let correct = (0..m.n()).all(|i| n.parts[i as usize].understood == m.value(7 + i));
        let rate = if n.present().all(|p| p.via == 2) {
            3000
        } else {
            1000
        };
        let before = n.dex;
        if e.kind() != 2 {
            n.dex = (before as i32 + rate * (e.get(6) as i32 - before as i32) / 10000) as u32
        }
        if self.focused(e.p, m) {
            Self::report_attempt(c, e, n, correct, before)?;
        }
        if e.kind() == 3 && correct {
            n.learned = e.at();
            n.cause = e.id()
        }
        if e.kind() == 4 {
            n.last = e.at()
        }
        let expires = self.expires(e.p, m, e.at())?;
        for part in &mut n.parts {
            if part.source != 0 {
                part.expires = expires
            }
        }
        Ok(correct)
    }
    fn report_attempt(c: &mut Call, e: Event, n: &Note, correct: bool, before: u32) -> Check {
        c.emit([
            1,
            e.id(),
            e.kind(),
            e.at(),
            e.get(6),
            u32::from(correct),
            before,
            n.dex,
            n.count(),
        ])?;
        for a in n.present() {
            c.put(a.source)?
        }
        Ok(())
    }
    pub(super) fn present(&self, e: Event, from: u32) -> bool {
        let t = self.stays;
        (0..t.n).any(|i| t.at(i, 0) == e.get(2) && t.at(i, 1) <= from && t.at(i, 2) >= e.at())
    }
    pub(super) fn perform(&mut self, c: &mut Call, e: Event, from: u32) -> Check<Receipt> {
        if !self.present(e, from) {
            return Ok(e.receipt(4));
        }
        let m = e.method()?;
        let mut n = self.recall(e.p, m, e.at());
        let reason = self.ready(e, m, &n);
        if reason != 0 {
            return Ok(e.receipt(reason));
        }
        let cost = self.consume(e, m)?;
        if cost != 0 {
            return Ok(e.receipt(cost));
        }
        self.until[e.p] = e.at();
        let audience = self.watch(c, e, from, &n)?;
        let correct = self.attempt(c, e, &mut n)?;
        self.save(&n)?;
        let units = u32::from(e.kind() == 4 && correct);
        Ok(Receipt([
            e.id(),
            0,
            m.duration(),
            m.value(4),
            units,
            u32::from(correct),
            audience,
        ]))
    }
}
