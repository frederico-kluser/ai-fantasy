//! DIL-02. Time, local perception and authorship are checked before
//! changing any relationship. Revision and answer histories are immutable.
mod belief;
mod events;
mod promise;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
use belief::Dispute;
use promise::Promise;
const N: usize = 12;
const EVENTS: usize = 48;
const CLOSE: u32 = 8020;
const OPEN: u32 = 8021;
const MEDIATOR: u32 = 8022;
const ACCEPT: u32 = 8023;
const REFUSE: u32 = 8024;
const FORGIVE: u32 = 8025;
const RECEIPT: u32 = 8026;
struct Book {
    owner: u32,
    other: u32,
    since: u32,
    trust: i32,
    cut: u32,
    topics: List,
    links: List,
    reviews: List,
    witnesses: List,
    notices: List,
    hearings: List,
    accounts: List,
    lines: List,
    actor: u32,
    friend: u32,
    efforts: List,
    disputes: [Dispute; N],
    accepted: [Promise; N],
    used: usize,
    contact: u32,
    mediator: u32,
    mediated: u32,
}
fn find(t: List, key: u32) -> Option<usize> {
    (0..t.n).position(|i| t.at(i, 0) == key)
}
impl Book {
    #[inline(never)]
    fn execute(c: &mut Call) -> Check {
        let (owner, other, since) = (c.next()?, c.next()?, c.next()?);
        let (trust, cut) = (c.next()? as i32, c.next()?);
        require(
            owner != other && since <= cut && (-10000..=10000).contains(&trust),
            Fault::Invalid,
        )?;
        let mut s = Self {
            owner,
            other,
            since,
            trust,
            cut,
            topics: c.table(4)?,
            links: c.table(4)?,
            reviews: c.table(3)?,
            witnesses: c.table(3)?,
            notices: c.table(12)?,
            hearings: c.table(13)?,
            accounts: c.table(2)?,
            lines: c.table(7)?,
            actor: c.next()?,
            friend: c.next()?,
            efforts: c.table(6)?,
            disputes: [Dispute::empty(); N],
            accepted: [Promise::empty(); N],
            used: 0,
            contact: 0,
            mediator: NONE,
            mediated: NONE,
        };
        s.validate()?;
        s.replay()?;
        s.output(c)
    }
    fn validate(&self) -> Check {
        let (t, p) = (self.topics, self.links);
        require(t.n <= N as u32 && p.n <= N as u32, Fault::Capacity)?;
        require(
            self.reviews.n + self.hearings.n + self.notices.n <= EVENTS as u32,
            Fault::Capacity,
        )?;
        require(
            self.witnesses.n <= 32 && self.reviews.n <= 32,
            Fault::Capacity,
        )?;
        for i in 0..t.n {
            require(t.at(i, 0) > 0 && t.at(i, 1) > 0, Fault::Invalid)?;
            require(find(t, t.at(i, 0)) == Some(i as usize), Fault::Invalid)?
        }
        for i in 0..p.n {
            let key = |j| (p.at(j, 1), p.at(j, 2));
            let prop = p.at(i, 3);
            require(
                p.at(i, 0) > 0 && find(p, p.at(i, 0)) == Some(i as usize),
                Fault::Invalid,
            )?;
            require(!(0..i).any(|j| key(i) == key(j)), Fault::Invalid)?;
            require(prop == NONE || find(t, prop).is_some(), Fault::Invalid)?
        }
        Ok(())
    }
    fn efforts(&self, c: &mut Call) -> Check {
        let t = self.efforts;
        let belongs = self.actor == self.owner && self.friend == self.other;
        let visible = |i| belongs && self.since <= t.at(i, 1) && t.at(i, 1) <= self.cut;
        c.put((0..t.n).filter(|&i| visible(i)).count() as u32)?;
        for i in (0..t.n).filter(|&i| visible(i)) {
            c.emit([t.at(i, 0), t.at(i, 1)])?;
            let seen = t.at(i, 3) != NONE && t.at(i, 3) <= self.cut;
            if seen {
                c.emit([t.at(i, 2), t.at(i, 3)])?
            } else {
                c.emit([NONE, NONE])?
            }
            if seen && t.at(i, 5) != NONE && t.at(i, 5) <= self.cut {
                c.emit([t.at(i, 4), t.at(i, 5)])?
            } else {
                c.emit([0, NONE])?
            }
        }
        Ok(())
    }
    fn output(&self, c: &mut Call) -> Check {
        let active = self.disputes.iter().filter(|d| d.active(self.cut)).count() as i32;
        let reputation = (-active * 1000).max(-10000);
        let options = match self.contact {
            0 => 3,
            2 if self.mediated != NONE => 5,
            _ => 1,
        };
        c.emit([
            self.owner,
            self.other,
            self.cut,
            self.contact,
            self.trust as u32,
            reputation as u32,
            u32::from(active > 0),
            self.mediator,
            self.mediated,
            options,
        ])?;
        self.disputes(c)?;
        c.put(self.used as u32)?;
        for promise in &self.accepted[..self.used] {
            c.emit(promise.0)?
        }
        self.efforts(c)
    }
}
fn consent(c: &mut Call) -> Check {
    let (a, b, t, left) = (c.next()?, c.next()?, c.next()?, c.range(0, 2)?);
    let (x, y, u, right) = (c.next()?, c.next()?, c.next()?, c.range(0, 2)?);
    c.put(u32::from(
        a == y && b == x && t == u && left == 0 && right == 0,
    ))
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Relationship => Book::execute(c),
        Rule::Consent => consent(c),
        _ => Err(Fault::Unknown),
    }
}
