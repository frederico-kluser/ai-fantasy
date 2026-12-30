//! Bounded ownership of page-locked buffers for one transfer ring.
//!
//! The driver reserves the priced host pages and pairs each submission with
//! a nonzero event. Only the driver can confirm that DMA has stopped. A
//! cancelled copy still owns its page until that confirmation. A completed
//! download owns its page until the last reader explicitly returns it.
//! The final slot is reserved for acknowledgements, even when every data
//! slot is busy. Construction is the only operation that allocates memory.

use crate::Limits;
use std::sync::atomic::{AtomicU64, Ordering};

mod lifecycle;
#[cfg(test)]
mod tests;
mod transfer;

// Each host reservation is rounded independently, as in the memory probe.
const HOST_PAGE: u64 = 4096;
// Process-local, never serialized. An exhausted counter cannot wrap and
// accidentally validate a ticket from a destroyed ring.
static NEXT_RING: AtomicU64 = AtomicU64::new(1);

/// Data flow of one copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// The device consumes a page written by the host.
    HtoD,
    /// The device writes a page for host readers.
    DtoH,
}

/// Result after observing the matching completion event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completion {
    /// A complete download is available to readers.
    Ready,
    /// No readable result remains. This registration has ended.
    Released,
}

/// Reasons for refusing a request. Refusals leave ownership unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// At least one nonempty data block is required.
    Empty,
    /// The page-rounded reservation including control exceeds the pinned ceiling.
    Pinned,
    /// Size, identity or reader counter cannot be represented.
    Overflow,
    /// Metadata could not be reserved during setup.
    Allocation,
    /// Every data slot is occupied or retired.
    Full {
        /// Last revision acknowledged by the caller, unchanged.
        cursor: u64,
    },
    /// The result is not the immediate successor to the supplied cursor.
    Gap {
        /// Last revision acknowledged by the caller, unchanged.
        cursor: u64,
    },
    /// A zero, already pending or mismatched event was supplied.
    Event,
    /// The ticket belongs to a different ring.
    Foreign,
    /// The original slot registration has ended.
    Stale,
    /// The current state does not allow this operation.
    State,
    /// This particular loan was already returned.
    Released,
}

/// Opaque submission identity. A copy grants no right to read the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transfer {
    ring: u64,
    slot: usize,
    generation: u64,
    direction: Direction,
    revision: u64,
    event: u64,
}

/// A single reader's claim. Dropping it without calling [`Ring::release`]
/// leaves the block unavailable until teardown.
///
/// ```compile_fail
/// use hermeneutic_memory::ring::Loan;
/// fn duplicate(loan: Loan) -> Loan { loan.clone() }
/// ```
#[derive(Debug)]
#[must_use]
pub struct Loan(Option<Transfer>);

#[derive(Clone, Copy, Debug)]
enum State {
    Free,
    Copying { event: u64, cancelled: bool },
    Ready,
    Borrowed(usize),
    Retired,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    generation: u64,
    state: State,
}

impl Slot {
    fn recycle(&mut self) {
        if let Some(next) = self.generation.checked_add(1) {
            self.generation = next;
            self.state = State::Free;
        } else {
            self.state = State::Retired;
        }
    }
}

/// Fixed mapping of driver-owned host pages to transfers and reader claims.
#[derive(Debug)]
pub struct Ring {
    id: u64,
    slots: Vec<Slot>,
    pinned: u64,
}

impl Ring {
    /// Describe `data_slots` blocks plus one separate acknowledgement block.
    /// Every block is charged in whole 4 KiB pages, including the last one.
    /// The caller must admit the combined budget before pinning any pages.
    ///
    /// # Errors
    ///
    /// Reject invalid dimensions, overflow or a charge above the pinned limit
    /// before reserving metadata. Allocation and identity exhaustion are fallible.
    pub fn new(data_slots: usize, block_bytes: u64) -> Result<Self, Error> {
        if data_slots == 0 || block_bytes == 0 {
            return Err(Error::Empty);
        }
        let count = data_slots.checked_add(1).ok_or(Error::Overflow)?;
        let blocks = u64::try_from(count).map_err(|_| Error::Overflow)?;
        let pinned = block_bytes
            .checked_next_multiple_of(HOST_PAGE)
            .and_then(|stride| stride.checked_mul(blocks))
            .ok_or(Error::Overflow)?;
        if pinned > Limits::REFERENCE.pinned {
            return Err(Error::Pinned);
        }
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(count)
            .map_err(|_| Error::Allocation)?;
        slots.resize(
            count,
            Slot {
                generation: 1,
                state: State::Free,
            },
        );
        let id = NEXT_RING
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| Error::Overflow)?;
        Ok(Self { id, slots, pinned })
    }

    /// Total charge for all pinned pages, including control.
    #[must_use]
    pub fn pinned_bytes(&self) -> u64 {
        self.pinned
    }

    fn control_slot(&self) -> usize {
        self.slots.len() - 1
    }

    fn state(&self, ticket: Transfer) -> Result<State, Error> {
        if ticket.ring != self.id {
            return Err(Error::Foreign);
        }
        let slot = self.slots[ticket.slot];
        if ticket.generation != slot.generation
            || matches!(slot.state, State::Free | State::Retired)
        {
            return Err(Error::Stale);
        }
        Ok(slot.state)
    }
}
