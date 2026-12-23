//! The addressed waiting threshold is renewed on completion. A change
//! of basis resets repetition without silently replacing a hypothesis.
use super::{
    reviews::{Evidence, Reviews},
    *,
};
use crate::draws::Key;
#[derive(Clone, Copy, Default)]
pub(super) struct Track {
    pub id: u32,
    pub salience: u32,
    pub pending: bool,
    pub sustained: bool,
    available: bool,
    pub basis: u64,
    pub belief: u32,
    pub repeats: u32,
    pub remaining: u32,
    pub rate: u32,
    roll: [u32; 2],
    pub due: Option<[u32; 3]>,
}
pub(super) struct Address {
    pub key: Key,
    pub resident: u32,
}
impl Track {
    pub fn open(l: List, i: u32, r: &Reviews, t: u32, style: u32) -> Check<Self> {
        let (id, salience, pending) = (l.at(i, 0), l.at(i, 2), l.at(i, 3));
        require(
            (1..1 << 24).contains(&id) && l.at(i, 1) < 3 && salience <= 10000 && pending <= 1,
            Fault::Invalid,
        )?;
        let reading = r.at(id, t).ok_or(Fault::Denied)?;
        Ok(Self {
            id,
            salience,
            pending: pending == 1,
            sustained: style == 1 && pending == 1,
            available: true,
            basis: reading.basis,
            belief: reading.hypothesis,
            ..Self::default()
        })
    }
    pub fn draw(&mut self, a: &Address, t: u32) -> Check {
        let d = a
            .key
            .draw([0x40000003, (self.id << 8) | 80, a.resident, t], 9000, 64)
            .ok_or(Fault::Rejected)?;
        self.roll = [d.word, d.attempt];
        self.remaining = (1000 + d.value) * 3600;
        Ok(())
    }
    pub fn rate(&mut self, pressure: u32) {
        let base = self.salience + 2500 * u32::from(self.pending) + pressure / 2;
        self.rate = if !self.available {
            0
        } else if self.sustained {
            base
        } else {
            base / (1 + self.repeats)
        }
    }
    pub fn consult(&mut self, reviews: &Reviews, t: u32) -> Option<Evidence> {
        let Some(r) = reviews.at(self.id, t) else {
            self.available = false;
            self.due = None;
            self.rate = 0;
            return None;
        };
        self.available = true;
        if r.basis != self.basis {
            self.repeats = 0;
            self.basis = r.basis
        }
        Some(r)
    }
    pub fn integrate(&mut self, at: u32, dt: u32, kind: u32, active: bool) {
        if kind == 2 {
            self.sustained = false;
            return;
        }
        if active || self.due.is_some() || self.rate == 0 {
            return;
        }
        self.remaining = self.remaining.saturating_sub(dt.saturating_mul(self.rate));
        if self.remaining == 0 {
            self.due = Some([0, at, kind])
        }
    }
    pub fn event(&self, e: Evidence, from: u32, request: [u32; 3]) -> [u32; 13] {
        [
            self.id,
            request[0],
            request[2],
            request[1],
            from,
            from + 60,
            e.sources,
            e.hypothesis,
            u32::from(e.hypothesis != self.belief),
            self.roll[0],
            self.roll[1],
            e.basis as u32,
            (e.basis >> 32) as u32,
        ]
    }
    pub fn write(self, c: &mut Call) -> Check {
        c.emit([
            self.id,
            u32::from(self.pending),
            u32::from(self.sustained),
            u32::from(self.available),
            self.basis as u32,
            (self.basis >> 32) as u32,
            self.belief,
            self.repeats,
            self.remaining,
            self.rate,
            self.roll[0],
            self.roll[1],
        ])?;
        c.put(u32::from(self.due.is_some()))?;
        if let Some(due) = self.due {
            c.emit(due)?
        }
        Ok(())
    }
}
