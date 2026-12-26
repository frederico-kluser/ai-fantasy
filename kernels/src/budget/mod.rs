//! ECO-05. Every lane checks the same input; only independent subsets
//! are distributed. A uniform barrier separates scoring from selection.
mod benefits;
mod catalog;
mod compare;
mod settle;
use crate::device::Row;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use catalog::{Offer, Part};
use compare::Score;
const N: usize = 12;
const PARTS: usize = 26;
const PEOPLE: usize = 16;
const KEYS: usize = 20;
struct Budget {
    id: u32,
    family: u32,
    currency: u32,
    food: u32,
    grain: u32,
    at: u32,
    time: u32,
    members: u32,
    next: u64,
    opening: u32,
    before: u32,
    receipts: u32,
    income: u32,
    principal: u32,
    rent: u32,
    auth: List,
    cash: List,
    stock: List,
    owner: usize,
    available: u32,
    offers: [Offer; N],
    n: usize,
    parts: [Part; PARTS],
    used: usize,
    details: bool,
}
impl Budget {
    #[inline(never)]
    fn read(c: &mut Call) -> Check<Self> {
        let (id, family, currency, food, grain) =
            (c.next()?, c.next()?, c.next()?, c.next()?, c.next()?);
        let (at, time, members) = (c.next()?, c.next()?, c.next()?);
        let next = u64::from(c.next()?) | (u64::from(c.next()?) << 32);
        let (opening, before, receipts) = (c.next()?, c.next()?, c.next()?);
        let (income, prior, repaid, rent) = (c.next()?, c.next()?, c.next()?, c.next()?);
        let (principal, spent, available) = Self::cash_flow(before, prior, repaid, rent)?;
        let (auth, cash, stock) = (c.table(2)?, c.table(4)?, c.table(5)?);
        let mut s = Self {
            id,
            family,
            currency,
            food,
            grain,
            at,
            time,
            members,
            next,
            opening,
            before,
            receipts,
            income,
            principal,
            rent,
            auth,
            cash,
            stock,
            owner: 0,
            available,
            offers: [Offer::default(); N],
            n: 0,
            parts: [Part::default(); PARTS],
            used: 0,
            details: false,
        };
        s.owner = s.check_opening(spent)?;
        s.catalog(c)?;
        s.details = c.range(0, 1)? == 1;
        Ok(s)
    }

    fn cash_flow(before: u32, prior: u32, repaid: u32, rent: u32) -> Check<(u32, u32, u32)> {
        let principal = prior.checked_add(repaid).ok_or(Fault::Range)?;
        let spent = repaid.checked_add(rent).ok_or(Fault::Range)?;
        let available = before.checked_sub(spent).ok_or(Fault::Funds)?;
        Ok((principal, spent, available))
    }

    fn check_opening(&self, spent: u32) -> Check<usize> {
        require(
            self.auth.n <= PEOPLE as u32
                && self.cash.n <= KEYS as u32
                && self.stock.n <= KEYS as u32,
            Fault::Capacity,
        )?;
        let owner = find(self.cash, self.id).ok_or(Fault::Missing)?;
        require(
            self.time <= self.at && self.before <= self.opening && self.next <= 1_u64 << 32,
            Fault::Conflict,
        )?;
        require(
            self.cash.at(owner, 1) == self.family && self.cash.at(owner, 2) == self.opening - spent,
            Fault::Conflict,
        )?;
        require(
            self.cash.at(owner, 3) == self.available && self.members > 0,
            Fault::Conflict,
        )?;
        Ok(owner as usize)
    }
    fn choose(&self, c: &mut Call) -> Check {
        let r = c.team();
        self.score_all(r);
        r.sync();
        self.reduce(r);
        r.sync();
        if r.lane != 0 {
            return Ok(());
        }
        let selected = Score::best(r, 0);
        if self.details {
            self.benefits(c, r, selected.mask)
        } else {
            self.settle(c, r, selected)
        }
    }
}
fn find(t: List, id: u32) -> Option<u32> {
    (0..t.n).find(|&j| t.at(j, 0) == id)
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    require(code == Rule::Basket, Fault::Unknown)?;
    Budget::read(c)?.choose(c)
}
