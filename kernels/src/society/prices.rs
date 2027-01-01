//! FUT-09. One private expectation per (account, product, market).
//! A matched offer is provisional. Only a confirmed pickup payment teaches a sale.
use crate::{Check, Fault, Page, require};

// HCS1 stores a 27-word private cut followed by a fixed command.
// 0..5 identity and rules, 5..11 belief, 11..16 last sale,
// 16..19 decision and limits, 19..27 agreed pickup terms.
const SIZE: u32 = 27;
const NOW: u32 = SIZE;
const TAG: u32 = NOW + 1;
const OFFER: u32 = TAG + 1;
const EXTRA: u32 = OFFER + 8;
const UNKNOWN: u32 = 0;
const ORIGIN: u32 = 1;
const ADVERTISED: u32 = 2;
const CLOSED: u32 = 3;
const NO_DEAL: u32 = 4;
const AGREED: u32 = 5;
const REALIZED: u32 = 6;
const WAIT: u32 = 7;

fn valid_price(value: u32) -> bool {
    (1..=14).contains(&value)
}

fn validate(p: &Page) -> Check {
    require(p.len() == EXTRA + 9, Fault::Invalid)?;
    require(p.get(1) != 0 && p.get(2) != 0, Fault::Invalid)?;
    require(p.get(3) <= 10000 && p.get(4) <= 1400, Fault::Range)?;
    let mean = p.get(6);
    require(mean == 0 || (100..=1400).contains(&mean), Fault::Range)?;
    require(p.get(7) <= 1400 && p.get(8) <= 10000, Fault::Range)?;
    require(p.get(9) <= p.get(5) && p.get(11) <= p.get(9), Fault::Time)?;
    require(p.get(16) <= WAIT, Fault::Invalid)?;
    require(p.get(17) <= 14 && p.get(18) <= 14, Fault::Range)
}

fn begin(p: &mut Page) -> Check {
    let now = p.get(NOW);
    let at = p.get(5);
    require(now > at, Fault::Time)?;
    for i in 0..16 {
        p.put(p.get(i))?;
    }
    p.emit([0; 11])?;
    p.fill(5, now);
    p.fill(8, p.get(8).saturating_sub(now - at));
    Ok(())
}

fn origin(p: &mut Page) -> Check {
    let low = p.get(OFFER);
    let high = p.get(OFFER + 1);
    require(p.get(5) == 0, Fault::Duplicate)?;
    require(low >= 100 && low <= high && high <= 1400, Fault::Range)?;
    p.fill(6, (high + low) / 2);
    p.fill(7, p.get(4).max((high - low).div_ceil(2)));
    p.fill(8, 5000);
    p.fill(16, ORIGIN);
    Ok(())
}

fn listing(p: &Page) -> Check {
    require(p.get(EXTRA) == p.get(1), Fault::Conflict)?;
    require(p.get(OFFER + 2) == p.get(2), Fault::Conflict)?;
    require(p.get(OFFER + 7) != p.get(0), Fault::Denied)?;
    require(p.get(OFFER) != 0 && p.get(OFFER + 1) != 0, Fault::Invalid)?;
    require(valid_price(p.get(OFFER + 3)), Fault::Range)?;
    require(p.get(OFFER + 4) < p.get(OFFER + 5), Fault::Time)
}

fn notice(p: &mut Page) {
    let price = p.get(OFFER + 3);
    if p.get(6) == 0 {
        p.fill(6, 100 * price);
        p.fill(7, p.get(4).max(100));
        p.fill(8, 2500);
    }
    p.fill(9, p.get(NOW));
    p.fill(10, price);
    p.fill(16, ADVERTISED);
}

fn mandate(p: &Page) -> Check<u32> {
    require(p.get(EXTRA + 1) == p.get(0), Fault::Denied)?;
    require(p.get(EXTRA + 5) <= 10000, Fault::Range)?;
    require(valid_price(p.get(EXTRA + 7)), Fault::Range)?;
    require(p.get(EXTRA + 8) <= 1, Fault::Invalid)?;
    let cash = p.get(EXTRA + 2);
    let frozen = p.get(EXTRA + 3);
    let available = cash.checked_sub(frozen).ok_or(Fault::Funds)?;
    Ok(available.min(p.get(EXTRA + 4)))
}

