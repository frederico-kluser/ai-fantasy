//! Submission and contiguous cursor checks.

use super::{Direction, Error, Ring, State, Transfer};

impl Transfer {
    /// Index in the driver's page array. Only a live loan authorizes reading.
    #[must_use]
    pub fn slot(self) -> usize {
        self.slot
    }

    /// Nonzero generation of this particular use of the slot.
    #[must_use]
    pub fn generation(self) -> u64 {
        self.generation
    }

    /// Submitted revision, independent of completion order.
    #[must_use]
    pub fn revision(self) -> u64 {
        self.revision
    }

    /// Direction registered at submission.
    #[must_use]
    pub fn direction(self) -> Direction {
        self.direction
    }

    /// Event that must be confirmed together with this ticket.
    #[must_use]
    pub fn event(self) -> u64 {
        self.event
    }

    /// Check continuity before acknowledging a result obtained by [`Ring::read`].
    ///
    /// # Errors
    ///
    /// Preserve the previous cursor on skipped, repeated or wrapped revisions.
    pub fn next(self, cursor: u64) -> Result<u64, Error> {
        if cursor.checked_add(1) != Some(self.revision) {
            return Err(Error::Gap { cursor });
        }
        Ok(self.revision)
    }
}

impl Ring {
    /// Register a data copy in the first free block. The caller's last
    /// acknowledged cursor is independent of the order of submissions.
    ///
    /// # Errors
    ///
    /// Return the unchanged cursor when full. Reject zero or pending events.
    pub fn start(
        &mut self,
        direction: Direction,
        revision: u64,
        event: u64,
        cursor: u64,
    ) -> Result<Transfer, Error> {
        let slot = self.slots[..self.control_slot()]
            .iter()
            .position(|s| matches!(s.state, State::Free))
            .ok_or(Error::Full { cursor })?;
        self.begin(slot, direction, revision, event)
    }

    /// Register an acknowledgement in the reserved block. Its completion
    /// returns the block directly, without any reader claims.
    ///
    /// # Errors
    ///
    /// Reject an occupied or retired control slot and zero or pending events.
    pub fn control(
        &mut self,
        direction: Direction,
        revision: u64,
        event: u64,
    ) -> Result<Transfer, Error> {
        let slot = self.control_slot();
        if !matches!(self.slots[slot].state, State::Free) {
            return Err(Error::State);
        }
        self.begin(slot, direction, revision, event)
    }

    fn begin(
        &mut self,
        slot: usize,
        direction: Direction,
        revision: u64,
        event: u64,
    ) -> Result<Transfer, Error> {
        let pending =
            |s: &super::Slot| matches!(s.state, State::Copying { event: e, .. } if e == event);
        if event == 0 || self.slots.iter().any(pending) {
            return Err(Error::Event);
        }
        self.slots[slot].state = State::Copying {
            event,
            cancelled: false,
        };
        Ok(Transfer {
            ring: self.id,
            slot,
            generation: self.slots[slot].generation,
            direction,
            revision,
            event,
        })
    }
}
