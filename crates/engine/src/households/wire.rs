//! Framing and reference checks. The host never participates in bidding.
use super::*;

const CODES: [Decision; 7] = [
    Decision::Supplied,
    Decision::Unavailable,
    Decision::Retry,
    Decision::Overdue,
    Decision::Empty,
    Decision::Refused,
    Decision::Reserved,
];

pub(super) fn bind(seed: u64, input: &[u32], output: &[u32]) -> u64 {
    // Stable receipt correlation inside a trusted coordinator, not authentication.
    input
        .iter()
        .chain(output)
        .fold(seed, |s, &x| (s ^ u64::from(x)).wrapping_mul(0x100000001b3))
}

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(BAD) }
}

fn pack(n: Need) -> u32 {
    n.points * HOUR + n.remainder
}
fn unpack(n: u32) -> Result<Need> {
    check(n <= 10000 * HOUR)?;
    Ok(Need {
        points: n / HOUR,
        remainder: n % HOUR,
    })
}

fn frame(words: &[u32]) -> Result<(&[u32; 14], &[[u32; 15]])> {
    let (head, body) = words.split_first_chunk::<14>().ok_or(BAD)?;
    check(body.len() == 1500)?;
    Ok((head, body.as_chunks::<15>().0))
}

fn header(op: u32, start: u32, terms: Terms, station: Workshop, recipe: Values) -> Vec<u32> {
    vec![
        op,
        start,
        terms.hours,
        station.revision,
        station.food.place,
        station.food.portions,
        recipe.inputs_per_portion,
        recipe.seconds_per_portion,
        terms.learned.into(),
        0,
        0,
        0,
        0,
        0,
    ]
}

fn position(schedule: &Schedule, actor: Option<u32>) -> Result<u32> {
    let Some(id) = actor else { return Ok(0) };
    schedule
        .people()
        .iter()
        .position(|p| p.account.id == id)
        .map(|i| i as u32 + 1)
        .ok_or(BAD)
}

fn home(schedule: &Schedule, house: Home) -> Result<u32> {
    schedule
        .people()
        .iter()
        .position(|p| p.home == house)
        .map(|i| i as u32 + 1)
        .ok_or(BAD)
}

fn actor(schedule: &Schedule, index: u32) -> Result<Option<u32>> {
    if index == 0 {
        return Ok(None);
    }
    Ok(Some(
        schedule
            .people()
            .get(index as usize - 1)
            .ok_or(BAD)?
            .account
            .id,
    ))
}

fn effort(schedule: &Schedule, id: u32) -> Result<(u32, u32)> {
    let mut qty = 0_u32;
    let mut seconds = 0_u32;
    for report in schedule.history() {
        if let Some(pay) = report.production.filter(|p| p.worker.id == id) {
            qty = qty.checked_add(pay.produced).ok_or(BAD)?;
            seconds = seconds.checked_add(pay.seconds).ok_or(BAD)?;
        }
    }
    Ok((qty, seconds))
}

fn lots(station: Workshop, h: &[u32; 14]) -> Result<Workshop> {
    check(
        h[3] == station
            .revision
            .checked_add(u32::from(h[6] > 0))
            .ok_or(BAD)?,
    )?;
    check(h[5].checked_add(h[6]) == Some(station.food.portions))?;
    check((1..=14).contains(&h[7]) && h[10..] == [0; 4])?;
    let mut after = station;
    after.revision = h[3];
    after.food.portions = h[5];
    Ok(after)
}

impl Market {
    pub(super) fn encode(&self, schedule: &Schedule, terms: Terms, start: u32) -> Result<Vec<u32>> {
        let mut input = header(1, start, terms, schedule.station(), self.recipe);
        for (person, b) in schedule.people().iter().zip(&self.books) {
            check(person.account.id == b.actor)?;
            let [out, back] = schedule.costs(person.place).map_err(Error::Work)?;
            let calendar = person.calendar;
            input.extend([
                b.actor,
                home(schedule, person.home)?,
                person.account.cash,
                b.food,
                effort(schedule, b.actor)?.0,
                b.mean,
                b.debt.map_or(0, |d| d.amount),
                position(schedule, b.debt.map(|d| d.creditor))?,
                position(schedule, b.custody.map(|c| c.seller))?,
                pack(calendar.hunger),
                out,
                back,
                calendar.free.from,
                calendar.free.until,
                b.debt.map_or(0, |d| d.price),
            ]);
        }
        Ok(input)
    }

    pub(super) fn read(
        &self,
        schedule: Schedule,
        terms: Terms,
        chain: u64,
        words: &[u32],
    ) -> Result<Pending> {
        let (h, rows) = frame(words)?;
        let station = schedule.station();
        let start = u32::try_from(self.schedule.clock().now).map_err(|_| BAD)?;
        check(h[..3] == [1, start, start + DAY] && h[4] == station.food.place)?;
        let after = lots(station, h)?;
        let mut pending = Pending {
            chain,
            schedule,
            start,
            terms,
            recipe: self.recipe,
            before: self.schedule.station(),
            after,
            posted: h[7],
            reserved: h[9],
            lots: h[8],
            quotes: Vec::new(),
        };
        for (i, row) in rows.iter().enumerate() {
            let q = pending.quote(self.books[i], i, row)?;
            pending.quotes.push(q);
        }
        pending.audit(h[6])?;
        Ok(pending)
    }
}

