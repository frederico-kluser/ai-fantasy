//! Day-fifteen handoff from a confirmed pickup to the daily census.
use super::*;
use crate::{
    clock::{Clock, Event, Resolution, Tick},
    delegation::{Finding, Receipt, Session},
    game::WalkOutcome,
    journal::checksum,
    pickup::{Action, Claim, Entry, Ledger, Operation, Stage, Status},
};

const HOLD: u32 = 15030;
const LAST: u64 = 30 * 86_400 + 322;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Retry {
    pub collect: u32,
    pub eat: u32,
    pub place: u32,
    pub meal: Event,
}

impl Retry {
    pub(super) fn decode(w: &[u32], due: Option<u64>) -> Result<Option<Self>> {
        if w == [0; 5] && due.is_none() {
            return Ok(None);
        }
        let &[collect, eat, place, start, end] = w else {
            return Err(BAD);
        };
        if (collect, eat, place) != (15042, 15043, 1) {
            return Err(BAD);
        }
        if Some(start.into()) != due || start.checked_add(1) != Some(end) {
            return Err(BAD);
        }
        let meal = Event {
            id: eat.into(),
            actor: 7,
            phase: 0,
            resource: 0,
            priority: 0,
            start: start.into(),
            due: end.into(),
        };
        Ok(Some(Self {
            collect,
            eat,
            place,
            meal,
        }))
    }
}

fn narrow(value: u64) -> Result<u32> {
    u32::try_from(value).map_err(|_| BAD)
}

fn matches_arrival(r: Receipt, claim: Claim, now: u32) -> bool {
    let at = u64::from(r.collection.at);
    match r.report.outcome {
        WalkOutcome::Arrived { at: observed } => at == observed,
        WalkOutcome::DoorLocked { at: observed } => {
            at == observed
                && (r.finding, r.collection.status) == (Finding::Door, Status::Obstructed)
                && claim.stage == Stage::Paid
                && r.next.due == at + 1
                && u64::from(now) == r.next.due
                && claim.pending.is_some_and(|event| event.due == at + 2)
        }
        WalkOutcome::Blocked { .. } => false,
    }
}

pub(super) fn request(r: Receipt, claim: Claim, seller: u32, now: u32) -> Result<[u32; 12]> {
    let collection = r.collection;
    let Entry::Collect(order) = collection.entry else {
        return Err(BAD);
    };
    if !matches_arrival(r, claim, now) {
        return Err(BAD);
    }
    let finding = match (r.finding, collection.status) {
        (Finding::Collected, Status::Applied) => 1,
        (Finding::Door, Status::Obstructed) => 2,
        _ => return Err(BAD),
    };
    let stage = match claim.stage {
        Stage::Eaten => 1,
        Stage::Paid => 2,
        _ => return Err(BAD),
    };
    Ok([
        3,
        collection.actor,
        seller,
        r.place,
        order,
        collection.id,
        collection.at,
        narrow(r.next.due)?,
        now,
        finding,
        stage,
        narrow(claim.pending.map_or(0, |event| event.due))?,
    ])
}

fn claim(book: &Ledger) -> Result<Claim> {
    book.receipt(HOLD).and_then(|r| r.claim).ok_or(BAD)
}

fn sale(book: &Ledger) -> Result<[u32; 9]> {
    let buyer = book.balance(7).ok_or(BAD)?.account;
    let seller = book.balance(book.offer().seller).ok_or(BAD)?.account;
    let order = claim(book)?;
    if order.stage != Stage::Eaten || order.pending.is_some() || book.lot().custody != 0 {
        return Err(BAD);
    }
    Ok([
        buyer.actor,
        seller.actor,
        book.offer().price,
        buyer.cash,
        seller.cash,
        buyer.hunger.points,
        buyer.hunger.remainder,
        book.lot().consumed,
        book.at(),
    ])
}

/// Final daily records with the private receipt journal and physical agenda.
/// The ledger closes at consumption. Later daily needs belong to the census.
pub struct Month {
    pub(super) census: Census,
    pub(super) ledger: Ledger,
    pub(super) clock: Clock,
    pub(super) draws: [u32; 4],
    pub(super) grants: Vec<Resolution>,
}

