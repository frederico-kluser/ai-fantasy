//! VIV-04. One private daily auction in two cuts. All references are 1-based
//! positions in a strictly increasing resident table. Zero means absent.
use crate::{Check, Fault, Page, require};

const N: u32 = 100;
const HEAD: u32 = 14;
const ROW: u32 = 15;
const HOUR: u32 = 3600;
const DAY: u32 = 86400;
const FULL: u32 = 10000 * HOUR;
const NONE: u32 = u32::MAX;

fn row(i: u32) -> u32 {
    HEAD + (i - 1) * ROW
}

fn add(p: &mut Page, k: u32, amount: u32) -> Check {
    let value = p.output(k).checked_add(amount).ok_or(Fault::Range)?;
    p.fill(k, value);
    Ok(())
}

// Operation, day origin, completed hours, station revision/place/stock,
// material cost per portion, cycle seconds, pricing mode, outcome and
// ticket position. Three trailing words are reserved.
fn header(p: &mut Page) -> Check {
    require(p.len() == HEAD + N * ROW, Fault::Invalid)?;
    require(p.get(1).is_multiple_of(DAY), Fault::Time)?;
    let end = p.get(1).checked_add(DAY).ok_or(Fault::Time)?;
    require((1..=3).contains(&p.get(2)), Fault::Time)?;
    require(p.get(4) > 0 && p.get(8) <= 1, Fault::Range)?;
    require((1..=16).contains(&p.get(6)), Fault::Range)?;
    require((60..=HOUR).contains(&p.get(7)), Fault::Range)?;
    require(p.get(9) <= 2 && p.get(10) <= N, Fault::Range)?;
    require((p.get(10) == 0) == (p.get(9) == 0), Fault::Conflict)?;
    for i in 11..HEAD {
        require(p.get(i) == 0, Fault::Invalid)?;
    }
    p.emit([p.get(0), p.get(1), end, p.get(3), p.get(4), p.get(5)])?;
    p.emit([0; 8])?;
    for i in 1..=N {
        let k = row(i);
        require(i == 1 || p.get(k - ROW) < p.get(k), Fault::Duplicate)?;
        p.emit([0; 15])?;
    }
    Ok(())
}

// FUT-09 in centicoins, with a 2500 bp learning rate. Only an entire
// confirmed payment is evidence. A blocked prepaid purchase teaches once.
fn learn(mean: u32, paid: u32) -> u32 {
    (mean as i32 + (100 * paid as i32 - mean as i32) / 4) as u32
}

fn reference(i: u32, other: u32) -> Check {
    require(other <= N && other != i, Fault::Conflict)
}

// Start after payroll. Old installments use the opening balance, never
// another account's receipts in the same clearing. Preserve the unpaid right.
fn installment(p: &mut Page, i: u32) -> Check {
    let k = row(i);
    let mut mean = p.get(k + 5);
    let debt = p.get(k + 6);
    let owner = p.get(k + 7);
    let price = p.get(k + 14);
    require((100..=1400).contains(&mean), Fault::Range)?;
    require(debt <= 4 && debt <= price && price <= 14, Fault::Range)?;
    reference(i, owner)?;
    require((debt == 0) == (owner == 0), Fault::Conflict)?;
    require((debt == 0) == (price == 0), Fault::Conflict)?;
    let paid = p.get(k + 2).min(debt.div_ceil(2));
    if paid > 0 {
        add(p, row(owner), paid)?;
        if paid == debt && p.get(8) == 1 {
            mean = learn(mean, price);
        }
    }
    add(p, k, p.get(k + 2) - paid)?;
    p.fill(k + 1, paid);
    p.fill(k + 2, debt - paid);
    p.fill(k + 3, if debt > paid { owner } else { 0 });
    p.fill(k + 14, mean);
    Ok(())
}

