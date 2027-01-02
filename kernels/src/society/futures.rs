//! FUT-16. One private history per resident, with independent Philox addresses.
//! The household pantry is separate from the merchant's financed stock.
use crate::draws::{Key, philox};
use crate::{Check, Fault, Page, require};

const HEAD: u32 = 20;
const SIZE: u32 = 25;
const ANA: u32 = 7;
const BOSS: u32 = 8;
const SHOP: u32 = 9;
const LIMIT: u32 = 30;
const SALE: u32 = HEAD + SIZE;
const ARRIVAL: u32 = 15 * 86400 + 408;

impl Page {
    fn input(&self, i: u32) -> Check<u32> {
        require(i < self.len() && i < 1517, Fault::Invalid)?;
        Ok(self.get(i))
    }
}

fn opening(seed: u32, policy: u32) -> Check<[u32; 6]> {
    let [a, b, c, d] = philox([5, ANA, 16, 0], Key(seed, 0));
    let (kept, hearing) = match policy {
        0 => (0, 1),
        1 => (1, 1),
        2 => (a & 1, b & 1),
        _ => return Err(Fault::Unknown),
    };
    Ok([kept, hearing, a, b, c, d])
}

fn agreement(p: &Page) -> Check {
    let [kept, report, ..] = opening(p.input(1)?, p.input(7)?)?;
    require(
        p.input(8)? == kept && p.input(9)? == report,
        Fault::Conflict,
    )?;
    let wage = p.input(19)?;
    let debt = p.input(13)?;
    require(wage <= kept * 5 && debt <= 5, Fault::Conflict)?;
    require(
        p.input(10)? == wage + debt && p.input(11)? == 15 - debt,
        Fault::Conflict,
    )?;
    require(
        p.input(12)? == 5 - wage && p.input(15)? == 5,
        Fault::Conflict,
    )?;
    require(
        p.input(14)? <= 1 && p.input(18)? <= p.input(2)?,
        Fault::Range,
    )?;
    require((p.input(16)? as i32).unsigned_abs() <= 10000, Fault::Range)
}

struct Household {
    hunger: u32,
    remainder: u32,
    pantry: u32,
    made: u32,
    eaten: u32,
    anger: u32,
}

fn initial(p: &Page, actor: u32) -> Check<Household> {
    let [a, b, ..] = philox([0, actor, 16, 1], Key(p.input(1)?, 0));
    let (hunger, remainder) = if actor == ANA {
        (0, 17)
    } else {
        (3000 + (a & 4095), b % 3600)
    };
    Ok(Household {
        hunger,
        remainder,
        pantry: 1,
        made: 0,
        eaten: 0,
        anger: 0,
    })
}

fn resume(p: &Page, actor: u32, start: u32) -> Check<Household> {
    if start == 0 {
        return initial(p, actor);
    }
    require(
        p.input(HEAD)? == start && p.input(HEAD + 1)? == actor,
        Fault::Conflict,
    )?;
    let household = Household {
        hunger: p.input(HEAD + 4)?,
        remainder: p.input(HEAD + 5)?,
        pantry: p.input(HEAD + 6)?,
        made: p.input(HEAD + 7)?,
        eaten: p.input(HEAD + 8)?,
        anger: p.input(HEAD + 11)?,
    };
    require(
        household.hunger <= 10000 && household.remainder < 3600 && household.anger <= 10000,
        Fault::Range,
    )?;
    require(
        household.made <= start && household.eaten <= start,
        Fault::Conflict,
    )?;
    require(
        household.pantry as u64 + household.eaten as u64 == 1 + household.made as u64,
        Fault::Conflict,
    )?;
    Ok(household)
}

struct Visit {
    actor: u32,
    day: u32,
    stall: u32,
    crowd: u32,
    draw: u32,
    next: u32,
}

