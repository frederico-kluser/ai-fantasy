//! Check identities and conservation on received movements. No rank,
//! price expectation, need growth or employment decision runs here.
use super::*;

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(BAD) }
}

fn sum(values: impl Iterator<Item = u32>) -> u64 {
    values.map(u64::from).sum()
}

fn source(quotes: &[Quote], id: u32) -> Result<Quote> {
    quotes
        .iter()
        .find(|q| q.opening.actor == id)
        .copied()
        .ok_or(BAD)
}

fn links(q: Quote, quotes: &[Quote]) -> Result<()> {
    if let Some(id) = q.donor {
        let donor = source(quotes, id)?;
        check(donor.produced > 0 && donor.resident.home == q.resident.home)?;
    }
    if let Some(id) = q.merchant {
        let seller = source(quotes, id)?;
        check(seller.produced > 0 && seller.resident.home != q.resident.home)?;
    }
    let actor = q.opening.actor;
    let shared = sum(quotes
        .iter()
        .filter(|t| t.donor == Some(actor))
        .map(|t| t.pantry - t.opening.food));
    let locked = quotes
        .iter()
        .filter(|t| t.merchant == Some(actor) && t.decision == Decision::Reserved)
        .count() as u64;
    check(shared + locked + u64::from(q.surplus) == u64::from(q.produced))?;
    let repaid = sum(quotes
        .iter()
        .filter(|t| t.opening.debt.is_some_and(|d| d.creditor == actor))
        .map(|t| t.installment));
    check(
        u64::from(q.cash) + u64::from(q.installment) == u64::from(q.resident.account.cash) + repaid,
    )
}

fn agreement(q: Quote, posted: u32, learned: bool) -> Result<()> {
    check(q.bid <= 14 && q.ask <= 14)?;
    check(q.ticket.is_some() == matches!(q.decision, Decision::Reserved | Decision::Retry))?;
    let Some(t) = q.ticket else { return Ok(()) };
    check(t.buyer == q.opening.actor && t.price <= 14)?;
    if q.decision == Decision::Retry {
        return check(
            q.opening.custody.map(|c| c.seller) == Some(t.seller)
                && t.reserved == 0
                && t.price == 0,
        );
    }
    check(q.merchant == Some(t.seller))?;
    check(q.unpaid().is_none() && q.opening.custody.is_none())?;
    check(q.ask > 0 && q.ask <= t.price && t.price <= q.bid)?;
    check(t.reserved <= t.price && t.reserved <= q.cash)?;
    check(t.reserved == t.price || q.cash < t.price)?;
    if learned {
        check((2 * t.price..=2 * t.price + 1).contains(&(q.bid + q.ask)))
    } else {
        check(t.price == posted && q.bid == posted)
    }
}

impl Pending {
    pub(super) fn audit(&self, produced: u32) -> Result<()> {
        let quotes = &self.quotes;
        check(
            quotes.len() == 100
                && quotes
                    .windows(2)
                    .all(|w| w[0].opening.actor < w[1].opening.actor),
        )?;
        check(sum(quotes.iter().map(|q| q.produced)) == u64::from(produced))?;
        check(
            quotes
                .iter()
                .filter(|q| q.decision == Decision::Reserved)
                .count()
                == self.lots as usize,
        )?;
        check(
            sum(quotes.iter().filter_map(|q| q.ticket.map(|t| t.reserved)))
                == u64::from(self.reserved),
        )?;
        for &q in quotes {
            links(q, quotes)?;
            agreement(q, self.posted, self.terms.learned)?;
        }
        Ok(())
    }
}

