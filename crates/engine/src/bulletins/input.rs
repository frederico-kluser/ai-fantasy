//! Validate links across the coordinator's receipts; no speaker is an input.
use super::*;
use crate::households::{Receipt, Service};

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(Error::Reference) }
}

fn position(day: &Day, actor: u32) -> Result<u32> {
    day.receipts
        .binary_search_by_key(&actor, |r| r.book.actor)
        .map(|i| i as u32 + 1)
        .map_err(|_| Error::Reference)
}

fn attach(day: &Day, n: RepairNotice, i: usize, s: Service) -> Result<[u32; 8]> {
    check(n.day == day.start && n.index == i as u32 + 1 && n.place == day.after.food.place)?;
    check(n.start >= day.start + 21600 && n.end <= day.start + 28800)?;
    check(n.start == s.started && u64::from(n.end) == s.workshop.closed_at)?;
    check(n.customer == s.customer.id && n.provider == s.provider.id)?;
    check(n.price > 0 && n.observed <= 10000 && n.expected <= 10000)?;
    Ok([
        position(day, n.customer)?,
        position(day, n.provider)?,
        n.start,
        n.end,
        n.price,
        n.observed,
        n.expected,
        n.index,
    ])
}

fn service_rows(market: &Market, day: &Day, notices: &[RepairNotice], p: &mut [u32]) -> Result<()> {
    check(notices.len() <= 2 && notices.len() == market.services.len())?;
    let mut money = day.receipts.iter().map(|r| r.cash).collect::<Vec<_>>();
    let mut workshop = day.after;
    for (i, (&n, &s)) in notices.iter().zip(&market.services).enumerate() {
        let line = attach(day, n, i, s)?;
        let buyer = line[0] as usize - 1;
        let seller = line[1] as usize - 1;
        check(money[buyer].checked_sub(n.price) == Some(s.customer.cash))?;
        check(money[seller].checked_add(n.price) == Some(s.provider.cash))?;
        check(workshop.revision.checked_add(1) == Some(s.workshop.revision))?;
        check(workshop.inputs.checked_sub(1) == Some(s.workshop.inputs))?;
        check(workshop.cash == s.workshop.cash && workshop.food == s.workshop.food)?;
        money[buyer] = s.customer.cash;
        money[seller] = s.provider.cash;
        workshop = s.workshop;
        let k = 6 + 8 * i;
        p[k..k + 8].copy_from_slice(&line);
    }
    check(workshop == market.schedule().station())?;
    check(
        money
            .into_iter()
            .eq(market.schedule().people().iter().map(|r| r.account.cash)),
    )
}

fn ledger(market: &Market, i: usize, r: &Receipt) -> Result<()> {
    let mut saved = r.quote.resident;
    let current = market.schedule().people()[i];
    let free = saved.calendar.free;
    saved.calendar.free.from = free.from.checked_add(DAY).ok_or(Error::Reference)?;
    saved.calendar.free.until = free.until.checked_add(DAY).ok_or(Error::Reference)?;
    saved.calendar.hunger = r.hunger;
    saved.account.cash = current.account.cash;
    check(saved == current)?;
    let mut book = r.book;
    for s in &market.services {
        if s.customer.id == book.actor {
            check(book.wear.is_some())?;
            book.wear = Some(s.wear);
        }
    }
    check(book == market.books()[i])
}

fn resident(market: &Market, day: &Day, i: usize, r: &Receipt) -> Result<[u32; ROW]> {
    ledger(market, i, r)?;
    let current = market.schedule().people()[i];
    let book = market.books()[i];
    let free = r.quote.resident.calendar.free;
    let [out, back] = market
        .schedule()
        .costs(current.place)
        .map_err(|_| Error::Reference)?;
    let ticket = r.quote.ticket;
    if let Some(t) = ticket {
        check(t.place == day.after.food.place && [t.outward, t.returning] == [out, back])?;
    }
    let seller = ticket.map(|t| position(day, t.seller)).transpose()?;
    let principal = book.debt.filter(|d| d.day == day.start);
    Ok([
        book.actor,
        current.place,
        out,
        back,
        free.from,
        free.until,
        ticket.map_or(0, |t| t.price),
        r.payment,
        seller.unwrap_or(0),
        r.delivered.into(),
        principal.map_or(0, |d| d.amount),
        r.quote.worked,
        book.wear.is_some().into(),
        current.account.cash,
    ])
}

pub(super) fn encode(
    market: &Market,
    day: &Day,
    service: Option<&[RepairNotice]>,
) -> Result<Vec<u32>> {
    check(day.start <= u32::MAX - DAY && day.start.is_multiple_of(DAY))?;
    check(market.schedule().clock().now == u64::from(day.start + DAY))?;
    day.audit().map_err(|_| Error::Reference)?;
    let notices = service.unwrap_or_default();
    let mut p = vec![0; HEAD];
    p[1..6].copy_from_slice(&[
        service.is_some().into(),
        day.start,
        day.after.food.place,
        day.posted,
        notices.len() as u32,
    ]);
    service_rows(market, day, notices, &mut p)?;
    for (i, r) in day.receipts.iter().enumerate() {
        p.extend(resident(market, day, i, r)?);
    }
    Ok(p)
}