// Each paid producer receives the fresh lot in kind, keeps up to five
// portions including prior inventory, then shares with their own home.
fn allocate(p: &mut Page, i: u32) -> Check {
    let k = row(i);
    let stock = p.get(k + 3);
    let batch = p.get(k + 4);
    let held = p.get(k + 8);
    require((1..=N).contains(&p.get(k + 1)), Fault::Missing)?;
    require(stock <= 5 && batch <= 48, Fault::Range)?;
    require(p.get(k + 9) <= FULL, Fault::Range)?;
    require(p.get(k + 12) <= p.get(k + 13), Fault::Time)?;
    reference(i, held)?;
    require(held == 0 || p.get(k + 6) == 0, Fault::Conflict)?;
    let keep = batch.min(5 - stock);
    p.fill(k + 4, held);
    p.fill(k + 5, stock + keep);
    p.fill(k + 6, batch - keep);
    p.fill(k + 7, if keep == 0 { 0 } else { i });
    add(p, 6, batch)?;
    installment(p, i)
}

fn distribute(p: &mut Page, i: u32) {
    let k = row(i);
    let mut left = p.output(k + 6);
    for j in 1..=N {
        if left == 0 {
            break;
        }
        let to = row(j);
        if p.get(to + 1) != p.get(k + 1) || p.output(to + 7) != 0 {
            continue;
        }
        let amount = left.min(5 - p.output(to + 5));
        if amount > 0 {
            p.fill(to + 5, p.output(to + 5) + amount);
            p.fill(to + 7, i);
            left -= amount;
        }
    }
    p.fill(k + 6, left);
}

// One public counter in the forecourt. A round trip must fit between the
// end of work and the first meal, including the minute for the meal itself.
fn present(p: &Page, k: u32) -> bool {
    let meet = p.get(1) + 4 * HOUR;
    let early = (p.get(1) + p.get(2) * HOUR).max(p.get(k + 12));
    let late = (p.get(1) + 17280 - 60).min(p.get(k + 13));
    early <= meet && p.get(k + 10) <= meet - early && late > meet && p.get(k + 11) < late - meet
}

// Choose the largest reachable surplus from another home. Stable census
// order breaks ties. Each reservation immediately reduces the visible lot.
fn seller(p: &Page, k: u32) -> u32 {
    let mut best = 0;
    let mut most = 0;
    for i in 1..=N {
        let offer = row(i);
        let stock = p.output(offer + 6);
        if stock > most && p.get(offer + 1) != p.get(k + 1) && present(p, offer) {
            best = i;
            most = stock;
        }
    }
    best
}

// FUT-09. The posted quote and minimum follow material cost. A four-coin
// line is available for a single unsecured purchase backed by delivery.
fn pair(p: &mut Page, k: u32, owner: u32, hunger: u32) -> Check {
    let offer = row(owner);
    let stock = p.output(offer + 6);
    let ask = (p.get(6) + 2 + (stock == 1) as u32).min(14);
    let posted = p.output(7);
    let cash = p.output(k);
    let target = (p.output(k + 14) + hunger / 50).saturating_sub(p.get(k + 10));
    let learned = p.get(8) == 1;
    let limit = if learned {
        target.min(1400) / 100
    } else {
        posted
    };
    let bid = limit.min(cash.saturating_add(4));
    p.fill(k + 8, bid);
    p.fill(k + 9, ask);
    p.fill(k + 12, owner);
    if bid < ask || !learned && bid < posted {
        p.fill(k + 13, 5);
        return Ok(());
    }
    let price = if learned {
        ask + (bid - ask) / 2
    } else {
        posted
    };
    let deposit = if price <= cash {
        price
    } else {
        (price - 4.min(price)).max(cash / 2)
    };
    p.fill(offer + 6, stock - 1);
    p.fill(k + 10, price);
    p.fill(k + 11, deposit);
    p.fill(k + 13, 6);
    add(p, 8, 1)?;
    add(p, 9, deposit)
}

