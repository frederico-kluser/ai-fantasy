//! Trusted import of a separately settled repair between two meals.
//! The coordinator keeps its external receipt and physical time allocation.
use super::*;

/// Final balances from another GPU program. This record cannot select a job,
/// create a tool or feed a customer. Retain it alongside the preceding [Day].
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Service {
    /// A later revision of the shared workshop after one input was used.
    pub workshop: Workshop,
    /// Start of a completed 300-second repair, in absolute seconds.
    pub started: u32,
    /// Account of the tool owner after payment.
    pub customer: Worker,
    /// Account of the provider after payment.
    pub provider: Worker,
    /// Condition of the same tool after completion.
    pub wear: Need,
}

fn check(ok: bool) -> Result<()> {
    if ok { Ok(()) } else { Err(Error::Reference) }
}

impl Service {
    fn validate(self, old: Workshop, now: u64) -> Result<()> {
        let updated = self.workshop;
        check(old.revision.checked_add(1) == Some(updated.revision))?;
        check(old.inputs.checked_sub(1) == Some(updated.inputs))?;
        check(old.cash == updated.cash && old.food == updated.food)?;
        let start = u64::from(self.started);
        let end = updated.closed_at;
        check(old.closed_at <= start && end == start + 300)?;
        check(now >= u64::from(DAY) && end <= now)?;
        let day = now - u64::from(DAY);
        check(start >= day + 17280)?;
        for n in 2..=5 {
            let meal = day + n * 17280;
            check(end <= meal - 60 || start >= meal)?;
        }
        check(self.customer.id != self.provider.id && valid_need(self.wear))
    }

    fn key(self, seed: u64) -> u64 {
        wire::bind(
            seed,
            &[
                self.customer.id,
                self.customer.cash,
                self.provider.id,
                self.provider.cash,
            ],
            &[
                self.started,
                self.workshop.revision,
                self.wear.points,
                self.wear.remainder,
            ],
        )
    }
}

impl Market {
    /// Carry a confirmed service from a gap after the day's first meal into
    /// the next opening. Only the trusted coordinator may supply these facts.
    /// No later market activity in the completed day used these balances.
    ///
    /// # Errors
    /// Rejects stale revisions, overlapping meal windows, creation of money,
    /// material or tools, and customers outside the current census.
    pub fn with_service(&self, entry: Service) -> Result<Self> {
        entry.validate(self.schedule.station(), self.schedule.clock().now)?;
        let mut next = self.clone();
        let tool = next
            .books
            .iter_mut()
            .find(|b| b.actor == entry.customer.id)
            .ok_or(Error::Reference)?;
        check(tool.wear.is_some())?;
        tool.wear = Some(entry.wear);
        next.schedule
            .service_accounts(entry.workshop, entry.customer, entry.provider)
            .map_err(|_| Error::Reference)?;
        next.chain = entry.key(self.chain);
        next.services.push(entry);
        Ok(next)
    }
}

impl Market {
    // Only a confirmed OFC-01 exercise during day one's dedicated demonstration.
    pub(crate) fn exercise(&mut self, actor: u32, at: u32, next: Workshop) -> Result<()> {
        let old = self.schedule.station();
        check(self.schedule.clock().now == u64::from(DAY))?;
        check((22501..=22521).contains(&at) && old.closed_at <= u64::from(at))?;
        check(old.revision.checked_add(1) == Some(next.revision))?;
        check(old.inputs.checked_sub(1) == Some(next.inputs))?;
        check(old.cash == next.cash && old.food == next.food)?;
        check(next.closed_at == u64::from(at) + 20)?;
        check(
            self.books
                .iter()
                .any(|b| b.actor == actor && b.wear.is_some()),
        )?;
        self.schedule.after_drill(next);
        self.chain = wire::bind(self.chain, &[actor, at], &[next.revision, next.inputs]);
        Ok(())
    }
}