impl Month {
    pub(super) fn start(
        census: &Census,
        ledger: &Ledger,
        clock: &Clock,
        draws: [u32; 4],
    ) -> Result<Self> {
        if census.through != 15 || census.market.is_none() {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        if !clock.events.is_empty() || clock.now != u64::from(ledger.at()) {
            return Err(BAD);
        }
        Ok(Self {
            census: census.clone(),
            ledger: ledger.clone(),
            clock: clock.clone(),
            draws,
            grants: vec![],
        })
    }

    pub(super) fn accept(&mut self, event: Event, tick: Tick) -> Result<Resolution> {
        let &[grant] = tick.resolved.as_slice() else {
            return Err(BAD);
        };
        if grant.event != event || !grant.granted || !tick.clock.events.is_empty() {
            return Err(BAD);
        }
        if grant.draw != self.draws[0] {
            return Err(BAD);
        }
        if tick.clock.now != event.due
            || self.clock.cursor.checked_add(1) != Some(tick.clock.cursor)
        {
            return Err(BAD);
        }
        self.clock = tick.clock;
        self.draws = tick.next;
        self.grants.push(grant);
        Ok(grant)
    }

    pub(super) fn close(&mut self, tick: Tick) -> Result<()> {
        if !tick.clock.events.is_empty() || !tick.resolved.is_empty() {
            return Err(BAD);
        }
        if tick.clock.now != LAST
            || tick.clock.cursor != self.clock.cursor
            || self.draws != tick.next
        {
            return Err(BAD);
        }
        self.clock = tick.clock;
        Ok(())
    }

    /// Confirmed daily record, including the original visit before the purchase.
    #[must_use]
    pub fn day(&self, actor: u32, day: u32) -> Option<Day> {
        self.census.day(actor, day)
    }

    /// Sealed purchase ledger at the consumption second.
    #[must_use]
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    /// Final physical agenda. Each resident's next routine is in [Day::cursor].
    #[must_use]
    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    /// Physical grants added after the first consumption or reconsideration.
    #[must_use]
    pub fn grants(&self) -> &[Resolution] {
        &self.grants
    }

    /// Private HCX2 comparison data. Reopen the original visit and walk for replay.
    #[must_use]
    pub fn trace(&self) -> Vec<u8> {
        let mut bytes = self.census.body(b"HCX2");
        let book = self.ledger.save();
        bytes.extend((book.len() as u64).to_le_bytes());
        bytes.extend(book);
        let mut words = self.clock.words(self.clock.now);
        words.extend(self.draws);
        words.push(self.grants.len() as u32);
        for grant in &self.grants {
            words.extend(grant.event.words());
            words.extend([grant.granted.into(), grant.draw]);
        }
        bytes.extend(words.into_iter().flat_map(u32::to_le_bytes));
        bytes.extend(checksum(&bytes).to_le_bytes());
        bytes
    }
}

struct Device<'a>(&'a LocalGpu, u32);

impl Device<'_> {
    fn grant(&self, m: &mut Month, event: Event) -> Result<Resolution> {
        let mut clock = m.clock.clone();
        clock.events.push(event);
        let tick = self.0.advance_pages(&clock, event.due, &[], self.1)?.tick;
        m.accept(event, tick)
    }

    fn post(&self, m: &mut Month, id: u32, action: Action<'_>) -> Result<()> {
        let revision = m.ledger.offer().revision;
        let op = Operation {
            id,
            actor: 7,
            revision,
            action,
        };
        let now = narrow(m.clock.now)?;
        m.ledger = m.ledger.advance(self.0, now, &[op], self.1)?;
        let posting = m.ledger.receipt(id).ok_or(BAD)?;
        if posting.status != Status::Applied || posting.at != now {
            return Err(BAD);
        }
        Ok(())
    }

    fn retry(&self, m: &mut Month, event: Event, plan: Retry) -> Result<()> {
        let grant = self.grant(m, event)?;
        // This profile has no pass. The device waits out the seller's lock.
        let action = Action::Collect {
            order: HOLD,
            grant,
            place: plan.place,
            access: true,
        };
        self.post(m, plan.collect, action)?;
        self.grant(m, plan.meal)?;
        self.post(m, plan.eat, Action::Eat(HOLD))
    }

    fn finish(&self, m: &mut Month, receipt: Receipt) -> Result<()> {
        let order = claim(&m.ledger)?;
        let words = request(receipt, order, m.ledger.offer().seller, m.ledger.at())?;
        let result = self.0.resolve(Program::Futures, &words, self.1)?;
        let due = order.pending.map(|e| e.due);
        if let Some(plan) = Retry::decode(&result, due)? {
            self.retry(m, order.pending.ok_or(BAD)?, plan)?;
        }
        let tick = self.0.advance_pages(&m.clock, LAST, &[], self.1)?.tick;
        m.close(tick)
    }
}

impl Census {
    pub(super) fn after_rows(&self, sale: [u32; 9], order: Order) -> Result<Vec<Vec<u32>>> {
        if self.through != 15 || self.market.is_none() {
            return Err(SocietyError::Refused(Refusal::Time));
        }
        let mut rows = Vec::new();
        for actor in 0..self.recipe.population {
            let mut input = self.request(actor, 30);
            input[0] = 2;
            input.extend(sale);
            rows.push(input);
        }
        if order == Order::Reverse {
            rows.reverse();
        }
        Ok(rows)
    }

    /// Continue the retained employment profile from the visit on day fifteen.
    /// Supply the branch's actual paid session after its single follow-up.
    /// The coordinator binds the two private journals to the same origin.
    /// This diagnostic profile has no separate access pass. Its retry instruction
    /// accounts only for the temporary lock on the seller's counter.
    ///
    /// # Errors
    /// Rejects any access pass, unfinished walks, unrelated receipts, invalid
    /// grants, a failed settlement or a missing resident. Neither input is modified.
    pub fn after_pickup(
        &self,
        gpu: &LocalGpu,
        session: &Session<'_>,
        order: Order,
        block: u32,
    ) -> Result<Month> {
        if session.has_access_pass() {
            return Err(SocietyError::Refused(Refusal::Invalid));
        }
        let receipt = session.receipt().ok_or(BAD)?;
        let mut m = Month::start(self, session.ledger(), session.clock(), session.next_draw())?;
        Device(gpu, block).finish(&mut m, receipt)?;
        let rows = self.after_rows(sale(&m.ledger)?, order)?;
        let batch = gpu.society(Program::Futures, &rows, block)?;
        m.census = self.publish(batch, 30, order)?;
        Ok(m)
    }
}
