//! Stable founder identity, experience, ownership and closing balances.
use super::{Village, present};

/// A founder's public assignment and private cumulative state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Resident {
    /// Dwelling id.
    pub home: u32,
    /// Index in the name catalog, independent of identity.
    pub name: u32,
    /// Age on the first day.
    pub age_days: u32,
    /// Workplace location for workers.
    pub workplace: Option<u32>,
    /// Founding child, when this resident is a parent.
    pub child: Option<u32>,
    /// Parent ids for a child.
    pub parents: [Option<u32>; 2],
    /// Child, household role and worker are 0, 1 and 2.
    pub occupation: u32,
    /// Days working, resting and caring, consecutive active days and encounters.
    pub experience: [u32; 5],
    /// Most recent peer.
    pub last: Option<u32>,
    /// Terminal loss retains the preceding memory.
    pub dead: bool,
}

/// Household books remain addressable after the death of an owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Household {
    /// Founding population of this home.
    pub members: u32,
    /// Cash, food and water.
    pub balance: [u32; 3],
    /// Outstanding principal.
    pub debt: u32,
    /// Titled founder.
    pub owner: u32,
    /// Cash before lending or buying.
    pub initial_cash: u32,
}

/// Book of the workshop held by a founder.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Business {
    /// Workshop index.
    pub index: u32,
    /// Remaining funds.
    pub cash: u32,
    /// Grain in stock.
    pub grain: u32,
}

impl Village<'_> {
    /// Inspect a person by stable founder id.
    #[must_use]
    pub fn resident(self, id: u32) -> Option<Resident> {
        if id >= self.population() {
            return None;
        }
        let p = |i| self.0.word(128 + 16 * id as usize + i);
        let occupation = p(5);
        let parents = if occupation == 0 {
            [present(p(13)), present(p(14))]
        } else {
            [None; 2]
        };
        Some(Resident {
            home: p(0),
            name: p(1),
            age_days: p(2),
            workplace: present(p(3)),
            child: present(p(4)),
            parents,
            occupation,
            experience: std::array::from_fn(|i| p(6 + i)),
            last: present(p(11)),
            dead: p(12) != 0,
        })
    }
    /// Inspect a house by id.
    #[must_use]
    pub fn household(self, id: u32) -> Option<Household> {
        if id >= self.households() {
            return None;
        }
        let p = |i: usize| self.0.word(4992 + 8 * id as usize + i);
        Some(Household {
            members: p(0),
            balance: [p(1), p(2), p(3)],
            debt: p(4),
            owner: p(5),
            initial_cash: p(7),
        })
    }
    /// Read the separate business account of the owner, if any.
    #[must_use]
    pub fn business(self, id: u32) -> Option<Business> {
        if id >= self.population() {
            return None;
        }
        let p = 7400 + 4 * id as usize;
        Some(Business {
            index: self.0.word(p + 2).checked_sub(1)?,
            cash: self.0.word(p),
            grain: self.0.word(p + 1),
        })
    }
}
