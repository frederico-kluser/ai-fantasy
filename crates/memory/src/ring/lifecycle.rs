//! Completion and explicit ownership of the readable bytes.

use super::{Completion, Direction, Error, Loan, Ring, State, Transfer};

impl Ring {
    /// Suppress delivery while keeping the block until its event completes.
    /// An unclaimed result whose event already completed is returned at once.
    ///
    /// # Errors
    ///
    /// Reject invalid tickets, repeated cancellation and active readers.
    pub fn cancel(&mut self, ticket: Transfer) -> Result<(), Error> {
        match self.state(ticket)? {
            State::Copying {
                event,
                cancelled: false,
            } => {
                self.slots[ticket.slot].state = State::Copying {
                    event,
                    cancelled: true,
                };
            }
            State::Ready => self.slots[ticket.slot].recycle(),
            _ => return Err(Error::State),
        }
        Ok(())
    }

    /// Report a successful copy after observing the driver's completion event.
    ///
    /// # Errors
    ///
    /// Reject an invalid ticket, a different event or a duplicate completion.
    pub fn complete(&mut self, ticket: Transfer, event: u64) -> Result<Completion, Error> {
        self.finish(ticket, event, true)
    }

    /// Discard the bytes of a failed copy after the event confirms the page
    /// is no longer in use. An unconfirmed error must leave the block occupied.
    ///
    /// # Errors
    ///
    /// Reject an invalid ticket, a different event or a duplicate completion.
    pub fn fail(&mut self, ticket: Transfer, event: u64) -> Result<Completion, Error> {
        self.finish(ticket, event, false)
    }

    fn finish(&mut self, ticket: Transfer, event: u64, success: bool) -> Result<Completion, Error> {
        let State::Copying {
            event: expected,
            cancelled,
        } = self.state(ticket)?
        else {
            return Err(Error::State);
        };
        if event != expected {
            return Err(Error::Event);
        }
        if success
            && !cancelled
            && ticket.direction == Direction::DtoH
            && ticket.slot != self.control_slot()
        {
            self.slots[ticket.slot].state = State::Ready;
            return Ok(Completion::Ready);
        }
        self.slots[ticket.slot].recycle();
        Ok(Completion::Released)
    }

    /// Number of outstanding readers on this registration.
    ///
    /// # Errors
    ///
    /// Reject tickets from another ring or generation.
    pub fn loans(&self, ticket: Transfer) -> Result<usize, Error> {
        match self.state(ticket)? {
            State::Borrowed(count) => Ok(count),
            _ => Ok(0),
        }
    }

    /// Add an independent reader to an intact, completed download.
    ///
    /// # Errors
    ///
    /// Reject unavailable results, invalid tickets or reader count overflow.
    pub fn borrow(&mut self, ticket: Transfer) -> Result<Loan, Error> {
        let count = match self.state(ticket)? {
            State::Ready => 1,
            State::Borrowed(n) => n.checked_add(1).ok_or(Error::Overflow)?,
            _ => return Err(Error::State),
        };
        self.slots[ticket.slot].state = State::Borrowed(count);
        Ok(Loan(Some(ticket)))
    }

    /// Validate the reader before accessing the corresponding host page.
    ///
    /// # Errors
    ///
    /// Reject a spent, foreign or stale claim.
    pub fn read(&self, loan: &Loan) -> Result<Transfer, Error> {
        let ticket = loan.0.ok_or(Error::Released)?;
        if self.loans(ticket)? == 0 {
            return Err(Error::State);
        }
        Ok(ticket)
    }

    /// Return exactly one reader. The last one makes the slot reusable.
    ///
    /// # Errors
    ///
    /// Reject a spent, foreign or stale claim without consuming any other loan.
    pub fn release(&mut self, loan: &mut Loan) -> Result<(), Error> {
        let ticket = self.read(loan)?;
        let slot = &mut self.slots[ticket.slot];
        match slot.state {
            State::Borrowed(1) => slot.recycle(),
            State::Borrowed(n) => slot.state = State::Borrowed(n - 1),
            _ => return Err(Error::State),
        }
        loan.0 = None;
        Ok(())
    }
}
