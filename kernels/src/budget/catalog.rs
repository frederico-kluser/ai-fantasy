//! Resolve personal caps, counterparties and compatible marginal
//! benefit curves once per opening. Candidate order is by event ID.
use super::*;
#[derive(Clone, Copy, Default)]
pub(super) struct Part {
    pub person: usize,
    pub units: u32,
    pub weight: u32,
    pub half: u32,
    pub group: usize,
    pub resource: u32,
}
impl Part {
    pub fn gain(&self, prior: u32) -> u32 {
        let points = |n| self.weight * n / (self.half + n);
        points(prior + self.units) - points(prior)
    }
}
#[derive(Clone, Copy, Default)]
pub(super) struct Offer {
    pub id: u32,
    pub kind: u32,
    pub person: usize,
    pub price: u32,
    pub op: u32,
    pub account: usize,
    pub resource: u32,
    pub stock: usize,
    pub qty: u32,
    pub first: usize,
    pub end: usize,
    pub units: u32,
    pub at: u32,
    pub place: u32,
    pub seats: u32,
    pub guests: u32,
    pub points: u32,
    pub cap: usize,
}
impl Budget {
    fn member(&self, p: u32) -> Check<usize> {
        require(
            p < PEOPLE as u32 && self.members & (1 << p) != 0,
            Fault::Invalid,
        )?;
        Ok(p as usize)
    }
    fn register(&mut self, offer: &mut Offer, parts: List) -> Check {
        self.locate_stock(offer, parts)?;
        let resource = offer.resource;
        offer.first = self.used;
        for i in 0..parts.n {
            let person = self.member(parts.at(i, 0))?;
            require(i == 0 || parts.at(i - 1, 0) < person as u32, Fault::Invalid)?;
            require(
                (1..4).all(|k| (1..=10000).contains(&parts.at(i, k))),
                Fault::Invalid,
            )?;
            let (units, weight, half) = (parts.at(i, 1), parts.at(i, 2), parts.at(i, 3));
            let prev = self.parts[..self.used]
                .iter()
                .find(|p| p.resource == resource && p.person == person);
            let group = if let Some(p) = prev {
                require(weight == p.weight && half == p.half, Fault::Invalid)?;
                p.group
            } else {
                self.used
            };
            offer.units += units;
            self.parts[self.used] = Part {
                person,
                units,
                weight,
                half,
                group,
                resource,
            };
            self.used += 1
        }
        offer.end = self.used;
        require(offer.kind != 0 || offer.units == offer.qty, Fault::Invalid)
    }

    fn locate_stock(&self, offer: &mut Offer, parts: List) -> Check {
        require(
            parts.n > 0 && offer.qty > 0 && offer.price > 0,
            Fault::Invalid,
        )?;
        require(self.used + parts.n as usize <= PARTS, Fault::Capacity)?;
        let resource = offer.resource;
        require(resource != self.grain && resource != NONE, Fault::Invalid)?;
        require((resource == self.food) == (offer.kind == 0), Fault::Invalid)?;
        let t = self.stock;
        let vendor = self.cash.at(offer.account as u32, 0);
        offer.stock = (0..t.n)
            .position(|j| t.at(j, 0) == vendor && t.at(j, 1) == resource)
            .ok_or(Fault::Missing)?;
        Ok(())
    }
    fn leisure(&self, c: &mut Call, t: &mut Offer) -> Check {
        let from = c.next()?;
        t.at = c.next()?;
        t.place = c.next()?;
        t.seats = c.next()?;
        t.guests = c.next()?;
        require(
            !self.offers[..self.n]
                .iter()
                .any(|o| o.kind == 2 && o.place == t.place && o.seats != t.seats),
            Fault::Conflict,
        )?;
        t.points = c.range(0, 1_000_000)?;
        require(
            c.next()? == self.id && c.next()? == self.currency,
            Fault::Denied,
        )?;
        require(
            from == self.at && t.at > from && t.guests & (1 << t.person) != 0,
            Fault::Denied,
        )?;
        require(
            c.next()?.checked_add(t.price) == Some(self.opening),
            Fault::Conflict,
        )?;
        require(
            c.next()?.checked_add(t.price) == Some(self.before),
            Fault::Conflict,
        )?;
        require(
            self.receipts.checked_add(u32::from(t.price != 0)) == Some(c.next()?),
            Fault::Conflict,
        )
    }
    fn offer(&mut self, c: &mut Call) -> Check<Offer> {
        let id = c.next()?;
        let kind = c.range(0, 2)?;
        let person = self.member(c.next()?)?;
        let (price, op, vendor) = (c.next()?, c.next()?, c.next()?);
        let (resource, qty, parts) = (c.next()?, c.next()?, c.table(4)?);
        let account = if price == 0 && vendor == NONE {
            KEYS
        } else {
            let a = find(self.cash, vendor).ok_or(Fault::Missing)?;
            require(self.cash.at(a, 1) != self.family, Fault::Missing)?;
            a as usize
        };
        if price > 0 {
            require(op != NONE && u64::from(op) < self.next, Fault::Conflict)?;
            require(
                !self.offers[..self.n].iter().any(|r| r.op == op),
                Fault::Duplicate,
            )?
        }
        let cap = find(self.auth, person as u32).map_or(PEOPLE, |j| j as usize);
        let mut row = Offer {
            id,
            kind,
            person,
            price,
            op,
            account,
            resource,
            qty,
            cap,
            at: self.at,
            ..Offer::default()
        };
        if kind == 2 {
            require(parts.n == 0 && qty == 0 && resource == NONE, Fault::Invalid)?;
            self.leisure(c, &mut row)?
        } else {
            self.register(&mut row, parts)?
        }
        Ok(row)
    }
    pub(super) fn catalog(&mut self, c: &mut Call) -> Check {
        for j in 0..self.auth.n {
            let p = self.auth.at(j, 0);
            self.member(p)?;
            require(find(self.auth, p) == Some(j), Fault::Duplicate)?
        }
        for i in 0..self.cash.n {
            let t = self.cash;
            require(
                find(t, t.at(i, 0)) == Some(i) && t.at(i, 3) <= t.at(i, 2),
                Fault::Conflict,
            )?
        }
        require(self.members < 1 << PEOPLE, Fault::Invalid)?;
        for i in 0..self.stock.n {
            let t = self.stock;
            require(
                !(0..i).any(|j| t.at(j, 1) == t.at(i, 1) && t.at(j, 4) != t.at(i, 4)),
                Fault::Conflict,
            )?;
            let key = |j| (t.at(j, 0), t.at(j, 1));
            require(
                !(0..i).any(|j| key(i) == key(j)) && t.at(i, 3) <= t.at(i, 2),
                Fault::Conflict,
            )?
        }
        let n = c.range(0, N as u32)?;
        for _ in 0..n {
            let a = self.offer(c)?;
            require(
                self.n == 0 || self.offers[self.n - 1].id < a.id,
                Fault::Invalid,
            )?;
            self.offers[self.n] = a;
            self.n += 1
        }
        Ok(())
    }
}