fn bid(p: &Page, available: u32) -> u32 {
    let mut limit = p.get(OFFER + 3);
    if p.get(EXTRA + 8) == 1 {
        let urgent = p.get(EXTRA + 5) / 50;
        let travel = p.get(EXTRA + 6);
        let cents = (p.get(6) + urgent).saturating_sub(travel);
        limit = cents.min(1400) / 100;
    }
    limit.min(available)
}

// One buyer and one seller. The market's lower midpoint applies to one pair.
// Priority for the actual portion and money stays with pickup's ledger.
fn pair(p: &mut Page, available: u32) -> Check {
    let stock = p.get(OFFER + 6);
    let advertised = p.get(OFFER + 3);
    let buy = bid(p, available);
    let sell = (p.get(EXTRA + 7) + u32::from(stock == 1)).min(14);
    p.fill(17, buy);
    p.fill(18, sell);
    let fixed = p.get(EXTRA + 8) == 0;
    if stock == 0 || buy < sell || (fixed && buy < advertised) {
        p.fill(7, (p.get(7) + 100).min(1400));
        p.fill(16, NO_DEAL);
        return Ok(());
    }
    let agreed = if fixed {
        advertised
    } else {
        sell + (buy - sell) / 2
    };
    let revision = p.get(OFFER + 1).checked_add(1).ok_or(Fault::Range)?;
    p.fill(16, AGREED);
    for i in 0..8 {
        p.fill(19 + i, p.get(OFFER + i));
    }
    p.fill(20, revision);
    p.fill(22, agreed);
    Ok(())
}

fn visit(p: &mut Page, advertised: bool) -> Check {
    listing(p)?;
    let mut available = 0;
    if !advertised {
        available = mandate(p)?;
    }
    let at = p.get(NOW);
    if at < p.get(OFFER + 4) || at >= p.get(OFFER + 5) {
        p.fill(16, CLOSED);
    } else if advertised {
        notice(p);
    } else if p.get(6) == 0 {
        p.fill(16, UNKNOWN);
    } else {
        return pair(p, available);
    }
    Ok(())
}

fn proof(p: &Page) -> Check {
    let at = p.get(NOW);
    require(
        p.get(EXTRA + 2) == at && p.get(EXTRA + 5) == at,
        Fault::Time,
    )?;
    require(p.get(16) == AGREED, Fault::Denied)?;
    require(p.get(EXTRA + 1) == p.get(0), Fault::Denied)?;
    require(
        p.get(EXTRA + 3) != 0 && p.get(EXTRA + 4) == 1,
        Fault::Denied,
    )?;
    require(p.get(EXTRA) != 0, Fault::Invalid)?;
    let held = p.get(EXTRA + 6);
    require(p.get(5) < held && held < at, Fault::Time)?;
    for i in 0..8 {
        require(p.get(19 + i) == p.get(OFFER + i), Fault::Conflict)?;
    }
    require(valid_price(p.get(22)), Fault::Range)
}

fn payment(p: &mut Page) -> Check {
    proof(p)?;
    let price = p.get(22);
    let old = p.get(6) as i32;
    // In centicoins the signed numerator has magnitude at most 14,000,000.
    let delta = (100 * price as i32 - old) * p.get(3) as i32 / 10000;
    p.fill(6, (old + delta) as u32);
    p.fill(7, p.get(4).max(p.get(7) / 2));
    p.fill(8, 10000);
    p.fill(9, p.get(NOW));
    p.fill(10, price);
    p.fill(11, p.get(NOW));
    p.fill(12, price);
    p.fill(13, p.get(EXTRA));
    p.fill(14, p.get(19));
    p.fill(15, p.get(20));
    p.fill(16, REALIZED);
    Ok(())
}

pub fn run(p: &mut Page) -> Check {
    validate(p)?;
    begin(p)?;
    match p.get(TAG) {
        1 => origin(p),
        2 => visit(p, true),
        3 => visit(p, false),
        4 => payment(p),
        5 => {
            p.fill(16, WAIT);
            Ok(())
        }
        _ => Err(Fault::Unknown),
    }
}
