//! ECO-04. Admission happens before duplicate elimination, so a forged
//! offer cannot suppress a genuine one. Only the last crossing sets price.
mod access;
mod clearing;
mod ledger;
use crate::draws::Key;
use crate::rules::{Call, Check, Fault, List, NONE, Rule, require};
const CAP: usize = 16;
const ASSETS: usize = 20;
const ACCOUNTS: usize = 24;
struct Terms {
    round: u32,
    place: u32,
    open: u32,
    at: u32,
    grain: u32,
    currency: u32,
    kg: u32,
    advertised: u32,
    pricing: u32,
    key: Key,
    visible: u32,
}

impl Terms {
    fn read(c: &mut Call) -> Check<Self> {
        let (round, place, open, at) = (c.next()?, c.next()?, c.next()?, c.next()?);
        let (grain, currency, kg) = (c.next()?, c.next()?, c.next()?);
        require(open < at && currency != grain && kg > 0, Fault::Invalid)?;
        let (advertised, pricing) = (c.next()?, c.next()?);
        require(
            (1..=14).contains(&advertised) && pricing < 3,
            Fault::Invalid,
        )?;
        let key = Key(c.next()?, c.next()?);
        let visible = c.next()? & c.next()?;
        Ok(Self {
            round,
            place,
            open,
            at,
            grain,
            currency,
            kg,
            advertised,
            pricing,
            key,
            visible,
        })
    }
}

struct Auction {
    terms: Terms,
    next: u32,
    operation: u64,
    accounts: List,
    lots: List,
    orders: List,
    owner: [u32; ASSETS],
    money: [[u32; 4]; ACCOUNTS],
    reason: [u32; CAP],
    held: u32,
    holds: [[u32; 7]; CAP],
    reservations: usize,
    receipt: [usize; CAP],
    order: [u32; CAP],
    ranks: [u32; CAP],
    draws: [[u32; 4]; CAP],
    draw_count: usize,
    matches: [[u32; 2]; CAP / 2],
    count: usize,
    price: u32,
    trades: [[u32; 6]; CAP / 2],
}
impl Auction {
    fn execute(c: &mut Call) -> Check {
        let terms = Terms::read(c)?;
        let (latest, clock, next) = (c.next()?, c.next()?, c.next()?);
        let mut operation = 1 + u64::from(c.next()?);
        let pending = c.table(2)?;
        let (accounts, lots, orders) = (c.table(8)?, c.table(11)?, c.table(9)?);
        require(
            orders.n <= CAP as u32 && accounts.n <= ACCOUNTS as u32 && lots.n <= ASSETS as u32,
            Fault::Capacity,
        )?;
        let order = access::order(orders)?;
        require(latest.max(clock) <= terms.open, Fault::Time)?;
        for j in 0..pending.n {
            require(pending.at(j, 0) > terms.at, Fault::Budget)?;
            operation = operation.max(1 + u64::from(pending.at(j, 1)))
        }
        let mut a = Self {
            terms,
            next,
            operation,
            accounts,
            lots,
            orders,
            owner: [0; ASSETS],
            money: [[0; 4]; ACCOUNTS],
            reason: [NONE; CAP],
            held: 0,
            holds: [[0; 7]; CAP],
            reservations: 0,
            receipt: [0; CAP],
            order,
            ranks: [0; CAP],
            draws: [[0; 4]; CAP],
            draw_count: 0,
            matches: [[0; 2]; CAP / 2],
            count: 0,
            price: NONE,
            trades: [[0; 6]; CAP / 2],
        };
        a.reconcile(true)?;
        a.run(c)
    }
    fn get(&self, i: u32, k: u32) -> u32 {
        self.orders.at(i, k)
    }
    fn account(&self, i: u32) -> Check<usize> {
        find(self.accounts, self.get(i, 3))
            .map(|j| j as usize)
            .ok_or(Fault::Missing)
    }
    fn run(&mut self, c: &mut Call) -> Check {
        self.filter()?;
        self.admit()?;
        self.authorize()?;
        self.settle()?;
        self.reconcile(false)?;
        self.publish(c)
    }
}
fn find(t: List, id: u32) -> Option<u32> {
    (0..t.n).find(|&i| t.at(i, 0) == id)
}
fn visible(mask: u32, id: u32) -> bool {
    id < 32 && mask & (1 << id) != 0
}
fn quote(c: &mut Call) -> Check {
    let id = c.next()?;
    let allowed = c.next()? & c.next()?;
    require(visible(allowed, id), Fault::Denied)?;
    let (at, place, grain, kg, currency) = (
        c.next()?,
        c.next()?,
        c.next()?,
        c.range(1, NONE)?,
        c.next()?,
    );
    let (advertised, realized, volume) = (c.range(1, 14)?, c.next()?, c.range(0, 150)?);
    require(currency != grain, Fault::Invalid)?;
    require((volume == 0) == (realized == NONE), Fault::Conflict)?;
    require(
        realized == NONE || (1..=14).contains(&realized),
        Fault::Range,
    )?;
    c.emit([at, place, grain, kg, currency, advertised, realized, volume])
}
pub(crate) fn apply(code: Rule, c: &mut Call) -> Check {
    match code {
        Rule::Auction => Auction::execute(c),
        Rule::Quote => quote(c),
        _ => Err(Fault::Unknown),
    }
}
