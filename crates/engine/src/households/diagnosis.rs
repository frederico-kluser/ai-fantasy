//! Immutable controls and bounded re-execution for a coordinator investigating
//! a private ledger. Never supply the trace or its findings to a game client.
use super::*;
use crate::world::wire as archive;

const MAX_DAYS: usize = 30;

/// First unequal interval, measured from the retained initial midnight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Divergence {
    /// Zero-based index into the control, or its length for a suffix.
    pub index: usize,
    /// Trusted start in seconds, absent for a suffix.
    pub start: Option<u32>,
    /// The first identifiable difference in canonical order.
    pub issue: Issue,
}

/// Classification by comparing the recorded events, without deriving new ones.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Issue {
    /// The candidate stopped before this interval.
    Missing,
    /// One or more records beyond the reference.
    Extra,
    /// Timings, shifts, opening terms, reservations or response differ.
    Interval,
    /// A receipt differs outside its sole payment field, or is missing.
    Record,
    /// The same reservation and parties, with an altered buyer payment.
    Payment {
        /// Trusted payer.
        buyer: u32,
        /// Trusted recipient.
        seller: u32,
        /// Payer's available coins before settlement.
        cash_before: u32,
        /// Payer's total at the end of the day.
        cash_after: u32,
        /// Amount paid in the control.
        expected: u32,
        /// Amount reported in the candidate.
        observed: u32,
    },
}

/// In-memory control for up to thirty consecutive days of one market.
/// The original GPU cuts are immutable. Investigators can alter a separate
/// copy of [Self::days] and compare it without feeding it into the simulation.
pub struct Investigation {
    cuts: Vec<Market>,
    days: Vec<Day>,
}

fn same_interval(a: &Day, b: &Day) -> bool {
    (a.start, a.terms, a.response, a.before, &a.work)
        == (b.start, b.terms, b.response, b.before, &b.work)
        && (a.after, a.posted, a.reserved, a.lots) == (b.after, b.posted, b.reserved, b.lots)
}

fn difference(a: &Day, b: &Day) -> Issue {
    if !same_interval(a, b) {
        return Issue::Interval;
    }
    if a.receipts.len() != b.receipts.len() {
        return Issue::Record;
    }
    let mut rows = a.receipts.iter().zip(&b.receipts);
    let Some((&valid, &copy)) = rows.find(|(x, y)| x != y) else {
        return Issue::Record;
    };
    let Some(t) = valid.quote.ticket else {
        return Issue::Record;
    };
    let corrected = Receipt {
        payment: valid.payment,
        ..copy
    };
    if valid != corrected {
        return Issue::Record;
    }
    Issue::Payment {
        buyer: t.buyer,
        seller: t.seller,
        cash_before: valid.quote.cash,
        cash_after: valid.cash,
        expected: valid.payment,
        observed: copy.payment,
    }
}

fn linked(cut: &Market, day: &Day, next: &Market) -> bool {
    let start = u64::from(day.start);
    if cut.schedule.clock().now != start || next.schedule.clock().now != start + u64::from(DAY) {
        return false;
    }
    let open = day.receipts.iter().map(|r| &r.quote.opening);
    let close = day.receipts.iter().map(|r| &r.book);
    cut.schedule.station() == day.before
        && next.schedule.station() == day.after
        && open.eq(&cut.books)
        && close.eq(&next.books)
}

impl Investigation {
    /// Retain a trusted midnight as the sole initial checkpoint.
    #[must_use]
    pub fn new(market: Market) -> Self {
        Self {
            cuts: vec![market],
            days: Vec::new(),
        }
    }

    /// The latest valid midnight including the clock, employment and balances.
    #[must_use]
    pub fn closed(&self) -> &Market {
        self.cuts.last().expect("initial cut is always retained")
    }

    /// Unmodified reports in chronological order.
    #[must_use]
    pub fn days(&self) -> &[Day] {
        &self.days
    }

    /// Request the next day from the GPU and retain its complete closing.
    ///
    /// # Errors
    /// Refuses a full trace, GPU errors, stale tickets or mismatched books.
    /// No failure advances the trace.
    pub fn advance(
        &mut self,
        gpu: &LocalGpu,
        terms: Terms,
        response: Response,
        width: u32,
    ) -> Result<()> {
        if self.days.len() >= MAX_DAYS {
            return Err(Error::Reference);
        }
        let cut = self.closed().reserve(gpu, terms, width)?;
        let (next, day) = cut.close(gpu, response, width)?;
        self.retain(next, day)
    }

    pub(super) fn retain(&mut self, state: Market, day: Day) -> Result<()> {
        day.audit()?;
        if !linked(self.closed(), &day, &state) {
            return Err(Error::Reference);
        }
        self.cuts.push(state);
        self.days.push(day);
        Ok(())
    }

    /// Compare intervals first, then receipts in the order emitted by the GPU.
    #[must_use]
    pub fn first(&self, copy: &[Day]) -> Option<Divergence> {
        for (index, day) in self.days.iter().enumerate() {
            let issue = match copy.get(index) {
                None => Issue::Missing,
                Some(found) if found == day => continue,
                Some(found) => difference(day, found),
            };
            return Some(Divergence {
                index,
                start: Some(day.start),
                issue,
            });
        }
        (copy.len() > self.days.len()).then_some(Divergence {
            index: self.days.len(),
            start: None,
            issue: Issue::Extra,
        })
    }

    /// Re-run exactly one interval from its preceding trusted checkpoint,
    /// using the original commands. Compare both the receipt and the entire
    /// next state, including the next schedule and private books.
    ///
    /// # Errors
    /// Refuses a missing interval, device failure or any replay difference.
    pub fn recover(&self, gpu: &LocalGpu, index: usize, width: u32) -> Result<Day> {
        let original = self.days.get(index).ok_or(Error::Reference)?;
        let cut = self.cuts[index].reserve(gpu, original.terms, width)?;
        let (next, day) = cut.close(gpu, original.response, width)?;
        if day != *original || next != self.cuts[index + 1] {
            return Err(BAD);
        }
        Ok(day)
    }

    /// Export ordered cut identifiers using the whole-world archive framing.
    /// This is a private diagnostic index. The complete cuts stay in memory.
    /// Its correlation values detect accidental swaps, without authentication.
    ///
    /// # Errors
    /// Requires a nonzero coordinator profile and bounded records.
    pub fn witness(&self, profile: u64) -> Result<Vec<u8>> {
        let frames = self.cuts.iter().map(frame).collect::<Vec<_>>();
        archive::envelope(profile, &frames).map_err(|_| Error::Reference)
    }

    /// Check a private index against the retained cuts before a diagnosis.
    ///
    /// # Errors
    /// Rejects a different profile, rule set, order, size or cut identity.
    pub fn confirm(&self, profile: u64, bytes: &[u8]) -> Result<()> {
        let found = archive::sections(profile, bytes).map_err(|_| Error::Reference)?;
        if !self.cuts.iter().map(frame).eq(found) {
            return Err(Error::Reference);
        }
        Ok(())
    }
}

fn frame(cut: &Market) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&cut.schedule.clock().now.to_le_bytes());
    bytes[8..].copy_from_slice(&cut.chain.to_le_bytes());
    bytes
}
