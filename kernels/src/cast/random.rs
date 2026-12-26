//! Freeze the exact draws used to build the cast, followed by setup.
//! Every decision is taken on the device and returned in order.
use super::Forge;
use crate::rules::{Call, Check, Fault, NONE, require};
use crate::streams::{Chance, Key};

impl Forge {
    #[inline(never)]
    pub(super) fn draw(
        &mut self,
        c: &mut Call,
        who: u32,
        purpose: u32,
        dist: Chance<'_>,
    ) -> Check<u32> {
        let key = Key {
            stream: (purpose >= 24) as u32,
            purpose,
            target: who,
        };
        let (kind, probability) = match dist {
            Chance::Raw(_) => (0, NONE),
            Chance::Test(p) => (1, p),
            Chance::Weights(_) => (2, NONE),
        };
        let d = self.streams.roll(key, dist, &self.options)?;
        d.emit(c, 0, key, (kind, probability, false))?;
        Ok(d.result)
    }
    #[inline(never)]
    pub(super) fn sample(
        &mut self,
        c: &mut Call,
        who: u32,
        purpose: u32,
        range: (i32, i32),
    ) -> Check<i32> {
        let (lo, hi) = range;
        require(lo >= -10000 && hi <= 10000 && hi >= lo, Fault::Range)?;
        if hi == lo {
            return Ok(lo);
        }
        let raw = self.draw(c, who, purpose, Chance::Raw((hi - lo + 1) as u32))?;
        Ok(lo + raw as i32)
    }
    pub(super) fn secret(&mut self, c: &mut Call, who: u32, event: u32) -> Check<bool> {
        let chance = super::catalog::PAST[event as usize][0];
        match chance {
            0 => Ok(false),
            10000 => Ok(true),
            _ => Ok(self.draw(c, who, 21, Chance::Test(chance))? == 1),
        }
    }
}