// Waiting claims have priority. A failed visit never consumes the held item.
fn visit(p: &mut Page, i: u32) -> Check {
    let k = row(i);
    let at = p.get(k + 9) + (4 - p.get(2)) * HOUR * 250;
    let hungry = (at.min(FULL) / HOUR) >= 1000;
    let code = if !present(p, k) {
        1
    } else if p.output(k + 4) > 0 {
        2
    } else if !hungry || p.output(k + 5) >= 5 {
        0
    } else if p.output(k + 2) > 0 {
        3
    } else {
        let owner = seller(p, k);
        if owner != 0 {
            return pair(p, k, owner, at.min(FULL) / HOUR);
        }
        4
    };
    p.fill(k + 13, code);
    Ok(())
}

fn reserve(p: &mut Page) -> Check {
    require(p.get(9) == 0, Fault::Invalid)?;
    for i in 1..=N {
        allocate(p, i)?;
    }
    for i in 1..=N {
        distribute(p, i);
    }
    let left = p.get(5).checked_sub(p.output(6)).ok_or(Fault::Missing)?;
    p.fill(5, left);
    p.fill(7, (4 + p.get(6)).min(14));
    if p.output(6) > 0 {
        p.fill(3, p.get(3).checked_add(1).ok_or(Fault::Range)?);
    }
    let offset = p.get(1) / DAY % N;
    for i in 0..N {
        visit(p, 1 + (i + offset) % N)?;
    }
    Ok(())
}

// Closing rows: actor, cash, principal, creditor, pending custody, pantry,
// perishable remainder, seller, price, deposit, hunger, wear, seconds
// worked, mean and the decision returned by reserve.
fn confirm(p: &Page, i: u32) -> Check {
    let k = row(i);
    let price = p.get(k + 8);
    let code = p.get(k + 14);
    reference(i, p.get(k + 3))?;
    reference(i, p.get(k + 4))?;
    reference(i, p.get(k + 7))?;
    require(p.get(k + 2) <= 4 && code <= 6, Fault::Range)?;
    require((p.get(k + 2) == 0) == (p.get(k + 3) == 0), Fault::Conflict)?;
    require(p.get(k + 2) == 0 || p.get(k + 4) == 0, Fault::Conflict)?;
    require(p.get(k + 5) <= 5 && p.get(k + 6) <= 48, Fault::Range)?;
    require(price <= 14 && p.get(k + 9) <= price, Fault::Range)?;
    require(price - p.get(k + 9) <= 4, Fault::Funds)?;
    require((code == 6) == (price > 0), Fault::Conflict)?;
    require((code >= 5) == (p.get(k + 7) > 0), Fault::Conflict)?;
    if code == 6 {
        require(p.get(k + 2) == 0 && p.get(k + 4) == 0, Fault::Conflict)?;
        require(p.get(k + 9) <= p.get(k + 1), Fault::Funds)?;
    }
    if code == 2 {
        require(p.get(k + 4) != 0, Fault::Missing)?;
    }
    require((100..=1400).contains(&p.get(k + 13)), Fault::Range)
}

// Only delivery can start a new debt. Payment may precede a blocked trip
// for cash sales. An outstanding pickup on a later day never pays again.
fn exchange(p: &mut Page, i: u32) -> Check {
    let k = row(i);
    let owner = p.get(k + 7);
    let price = p.get(k + 8);
    let down = p.get(k + 9);
    let blocked = i == p.get(10);
    let retry = p.get(k + 14) == 2;
    let mut mean = p.get(k + 13);
    if blocked {
        require(retry || price > 0, Fault::Missing)?;
    }
    let cancelled = blocked && (price > down || p.get(9) == 2);
    let paid = if cancelled { 0 } else { down };
    if price > 0 && (paid == price || !blocked) {
        add(p, row(owner), paid)?;
        if paid == price && p.get(8) == 1 {
            mean = learn(mean, price);
        }
    }
    let supplied = (retry || price > 0) && !blocked;
    let hold = if blocked && !cancelled && price > 0 {
        owner
    } else if supplied {
        0
    } else {
        p.get(k + 4)
    };
    add(p, k, p.get(k + 1) - paid)?;
    p.fill(k + 3, hold);
    p.fill(k + 4, paid);
    p.fill(k + 5, supplied as u32);
    p.fill(k + 6, mean);
    if cancelled && price > 0 {
        add(p, row(owner) + 7, 1)?;
    }
    Ok(())
}

