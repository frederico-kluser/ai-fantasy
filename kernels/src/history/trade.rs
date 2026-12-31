//! A sale, its later payment and consumption are separate atomic receipts.
use crate::rules::{Call, Check, Fault, require};

#[inline(always)]
fn read(c: &mut Call) -> Check<u64> {
    Ok(c.next()? as u64 | ((c.next()? as u64) << 32))
}

#[inline(always)]
fn split(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}

struct Transfer {
    revision: u32,
    place: u32,
    buyer: u32,
    price: u32,
    now: u64,
    due: u64,
}

impl Transfer {
    #[inline(always)]
    fn authorize(&self, c: &mut Call, mode: u32, closed: u64) -> Check {
        if mode == 2 {
            self.repay(c, closed)?;
        } else {
            self.sale(c, mode == 1)?;
        }
        // One exclusive sale or settlement per station and second.
        require(self.now > closed, Fault::Time)
    }

    #[inline(always)]
    fn sale(&self, c: &mut Call, credit: bool) -> Check {
        require(c.next()? == self.revision, Fault::Conflict)?;
        require(c.next()? == self.buyer, Fault::Conflict)?;
        require(c.range(0, 1)? == 1, Fault::Denied)?;
        require(c.next()? == self.buyer, Fault::Conflict)?;
        require(read(c)? == self.now, Fault::Time)?;
        require(c.next()? == self.place, Fault::Conflict)?;
        // NPC-02: seek food here. An intention to ask is not permission to sell.
        require(c.range(0, 4)? == 4, Fault::Denied)?;
        if credit {
            require(self.due > self.now, Fault::Time)
        } else {
            require(self.due == 0, Fault::Invalid)
        }
    }

    #[inline(always)]
    fn repay(&self, c: &mut Call, closed: u64) -> Check {
        require(c.next()? == self.place, Fault::Conflict)?;
        require(c.next()? == self.buyer, Fault::Conflict)?;
        let sold = read(c)?;
        let last = read(c)?;
        let debt = c.next()?;
        require(debt != 0, Fault::Duplicate)?;
        require(debt == self.price, Fault::Conflict)?;
        require(sold <= closed && sold < self.due, Fault::Time)?;
        require(sold <= last && last <= self.now, Fault::Time)
    }
}

#[inline(always)]
fn transfer(c: &mut Call, mode: u32) -> Check {
    let revision = c.next()?;
    let closed = read(c)?;
    let place = c.next()?;
    let stock = c.next()?;
    let inputs = c.next()?;
    let cash = c.next()?;
    let buyer = c.next()?;
    let balance = c.next()?;
    let event = read(c)?;
    let price = c.range(1, u32::MAX)?;
    let now = read(c)?;
    let due = read(c)?;
    let tx = Transfer {
        revision,
        place,
        buyer,
        price,
        now,
        due,
    };
    tx.authorize(c, mode, closed)?;
    let remaining = stock
        .checked_sub((mode != 2) as u32)
        .ok_or(Fault::Missing)?;
    let paid = if mode == 1 { 0 } else { price };
    let debit = balance.checked_sub(paid).ok_or(Fault::Funds)?;
    let credit = cash.checked_add(paid).ok_or(Fault::Range)?;
    let next = revision.checked_add(1).ok_or(Fault::Range)?;
    c.emit([mode, next])?;
    c.emit(split(now))?;
    c.emit([place, remaining, inputs, credit, buyer, debit])?;
    c.emit(split(event))?;
    c.put(price)?;
    c.emit(split(due))?;
    c.emit([paid, price - paid])
}

#[inline(always)]
fn consume(c: &mut Call) -> Check {
    let event = read(c)?;
    let owner = c.next()?;
    let last = read(c)?;
    require(c.range(0, 1)? == 1, Fault::Duplicate)?;
    require(c.next()? == owner, Fault::Denied)?;
    let now = read(c)?;
    require(now >= last, Fault::Time)?;
    let points = c.range(0, 10000)?;
    let remainder = c.range(0, 3599)?;
    require(points < 10000 || remainder == 0, Fault::Range)?;
    // The household profile grants 1,200 points per portion.
    let hunger = (points * 3600 + remainder).saturating_sub(1200 * 3600);
    c.put(3)?;
    c.emit(split(event))?;
    c.put(owner)?;
    c.emit(split(now))?;
    c.emit([0, hunger / 3600, hunger % 3600])
}

#[inline(always)]
pub(super) fn settle(c: &mut Call) -> Check {
    let mode = c.range(0, 3)?;
    if mode == 3 {
        consume(c)
    } else {
        transfer(c, mode)
    }
}