fn accounts(r: &Receipt, all: &[Receipt]) -> Result<()> {
    let actor = r.book.actor;
    let sales = all.iter().filter(|x| x.quote.merchant == Some(actor));
    let money = sum(sales.clone().map(|x| x.payment));
    check(u64::from(r.cash) + u64::from(r.payment) == u64::from(r.quote.cash) + money)?;
    let returned = sales
        .filter(|x| x.quote.decision == Decision::Reserved && !x.delivered && x.payment == 0)
        .count();
    check(r.lost as usize == r.quote.surplus as usize + returned)?;
    let debtors = all
        .iter()
        .filter_map(|x| x.book.debt)
        .filter(|d| d.creditor == actor);
    check(sum(debtors.map(|d| d.amount)) == u64::from(r.book.rights))
}

impl Day {
    pub(crate) fn totals(&self) -> [u64; 8] {
        let r = &self.receipts;
        [
            sum(r.iter().filter_map(|x| x.book.debt.map(|d| d.amount))),
            sum(r.iter().map(|x| x.book.rights)),
            sum(r.iter().map(|x| x.meals.count_ones())),
            sum(r.iter().map(|x| x.lost)),
            sum(r.iter().map(|x| x.book.food)),
            r.iter().filter(|x| x.book.custody.is_some()).count() as u64,
            r.iter().filter(|x| x.delivered).count() as u64,
            sum(r.iter().map(|x| x.payment)),
        ]
    }

    /// Reconcile the daily books, including the opening and closing payroll.
    /// This independent arithmetic check does not verify the origin of a file.
    ///
    /// # Errors
    /// Returns a malformed receipt error if any conservation equation fails.
    pub fn audit(&self) -> Result<()> {
        self.verify_quotes()?;
        self.verify_payroll()?;
        let first = self.work.first().ok_or(BAD)?;
        check(
            first.before == self.before
                && first.decisions.len() == 100
                && self.receipts.len() == 100,
        )?;
        let payroll = self.work.iter().filter_map(|w| w.production);
        let out = sum(payroll.clone().map(|p| p.produced));
        check(
            sum(payroll.clone().map(|p| p.consumed)) + u64::from(self.after.inputs)
                == u64::from(self.before.inputs),
        )?;
        check(
            sum(payroll.map(|p| p.paid)) + u64::from(self.after.cash)
                == u64::from(self.before.cash),
        )?;
        let r = &self.receipts;
        let money = sum(first.decisions.iter().map(|x| x.before.account.cash))
            + u64::from(self.before.cash);
        check(sum(r.iter().map(|x| x.cash)) + u64::from(self.after.cash) == money)?;
        let initial = sum(r.iter().map(|x| x.quote.opening.food))
            + u64::from(self.before.food.portions)
            + r.iter()
                .filter(|x| x.quote.opening.custody.is_some())
                .count() as u64;
        let [debt, rights, meals, lost, food, held, ..] = self.totals();
        check(initial + out == meals + lost + food + held + u64::from(self.after.food.portions))?;
        check(debt == rights)?;
        for record in r {
            accounts(record, r)?;
        }
        Ok(())
    }
}

fn obligations(r: &Receipt, all: &[Receipt]) -> Result<()> {
    let q = r.quote;
    let actor = q.opening.actor;
    check(r.book.actor == actor && q.resident.account.id == actor)?;
    let previous = all
        .iter()
        .filter_map(|x| x.quote.opening.debt)
        .filter(|d| d.creditor == actor);
    check(sum(previous.map(|d| d.amount)) == u64::from(q.opening.rights))?;
    check(q.installment <= q.opening.debt.map_or(0, |d| d.amount))?;
    if let Some(t) = q.ticket.filter(|t| r.delivered && t.price > r.payment) {
        let bill = Debt {
            day: t.day,
            price: t.price,
            creditor: t.seller,
            amount: t.price - r.payment,
        };
        check(r.book.debt == Some(bill) && q.unpaid().is_none())
    } else {
        check(r.book.debt == q.unpaid())
    }
}