fn visit(p: &Page, actor: u32, day: u32) -> Check<Visit> {
    let key = Key(p.input(1)?, 0);
    let draw = philox([day, actor, 16, 1], key)[0];
    let next = philox([day + 1, actor, 16, 1], key)[0];
    let mask = if p.input(3)? == 1 { 0 } else { 7 };
    let stall = actor & mask;
    let mut crowd = 0;
    let n = p.input(2)?;
    require(n <= 300, Fault::Capacity)?;
    for other in 0..n {
        crowd += ((other & mask) == stall) as u32;
    }
    Ok(Visit {
        actor,
        day,
        stall,
        crowd,
        draw,
        next,
    })
}

// One private opportunity each day. Effort and the queue affect the
// minimum deficit that warrants consuming a portion instead of waiting.
fn meal(h: &mut Household, v: &Visit) -> Check<(u32, u32)> {
    let yield_today = (v.draw & 7 != 0) as u32;
    h.pantry = h.pantry.checked_add(yield_today).ok_or(Fault::Range)?;
    h.made = h.made.checked_add(yield_today).ok_or(Fault::Range)?;
    let effort = 16 + v.crowd + h.anger / 10;
    h.hunger = h.hunger.saturating_add(1200).min(10000);
    if h.hunger <= 8000 + effort {
        return Ok((0, 0));
    }
    if h.pantry == 0 {
        return Ok((2, effort));
    }
    h.pantry -= 1;
    h.eaten = h.eaten.checked_add(1).ok_or(Fault::Range)?;
    h.hunger -= 1200;
    Ok((1, effort + 60))
}

fn balances(p: &mut Page, v: &Visit) -> Check {
    let settled = v.day >= 6;
    let principal = if settled {
        p.input(13)?
    } else {
        5 * (v.day >= 3) as u32
    };
    let purchased = p.input(0)? == 2;
    let cash = match v.actor {
        ANA if purchased => p.input(SALE + 3)?,
        SHOP if purchased => p.input(SALE + 4)?,
        ANA if v.day == 5 => 5u32.checked_add(p.input(19)?).ok_or(Fault::Range)?,
        BOSS if v.day == 5 => 5u32.checked_sub(p.input(19)?).ok_or(Fault::Range)?,
        ANA if settled => p.input(10)?,
        SHOP if settled => p.input(11)?,
        BOSS if settled => p.input(12)?,
        ANA | BOSS => 5,
        SHOP => 10,
        _ => 0,
    };
    let debt = principal * (v.actor == ANA) as u32;
    let right = principal * (v.actor == SHOP) as u32;
    let employed = (v.actor == ANA && (v.day < 5 || p.input(8)? == 1)) as u32;
    p.emit([cash, debt, right, employed])
}

fn feelings(p: &Page, v: &Visit, h: &mut Household) -> Check {
    h.anger = h.anger.saturating_sub(100);
    let lost = p.input(8)? == 0;
    if v.actor == ANA && lost && v.day == 5 {
        h.anger = 2200;
    }
    if v.actor == SHOP && lost && v.day == 6 && p.input(9)? == 1 {
        h.anger = 1200;
    }
    if v.actor == ANA && v.day == 15 && p.input(14)? == 1 {
        h.anger = h.anger.saturating_add(900).min(10000);
    }
    Ok(())
}

fn terms(p: &mut Page, v: &Visit) -> Check {
    let heard = (v.actor == SHOP && v.day >= 6 && p.input(9)? == 1) as u32;
    let merchant = v.actor == SHOP && v.day >= 15;
    let private = if merchant { p.input(16)? } else { 0 };
    p.emit([heard, private])?;
    if merchant || (v.actor == ANA && v.day >= 15) {
        p.emit([p.input(14)?, p.input(15)?, p.input(17)?, p.input(18)?])
    } else {
        p.emit([0; 4])
    }
}

fn record(p: &mut Page, h: &mut Household, v: &Visit) -> Check {
    feelings(p, v, h)?;
    let (intent, seconds) = meal(h, v)?;
    p.emit([
        v.day,
        v.actor,
        v.stall,
        v.crowd,
        h.hunger,
        h.remainder,
        h.pantry,
        h.made,
        h.eaten,
        intent,
        seconds,
        h.anger,
    ])?;
    balances(p, v)?;
    terms(p, v)?;
    require(v.day <= LIMIT, Fault::Time)?;
    p.emit([(v.day + 1) * 86400 + 322, v.draw, v.next])
}