impl Pending {
    fn ticket(&self, q: &Quote, price: u32, reserved: u32) -> Result<Option<Ticket>> {
        let seller = match q.decision {
            Decision::Reserved => q.merchant.ok_or(BAD)?,
            Decision::Retry => q.opening.custody.ok_or(BAD)?.seller,
            _ => return Ok(None),
        };
        let [outward, returning] = self.schedule.costs(q.resident.place).map_err(Error::Work)?;
        check(seller != q.opening.actor)?;
        Ok(Some(Ticket {
            chain: self.chain,
            day: self.start,
            buyer: q.opening.actor,
            seller,
            place: self.after.food.place,
            outward,
            returning,
            price,
            reserved,
        }))
    }

    fn quote(&self, b: Book, index: usize, r: &[u32; 15]) -> Result<Quote> {
        let s = &self.schedule;
        let resident = *s.people().get(index).ok_or(BAD)?;
        let (produced, worked) = effort(s, b.actor)?;
        let mut q = Quote {
            opening: b,
            resident,
            cash: r[0],
            installment: r[1],
            produced,
            worked,
            donor: actor(s, r[7])?,
            pantry: r[5],
            surplus: r[6],
            mean: r[14],
            bid: r[8],
            ask: r[9],
            merchant: actor(s, r[12])?,
            decision: *CODES.get(r[13] as usize).ok_or(BAD)?,
            ticket: None,
        };
        let left = b
            .debt
            .map_or(0, |d| d.amount)
            .checked_sub(r[1])
            .ok_or(BAD)?;
        check(left == r[2] && left <= 4)?;
        check(actor(s, r[3])? == b.debt.filter(|_| left > 0).map(|d| d.creditor))?;
        check(actor(s, r[4])? == b.custody.map(|c| c.seller))?;
        check((100..=1400).contains(&q.mean) && (b.food..=5).contains(&r[5]))?;
        check((q.donor.is_some()) == (r[5] > b.food))?;
        check(
            q.merchant.is_some() == matches!(q.decision, Decision::Reserved | Decision::Refused),
        )?;
        check(r[8] <= 14 && r[9] <= 14 && r[10] <= 14 && r[11] <= r[10] && r[11] <= q.cash)?;
        check((q.decision == Decision::Reserved) == (r[10] > 0))?;
        check(r[10] - r[11] <= 4)?;
        q.ticket = self.ticket(&q, r[10], r[11])?;
        Ok(q)
    }

    fn reply_code(&self, response: Response) -> Result<(u32, u32)> {
        if !legal(response) {
            return Err(Error::Reference);
        }
        let (code, ticket) = match response {
            Response::Arrived => return Ok((0, 0)),
            Response::Blocked(t) => (1, t),
            Response::Disputed(t) => (2, t),
        };
        let i = self
            .quotes
            .iter()
            .position(|q| q.ticket == Some(ticket))
            .ok_or(Error::Reference)?;
        Ok((code, i as u32 + 1))
    }

    pub(super) fn encode(&self, response: Response) -> Result<Vec<u32>> {
        let mut input = header(2, self.start, self.terms, self.after, self.recipe);
        (input[9], input[10]) = self.reply_code(response)?;
        for q in &self.quotes {
            let b = q.opening;
            let left = q.unpaid();
            input.extend([
                b.actor,
                q.cash,
                left.map_or(0, |d| d.amount),
                position(&self.schedule, left.map(|d| d.creditor))?,
                position(&self.schedule, b.custody.map(|c| c.seller))?,
                q.pantry,
                q.surplus,
                position(&self.schedule, q.merchant)?,
                q.ticket.map_or(0, |t| t.price),
                q.ticket.map_or(0, |t| t.reserved),
                pack(q.resident.calendar.hunger),
                b.wear.map_or(u32::MAX, pack),
                q.worked,
                q.mean,
                q.decision as u32,
            ]);
        }
        Ok(input)
    }
}

impl Quote {
    pub(super) fn unpaid(&self) -> Option<Debt> {
        self.opening
            .debt
            .filter(|d| d.amount > self.installment)
            .map(|d| Debt {
                amount: d.amount - self.installment,
                ..d
            })
    }
}