impl Day {
    fn verify_quotes(&self) -> Result<()> {
        check(self.receipts.len() == 100 && (1..=14).contains(&self.posted))?;
        if let Response::Blocked(t) | Response::Disputed(t) = self.response {
            check(
                wire::legal(self.response)
                    && self.receipts.iter().any(|r| r.quote.ticket == Some(t)),
            )?;
        }
        let quotes = self.receipts.iter().map(|r| r.quote).collect::<Vec<_>>();
        let held = quotes
            .iter()
            .filter_map(|q| q.ticket)
            .filter(|t| t.price > 0);
        check(held.clone().count() == self.lots as usize)?;
        check(sum(held.map(|t| t.reserved)) == u64::from(self.reserved))?;
        check(
            quotes
                .windows(2)
                .all(|w| w[0].opening.actor < w[1].opening.actor),
        )?;
        check(quotes.iter().all(|q| q.pantry >= q.opening.food))?;
        for r in &self.receipts {
            verify_needs(r)?;
            links(r.quote, &quotes)?;
            agreement(r.quote, self.posted, self.terms.learned)?;
            obligations(r, &self.receipts)?;
            self.verify_ticket(r)?;
            check(
                r.meals < 32
                    && r.quote.pantry.checked_add(r.delivered.into())
                        == r.book.food.checked_add(r.meals.count_ones()),
            )?;
        }
        Ok(())
    }
}

impl Day {
    fn verify_ticket(&self, r: &Receipt) -> Result<()> {
        let Some(t) = r.quote.ticket else {
            return check(!r.delivered && r.payment == 0);
        };
        check(t.day == self.start && t.place == self.before.food.place)?;
        let held = self.response == Response::Blocked(t);
        let disputed = self.response == Response::Disputed(t);
        check(r.delivered == (!held && !disputed))?;
        if disputed || held && t.price > t.reserved {
            return check(r.payment == 0 && r.book.custody.is_none());
        }
        check(r.payment == t.reserved)?;
        if held && t.price > 0 {
            return check(
                r.book.custody
                    == Some(Custody {
                        day: self.start,
                        seller: t.seller,
                        price: t.price,
                    }),
            );
        }
        check(r.book.custody == r.quote.opening.custody.filter(|_| held))
    }

    fn verify_payroll(&self) -> Result<()> {
        check((1..=3).contains(&self.terms.hours) && self.work.len() == self.terms.hours as usize)?;
        for (i, report) in self.work.iter().enumerate() {
            check(report.offer.day == self.start && report.offer.index as usize == i)?;
            check(report.offer.call_after == self.terms.calls[i])?;
            match (report.production, report.grant) {
                (None, None) => {}
                (Some(pay), Some(grant)) => {
                    check(grant.granted && grant.event.id == pay.event)?;
                    check(grant.event.actor == pay.worker.id && pay.produced == self.terms.cycles)?;
                    check(
                        grant.event.due.checked_sub(grant.event.start)
                            == Some(u64::from(pay.seconds)),
                    )?;
                }
                _ => return Err(BAD),
            }
        }
        for r in &self.receipts {
            let id = r.book.actor;
            let wages = self
                .work
                .iter()
                .filter_map(|w| w.production.filter(|p| p.worker.id == id));
            check(sum(wages.clone().map(|p| p.produced)) == u64::from(r.quote.produced))?;
            check(sum(wages.clone().map(|p| p.seconds)) == u64::from(r.quote.worked))?;
            let before = self.work[0]
                .decisions
                .iter()
                .find(|d| d.before.account.id == id)
                .ok_or(BAD)?;
            check(
                u64::from(before.before.account.cash) + sum(wages.map(|p| p.paid))
                    == u64::from(r.quote.resident.account.cash),
            )?;
        }
        Ok(())
    }
}

fn verify_needs(r: &Receipt) -> Result<()> {
    let q = r.quote;
    check(valid_need(r.hunger) && valid_need(q.resident.calendar.hunger))?;
    check(q.opening.wear.is_some() == r.book.wear.is_some())?;
    check(q.opening.wear.is_none_or(valid_need) && r.book.wear.is_none_or(valid_need))
}
