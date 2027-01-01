//! Paged event clock. Keep the pending clock and supply fresh quotes at every cut.
use crate::clock::{Clock, Tick, valid_page};
use crate::society::{Program, SocietyError};
use crate::{Error, LocalGpu};

#[cfg(test)]
mod tests;

/// Current domain snapshot for one proposed purchase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bid {
    /// Unique ID in this clock.
    pub id: u64,
    /// Revision at planning time.
    pub expected: u32,
    /// Revision observed at execution.
    pub current: u32,
    /// Current unit price.
    pub price: u32,
    /// Available balance in the same units.
    pub funds: u32,
    /// Remaining units in the observed offer.
    pub stock: u32,
}

/// One authorization or a later opportunity to reconsider a denied request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// Same ID as in the corresponding clock resolution.
    pub id: u64,
    /// One authorized fee. Settlement belongs to the trade ledger.
    pub fee: u32,
    /// First possible reconsideration after the event deadline. A later cut
    /// may have passed this instant. Never insert into the confirmed past.
    pub retry_at: Option<u64>,
}

/// All pending events and terminal decisions in canonical order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgendaCut {
    /// Same shape as the original event clock.
    pub tick: Tick,
    /// One entry per resolution in the same order.
    pub receipts: Vec<Receipt>,
}

fn request(clock: &Clock, until: u64, bids: &[Bid]) -> Result<Vec<u32>, Error> {
    if clock.events.len() > 64 || bids.len() > 64 {
        return Err(Error::Shape);
    }
    let mut input = clock.words(until);
    input.push(bids.len() as u32);
    for bid in bids {
        input.extend([
            bid.id as u32,
            (bid.id >> 32) as u32,
            bid.expected,
            bid.current,
            bid.price,
            bid.funds,
            bid.stock,
        ]);
    }
    Ok(input)
}

fn receipt(row: &[u32; 15], bids: &[Bid], out: &mut Vec<Receipt>) -> Result<(), SocietyError> {
    let id = u64::from(row[0]) | (u64::from(row[1]) << 32);
    let retry = u64::from(row[13]) | (u64::from(row[14]) << 32);
    let due = u64::from(row[8]) | (u64::from(row[9]) << 32);
    let quoted = bids
        .iter()
        .find(|bid| bid.id == id)
        .map_or(0, |bid| bid.price);
    match (row[10], row[12], retry) {
        (0 | 1, 0, 0) => return Ok(()),
        (2, fee, 0) if fee == quoted => out.push(Receipt {
            id,
            fee,
            retry_at: None,
        }),
        (3, 0, 1..) if due.checked_add(1) == Some(retry) => out.push(Receipt {
            id,
            fee: 0,
            retry_at: Some(retry),
        }),
        _ => return Err(SocietyError::Reply),
    }
    Ok(())
}

fn decode(
    clock: &Clock,
    input: &[u32],
    bids: &[Bid],
    values: &[u32],
) -> Result<AgendaCut, SocietyError> {
    let (header, records) = values.split_first_chunk::<9>().ok_or(SocietyError::Reply)?;
    let n = clock.events.len();
    if records.len() != 15 * n {
        return Err(SocietyError::Reply);
    }
    let mut words = header.to_vec();
    let mut receipts = Vec::new();
    for row in records.as_chunks::<15>().0 {
        words.extend_from_slice(&row[..12]);
        receipt(row, bids, &mut receipts)?;
    }
    if !valid_page(&input[..9 + 10 * n], &words, 64) {
        return Err(SocietyError::Reply);
    }
    Ok(AgendaCut {
        tick: clock.decode_tick(&words)?,
        receipts,
    })
}

impl LocalGpu {
    /// Resolve up to 64 events across four ordered pages. Supply one [Bid] for
    /// each proposed purchase, including pending ones. An event without a quote
    /// uses ordinary clock semantics. The caller keeps the immutable domain
    /// snapshot and owns any reservation spanning multiple phases or seconds.
    ///
    /// # Errors
    /// Rejects invalid shapes and damaged replies. The GPU refuses ambiguous
    /// identities, missing events, reversed time and exhausted counters atomically.
    pub fn advance_pages(
        &self,
        clock: &Clock,
        until: u64,
        bids: &[Bid],
        block: u32,
    ) -> Result<AgendaCut, SocietyError> {
        let input = request(clock, until, bids)?;
        let values = self.resolve(Program::Agenda, &input, block)?;
        decode(clock, &input, bids, &values)
    }
}