// A paid external portion is disjoint from the household pantry. Bind the
// final ledger to the market and the buyer's actual day-fifteen deficit.
fn settled(p: &Page, actor: u32, h: &mut Household) -> Check {
    require(p.input(5)? == 15 && p.input(6)? == LIMIT, Fault::Time)?;
    require(p.input(7)? == 1 && p.input(8)? == 1, Fault::Conflict)?;
    require(
        p.input(SALE)? == ANA && p.input(SALE + 1)? == SHOP,
        Fault::Conflict,
    )?;
    let price = p.input(SALE + 2)?;
    let buyer = p.input(10)?.checked_sub(price).ok_or(Fault::Conflict)?;
    let seller = p.input(11)?.checked_add(price).ok_or(Fault::Range)?;
    require(price > 0 && buyer == p.input(SALE + 3)?, Fault::Conflict)?;
    require(seller == p.input(SALE + 4)?, Fault::Conflict)?;
    let at = p.input(SALE + 8)?;
    require(at == ARRIVAL + 1 || at == ARRIVAL + 3, Fault::Time)?;
    require(p.input(SALE + 7)? == 1, Fault::Conflict)?;
    if actor == ANA {
        require(p.input(HEAD + 12)? == p.input(10)?, Fault::Conflict)?;
        require(h.remainder == p.input(SALE + 6)?, Fault::Conflict)?;
        let after = p.input(SALE + 5)?;
        require(h.hunger.saturating_sub(1200) == after, Fault::Conflict)?;
        h.hunger = after;
    }
    if actor == SHOP {
        require(p.input(HEAD + 12)? == p.input(11)?, Fault::Conflict)?;
    }
    Ok(())
}

// Only an accepted arrival at a seller-locked counter can produce this retry.
// Delegation has confirmed the first review after the restriction ended.
fn reconsider(p: &mut Page) -> Check {
    require(p.input(1)? == ANA && p.input(2)? == SHOP, Fault::Conflict)?;
    require(p.input(3)? == 1 && p.input(4)? == 15030, Fault::Conflict)?;
    let operation = p.input(5)?;
    require(
        operation == 15040 && p.input(6)? == ARRIVAL,
        Fault::Conflict,
    )?;
    let review = p.input(7)?;
    require(review == ARRIVAL + 1 && review == p.input(8)?, Fault::Time)?;
    let finding = p.input(9)?;
    let stage = p.input(10)?;
    let due = p.input(11)?;
    if finding == 1 {
        require(stage == 1 && due == 0, Fault::Conflict)?;
        return p.emit([0; 5]);
    }
    require(finding == 2 && stage == 2, Fault::Conflict)?;
    require(due == review + 1, Fault::Time)?;
    p.emit([operation + 2, operation + 3, p.input(3)?, due, due + 1])
}

fn days(p: &mut Page) -> Check {
    let n = p.input(2)?;
    let actor = p.input(4)?;
    let start = p.input(5)?;
    let end = p.input(6)?;
    require(
        (10..=300).contains(&n) && actor < n && p.input(3)? <= 1,
        Fault::Range,
    )?;
    require(start < end && end <= LIMIT, Fault::Time)?;
    let purchased = p.input(0)? == 2;
    let words = HEAD + SIZE * (start != 0) as u32 + 9 * purchased as u32;
    require(p.len() == words, Fault::Invalid)?;
    if end > 4 {
        agreement(p)?;
    }
    let mut household = resume(p, actor, start)?;
    if purchased {
        settled(p, actor, &mut household)?;
    }
    for day in start + 1..=end {
        let v = visit(p, actor, day)?;
        record(p, &mut household, &v)?;
    }
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    match p.input(0)? {
        0 if p.len() == 3 => p.emit(opening(p.input(1)?, p.input(2)?)?),
        1 | 2 => days(p),
        3 if p.len() == 12 => reconsider(p),
        _ => Err(Fault::Invalid),
    }
}