fn claims(p: &mut Page, i: u32) -> Check {
    let k = row(i);
    let mut principal = p.get(k + 2);
    let mut lender = p.get(k + 3);
    if p.output(k + 5) != 0 && p.get(k + 8) > p.get(k + 9) {
        principal = p.get(k + 8) - p.get(k + 9);
        lender = p.get(k + 7);
    }
    p.fill(k + 1, principal);
    p.fill(k + 2, lender);
    if principal > 0 {
        add(p, row(lender) + 8, principal)?;
    }
    add(p, k + 7, p.get(k + 6))
}

fn wear(p: &mut Page, k: u32) -> Check {
    let old = p.get(k + 11);
    let seconds = p.get(k + 12);
    require(seconds <= p.get(2) * HOUR, Fault::Time)?;
    require(old <= FULL || old == NONE, Fault::Range)?;
    let worn = if old == NONE {
        NONE
    } else {
        (old + seconds * 2000).min(FULL)
    };
    p.fill(k + 9, worn);
    Ok(())
}

// Five 60-second meal windows at home. The last one ends at midnight.
// Threshold and relief apply at each completion, after the elapsed time.
fn meals(p: &mut Page, k: u32) -> Check {
    let mut hunger = p.get(k + 10);
    let mut at = p.get(2) * HOUR;
    let mut pantry = p.get(k + 5) + p.output(k + 5);
    let mut eaten = 0;
    let mut windows = 0;
    require(hunger <= FULL, Fault::Range)?;
    for n in 1..=5 {
        let end = n * (DAY / 5);
        hunger = (hunger + (end - at) * 250).min(FULL);
        at = end;
        if hunger >= 1000 * HOUR && pantry > 0 {
            hunger = hunger.saturating_sub(1200 * HOUR);
            pantry -= 1;
            eaten += 1;
            windows |= 1 << (n - 1);
        }
    }
    p.fill(k + 10, hunger);
    p.fill(k + 11, eaten);
    p.fill(k + 12, windows);
    p.fill(k + 13, pantry);
    Ok(())
}

fn close(p: &mut Page) -> Check {
    for i in 1..=N {
        confirm(p, i)?;
        let k = row(i);
        if p.get(k + 14) == 6 {
            add(p, row(p.get(k + 7)) + 14, 1)?;
        }
        exchange(p, i)?;
        claims(p, i)?;
        wear(p, row(i))?;
        meals(p, row(i))?;
    }
    for i in 1..=N {
        let k = row(i);
        let offered = p.output(k + 14) + p.get(k + 6);
        require(offered * p.get(7) <= p.get(k + 12), Fault::Missing)?;
        p.fill(k + 14, p.get(k));
        add(p, 6, p.output(k + 1))?;
        add(p, 7, p.output(k + 8))?;
        add(p, 8, p.output(k + 11))?;
        add(p, 9, p.output(k + 7))?;
        add(p, 10, p.output(k + 13))?;
        add(p, 11, (p.output(k + 3) != 0) as u32)?;
        add(p, 12, p.output(k + 5))?;
        add(p, 13, p.output(k + 4))?;
    }
    require(p.output(6) == p.output(7), Fault::Conflict)
}

pub fn run(p: &mut Page) -> Check {
    header(p)?;
    match p.get(0) {
        1 => reserve(p),
        2 => close(p),
        _ => Err(Fault::Unknown),
    }
}