impl Pending {
    fn bill(&self, q: Quote, r: &[u32; 15]) -> Result<Option<Debt>> {
        let lender = actor(&self.schedule, r[2])?;
        let prior = q.unpaid();
        let obligation = if let Some(t) = q.ticket.filter(|t| r[5] == 1 && t.price > r[4]) {
            check(prior.is_none())?;
            Some(Debt {
                day: t.day,
                creditor: t.seller,
                price: t.price,
                amount: t.price - r[4],
            })
        } else {
            prior
        };
        check(obligation.map(|d| d.creditor) == lender)?;
        check(obligation.map_or(0, |d| d.amount) == r[1] && r[1] <= 4)?;
        Ok(obligation)
    }

    fn delivery(&self, q: Quote, r: &[u32; 15], response: Response) -> Result<Option<Custody>> {
        let (blocked, disputed) = match response {
            Response::Arrived => (false, false),
            Response::Blocked(t) => (q.ticket == Some(t), false),
            Response::Disputed(t) => (false, q.ticket == Some(t)),
        };
        let delivered = q.ticket.is_some() && !blocked && !disputed;
        check(r[5] == u32::from(delivered))?;
        let prepaid = q
            .ticket
            .filter(|t| blocked && t.price > 0 && t.price == t.reserved);
        let payment = prepaid
            .or(q.ticket.filter(|_| delivered))
            .map_or(0, |t| t.reserved);
        check(r[4] == payment)?;
        let held = prepaid
            .map(|t| Custody {
                day: t.day,
                seller: t.seller,
                price: t.price,
            })
            .or(q.opening.custody.filter(|_| !delivered));
        check(actor(&self.schedule, r[3])? == held.map(|c| c.seller))?;
        Ok(held)
    }

    fn receipt(&self, q: Quote, r: &[u32; 15], response: Response) -> Result<Receipt> {
        let actor = q.opening.actor;
        check(r[14] == actor && r[12] < 32 && r[12].count_ones() == r[11])?;
        check(q.pantry.checked_add(r[5]) == r[13].checked_add(r[11]))?;
        let wear = if r[9] == u32::MAX {
            None
        } else {
            Some(unpack(r[9])?)
        };
        check(wear.is_some() == q.opening.wear.is_some())?;
        check(q.worked > 0 || wear == q.opening.wear)?;
        check((100..=1400).contains(&r[6]))?;
        check(self.terms.learned || q.opening.mean == r[6])?;
        let custody = self.delivery(q, r, response)?;
        let debt = self.bill(q, r)?;
        check(custody.is_none() || debt.is_none())?;
        let book = Book {
            actor,
            food: r[13],
            wear,
            mean: r[6],
            debt,
            rights: r[8],
            custody,
        };
        Ok(Receipt {
            quote: q,
            book,
            cash: r[0],
            payment: r[4],
            delivered: r[5] == 1,
            lost: r[7],
            meals: r[12],
            hunger: unpack(r[10])?,
        })
    }

    pub(super) fn read(
        mut self,
        response: Response,
        chain: u64,
        words: &[u32],
    ) -> Result<(Market, Day)> {
        let (h, rows) = frame(words)?;
        check(h[..3] == [2, self.start, self.start + DAY])?;
        let site = self.after.food;
        check(h[3..6] == [self.after.revision, site.place, site.portions])?;
        let receipts = self
            .quotes
            .iter()
            .zip(rows)
            .map(|(&q, r)| self.receipt(q, r, response))
            .collect::<Result<Vec<_>>>()?;
        let day = Day {
            start: self.start,
            terms: self.terms,
            response,
            before: self.before,
            work: self.schedule.take_reports(),
            after: self.after,
            posted: self.posted,
            reserved: self.reserved,
            lots: self.lots,
            receipts,
        };
        day.audit()?;
        check(
            day.totals()
                .into_iter()
                .eq(h[6..].iter().copied().map(u64::from)),
        )?;
        self.resume(day, chain, h[2])
    }

    fn resume(self, day: Day, chain: u64, until: u32) -> Result<(Market, Day)> {
        let mut clock = self.schedule.clock().clone();
        clock.now = until.into();
        let mut people = Vec::new();
        let mut books = Vec::new();
        for receipt in &day.receipts {
            let mut person = receipt.quote.resident;
            person.account.cash = receipt.cash;
            person.calendar.hunger = receipt.hunger;
            person.calendar.free.from = person.calendar.free.from.checked_add(DAY).ok_or(BAD)?;
            person.calendar.free.until = person.calendar.free.until.checked_add(DAY).ok_or(BAD)?;
            people.push(person);
            books.push(receipt.book);
        }
        let schedule = self
            .schedule
            .resume(&clock, self.after, &people)
            .map_err(Error::Work)?;
        Ok((
            Market {
                services: Vec::new(),
                schedule,
                books,
                chain,
                recipe: self.recipe,
            },
            day,
        ))
    }
}

pub(super) fn legal(response: Response) -> bool {
    !matches!(response,Response::Disputed(t) if t.price==0)
}

pub(super) fn terms_key(seed: u64, terms: Terms) -> u64 {
    bind(
        seed,
        &[
            terms.hours,
            terms.minimum_skill,
            terms.cycles,
            terms.learned.into(),
        ],
        &terms.calls,
    )
}
