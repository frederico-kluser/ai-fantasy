//! Compact event and turn decoding. No arithmetic here decides an outcome.
use super::Record;

/// Intent, its resolution and the other participant in a confirmed encounter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Choice {
    /// Resident id.
    pub actor: u32,
    /// Intended contact.
    pub contact: Option<u32>,
    /// Wait, reminder and approach are 0, 1 and 2.
    pub kind: u32,
    /// This person initiated the accepted encounter.
    pub initiated: bool,
    /// Actual contact, possibly initiated by someone else.
    pub met: Option<u32>,
}

/// A settled or refused purchase.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Purchase {
    /// Stable event id.
    pub event: u32,
    /// Paying home.
    pub household: u32,
    /// Supplying home.
    pub vendor: u32,
    /// Proposing resident.
    pub buyer: u32,
    /// Settled cost, zero when refused.
    pub cost: u32,
    /// Selected utility.
    pub score: u32,
}

/// Journal at a single dawn.
#[derive(Clone, Copy, Debug)]
pub struct Day<'a>(pub(super) Record<'a>, pub(super) usize);

impl Day<'_> {
    fn at(self, i: usize) -> u32 {
        self.0.word(self.1 + i)
    }
    /// Rotation, turns, attendance, pairs, inspected, rejected, encounters, purchases,
    /// meals, ledger rows, overdue, payments, shocks, denied evictions, events, work.
    #[must_use]
    pub fn counts(self) -> [u32; 16] {
        std::array::from_fn(|i| self.at(i))
    }
    /// Seven phase identifiers in causal order.
    #[must_use]
    pub fn phases(self) -> [u32; 7] {
        std::array::from_fn(|i| self.at(114 + i))
    }
    /// Raw random word, retry number and selected rotation.
    #[must_use]
    pub fn rotation(self) -> [u32; 3] {
        [self.at(121), self.at(124), self.at(0)]
    }
    /// Activity by rank among the living in resident order. Rest, work, care are 0, 1, 2.
    #[must_use]
    pub fn turn(self, i: u32) -> Option<u32> {
        if i >= self.at(1).min(300) {
            return None;
        }
        Some((self.at(16 + i as usize / 16) >> (i % 16 * 2)) & 3)
    }
    /// Resident id for a dated loss.
    #[must_use]
    pub fn shock(self, i: u32) -> Option<u32> {
        (i < self.at(12).min(2)).then(|| self.at(122 + i as usize))
    }
    /// Read one attendee in stable id order.
    #[must_use]
    pub fn choice(self, i: u32) -> Option<Choice> {
        if i >= self.at(2).min(60) {
            return None;
        }
        let w = self.at(36 + i as usize);
        let other = |id: u32| (id != 511).then_some(id);
        Some(Choice {
            actor: w & 511,
            contact: other((w >> 9) & 511),
            kind: (w >> 18) & 3,
            initiated: (w & (1 << 20)) != 0,
            met: other((w >> 21) & 511),
        })
    }
    /// Inspect a proposed meal, including an unsuccessful proposal.
    #[must_use]
    pub fn purchase(self, i: u32) -> Option<Purchase> {
        if i >= self.at(7).min(6) {
            return None;
        }
        let p = 96 + 3 * i as usize;
        let w = self.at(p + 1);
        Some(Purchase {
            event: self.at(p),
            household: w & 511,
            vendor: (w >> 9) & 511,
            buyer: (w >> 18) & 511,
            cost: w >> 27,
            score: self.at(p + 2),
        })
    }
}
